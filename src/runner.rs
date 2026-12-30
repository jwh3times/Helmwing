use crate::*;
use std::{
    io::Read,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};
static CANCEL: AtomicBool = AtomicBool::new(false);
#[cfg(unix)]
extern "C" fn interrupt(_: libc::c_int) {
    CANCEL.store(true, Ordering::SeqCst)
}
#[cfg(windows)]
unsafe extern "system" {
    fn SetConsoleCtrlHandler(f: extern "system" fn(u32) -> i32, add: i32) -> i32;
}
#[cfg(windows)]
extern "system" fn interrupt(code: u32) -> i32 {
    if code <= 1 {
        CANCEL.store(true, Ordering::SeqCst);
        1
    } else {
        0
    }
}
pub fn install() {
    // Signal handler only sets an atomic flag. Teardown runs on the caller thread.
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGINT, interrupt as *const () as libc::sighandler_t);
    }
    #[cfg(windows)]
    unsafe {
        SetConsoleCtrlHandler(interrupt, 1);
    }
}
#[cfg(unix)]
fn prepare(cmd: &mut Command, lock: &File) {
    use std::os::{fd::AsRawFd, unix::process::CommandExt};
    let fd = lock.as_raw_fd();
    let parent = std::process::id() as i32;
    // Only async-signal-safe operations between fork and exec. Keep the writer
    // lease through a forced parent exit until the direct child also terminates.
    unsafe {
        cmd.process_group(0).pre_exec(move || {
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) < 0
                || libc::fcntl(fd, libc::F_SETFD, 0) < 0
            {
                return Err(io::Error::last_os_error());
            }
            if libc::getppid() != parent {
                return Err(io::Error::from_raw_os_error(libc::EINTR));
            }
            Ok(())
        });
    }
}
#[cfg(windows)]
fn prepare(cmd: &mut Command, _: &File) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x200 | 0x4); // new process group, suspended
}
fn stop(c: &mut Child) {
    #[cfg(unix)]
    unsafe {
        libc::kill(-(c.id() as i32), libc::SIGKILL);
    }
    let _ = c.kill();
    let _ = c.wait();
}
fn drain(mut stream: impl Read) -> io::Result<Vec<u8>> {
    let mut keep = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = stream.read(&mut buf)?;
        if n == 0 {
            break;
        }
        keep.extend_from_slice(&buf[..n.min(65537 - keep.len())])
    }
    Ok(keep)
}
struct Temporary(String);
impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Detail {
    version: u8,
    check: String,
    status: String,
    code: String,
    pub expected: String,
    pub observed: String,
    pub action: String,
}
fn detail(data: &[u8], check: &str, status: &str) -> Option<Detail> {
    if data.len() > 65536 {
        return None;
    }
    let d: Detail = decode(
        "result",
        std::str::from_utf8(data).ok()?,
        include_str!("../schemas/result.schema.json"),
    )
    .ok()?;
    (d.check == check
        && d.status == status
        && [&d.code, &d.expected, &d.observed, &d.action]
            .iter()
            .all(|v| v.chars().count() <= 512 && safe(v) == v.as_str()))
    .then_some(d)
}
#[test]
fn result_authority() {
    let input = include_bytes!("../examples/HW-042/result.json");
    assert!(detail(input, "deny-self", "failed").is_some());
    assert!(detail(input, "deny-self", "passed").is_none());
    assert!(detail(input, "other", "failed").is_none());
    assert!(detail(b"garbage", "other", "passed").is_none());
    assert!(detail(&vec![0; 65537], "other", "passed").is_none());
}
fn run(
    p: &Project,
    s: &Snapshot,
    c: &Check,
    lock: &File,
    dir: &str,
    logs: Option<usize>,
    summary: &mut Option<Detail>,
) -> Result<Outcome> {
    let mut inputs = Map::new();
    for a in &c.inputs {
        let r = &s.repos[a];
        inputs.insert(a.clone(), json!({"root":r.root,"commit":r.head}));
    }
    let path = format!(
        "{dir}/inputs-{}-{}",
        std::process::id(),
        time::OffsetDateTime::now_utc().unix_timestamp_nanos()
    );
    create(&path, &serde_json::to_vec(&inputs).unwrap())?;
    let tmp = Temporary(path);
    let mut cmd = Command::new(&p.ctx.tools[&c.tool]);
    cmd.args(&c.args)
        .current_dir(&s.repos[&c.cwd].root)
        .env_clear()
        .envs(environment())
        .env("HELMWING_INPUTS", fs::canonicalize(&tmp.0)?)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    prepare(&mut cmd, lock);
    let unknown = |code: &str| Ok(Outcome::Inconclusive(code.into()));
    if CANCEL.load(Ordering::SeqCst) {
        return unknown("CANCELLED");
    }
    let Ok(mut child) = cmd.spawn() else {
        return unknown("LAUNCH_FAILED");
    };
    #[cfg(windows)]
    let _job = match windows_job::attach(&child) {
        Ok(job) => job,
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            return unknown("SUPERVISION_FAILED");
        }
    };
    let out = child.stdout.take().unwrap();
    let err = child.stderr.take().unwrap();
    let stdout = thread::spawn(move || drain(out));
    let stderr = thread::spawn(move || drain(err));
    let start = Instant::now();
    let mut exited = None;
    let status = loop {
        let mut reason = None;
        if CANCEL.load(Ordering::SeqCst) {
            reason = Some("CANCELLED")
        } else if start.elapsed() >= Duration::from_secs(c.timeout_seconds) {
            reason = Some("TIMEOUT")
        } else {
            match child.try_wait() {
                Ok(Some(x)) => {
                    if stdout.is_finished() && stderr.is_finished() {
                        break x;
                    }
                    if exited.get_or_insert_with(Instant::now).elapsed()
                        > Duration::from_millis(300)
                    {
                        reason = Some("OPEN_PIPE")
                    }
                }
                Ok(None) => {}
                Err(_) => reason = Some("STREAM_ERROR"),
            }
        }
        if let Some(code) = reason {
            stop(&mut child);
            return unknown(code);
        }
        thread::sleep(Duration::from_millis(3));
    };
    stop(&mut child);
    let (Ok(Ok(data)), Ok(Ok(err))) = (stdout.join(), stderr.join()) else {
        return unknown("STREAM_ERROR");
    };
    if let Some(seq) = logs {
        for (stream, buf) in [("stdout", &data), ("stderr", &err)] {
            create(
                &format!("{dir}/capture-{seq}-{stream}.log"),
                &buf[..buf.len().min(65536)],
            )?;
        }
    }
    if c.harness_revision.starts_with("result-v1:") {
        let state = match status.code() {
            Some(0) => "passed",
            Some(1) => "failed",
            Some(75) => "inconclusive",
            _ => return unknown("UNEXPECTED_EXIT"),
        };
        let Some(d) = detail(&data, &c.id, state) else {
            return unknown("INVALID_RESULT");
        };
        let code = d.code.clone();
        *summary = Some(d);
        return Ok(match state {
            "passed" => Outcome::Passed(code),
            "failed" => Outcome::Failed(code),
            _ => Outcome::Inconclusive("CHECK_INCONCLUSIVE".into()),
        });
    }
    match status.code() {
        Some(0) => Ok(Outcome::Passed("OK".into())),
        Some(1) => Ok(Outcome::Failed("ASSERTION_FAILED".into())),
        _ => unknown("UNEXPECTED_EXIT"),
    }
}
fn selection(p: &Project, s: &Snapshot, l: &Ledger, o: &Options) -> Result<(Vec<String>, Value)> {
    let mut ids = vec![];
    let mut commands = vec![];
    let mut keys = vec![];
    for link in &p.plan.links {
        let id = &link.check;
        if !p.ctx.checks.contains_key(id) {
            continue;
        }
        if o.check.as_ref().is_some_and(|a| a != id) || o.retry && !latest(l, s, id).0.retryable() {
            continue;
        }
        let c = &p.ctx.checks[id];
        ids.push(id.clone());
        keys.push(l.key(s, id));
        commands.push(json!({"check":id,"executable":p.ctx.tools[&c.tool],"sha256":s.executables[id],"args":c.args,"cwd":s.repos[&c.cwd].root,"inputs":c.inputs,"harness":c.harness_revision,"timeoutSeconds":c.timeout_seconds,"dirty":s.dirty.contains(id)}));
    }
    ensure!(o.check.is_none() || !ids.is_empty(), "unknown linked check");
    let token = hash(&(
        env!("CARGO_PKG_VERSION"),
        keys,
        &commands,
        l.generation,
        o.capture,
        &o.check,
        o.retry,
        l.confirmations.last().map(|a| &a.at),
    ));
    let mut vars: Vec<_> = environment()
        .into_iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect();
    vars.push("HELMWING_INPUTS".into());
    Ok((
        ids,
        json!({"captureLogs":o.capture,"commands":commands,"trustToken":token,"environment":p.ctx.b.environment,"variables":vars,"repositories":s.repos,"warning":"Runs local code with your privileges. Inspect the commands and commits before passing --trust. Consent covers one invocation."}),
    ))
}
pub fn verify(
    o: &Options,
    p: &Project,
    s: &Snapshot,
    dir: &str,
    l: &mut Ledger,
    lock: &File,
) -> Result<u8> {
    let (ids, preview) = selection(p, s, l, o)?;
    if o.dry {
        emit(&preview, o.json);
        return Ok(0);
    }
    ensure!(
        l.current == s.intent && p.plan.open_issues.is_empty(),
        "PLAN_REQUIRED inspect and confirm first"
    );
    for id in &ids {
        ensure!(
            !s.dirty.contains(id),
            "DIRTY_INPUT {id} commit or clean before verification"
        )
    }
    if o.authorize {
        ensure!(
            !ids.is_empty() && preview["trustToken"] == o.trust,
            "TRUST_REQUIRED preview the selection again"
        );
        l.generation += 1;
        let (_, next) = selection(p, s, l, o)?;
        l.generation -= 1;
        l.grant = Some(next["trustToken"].as_str().unwrap().to_owned());
        l.save(dir)?;
        emit(
            &json!({"authorized":ids,"captureLogs":o.capture,"generation":l.generation,"oneUse":true}),
            o.json,
        );
        return Ok(0);
    }
    let approved = if o.batch {
        o.trust.is_empty()
            && l.grant
                .as_ref()
                .is_some_and(|token| preview["trustToken"] == *token)
    } else {
        preview["trustToken"] == o.trust
    };
    ensure!(
        ids.is_empty() || approved,
        "TRUST_REQUIRED inspect --dry-run and authorize this selection"
    );
    l.grant = None;
    for id in ids {
        if CANCEL.load(Ordering::SeqCst) {
            return Err(operational("CANCELLED"));
        }
        let (_, pre) = l.refresh(dir, &o.id)?;
        ensure!(
            l.current == s.intent
                && pre.keys.get(&id) == s.keys.get(&id)
                && !pre.dirty.contains(&id),
            "INPUT_CHANGED {id} inspect again"
        );
        let c = &p.ctx.checks[&id];
        let key = l.key(s, &id);
        l.attempts.push(Attempt {
            detail: None,
            check: id.clone(),
            sequence: l.attempts.len() + 1,
            started: now(),
            key: key.clone(),
            inputs: c
                .inputs
                .iter()
                .map(|a| (a.clone(), s.repos[a].clone()))
                .collect(),
            environment: p.ctx.b.environment.clone(),
            tool_hash: s.executables[&id].clone(),
            definition: c.clone(),
            phase: Phase::Running,
        });
        l.save(dir)?;
        let mut summary = None;
        let mut outcome = run(
            p,
            s,
            c,
            lock,
            dir,
            o.capture.then_some(l.attempts.len()),
            &mut summary,
        )?;
        let (fresh, post) = l.refresh(dir, &o.id)?;
        if post.intent != s.intent || key != l.key(&post, &id) || post.dirty.contains(&id) {
            outcome = Outcome::Inconclusive("INPUT_CHANGED".into())
        } else {
            l.attempts.last_mut().unwrap().detail = summary;
        }
        l.attempts.last_mut().unwrap().phase = Phase::Finished {
            ended: now(),
            outcome: outcome.clone(),
        };
        l.save(dir)?;
        if let Outcome::Inconclusive(reason) = outcome {
            if o.json {
                emit(&evaluate(&fresh, &post, l, &now()), true)
            }
            return Err(operational(format!(
                "{reason} {id} inspect inputs and retry"
            )));
        }
    }
    let (p, s) = l.refresh(dir, &o.id)?;
    display(&evaluate(&p, &s, l, &now()), o)
}
