use crate::*;
use std::io::Read;
use std::process::{Command, Stdio};
use std::{
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "PascalCase")]
pub struct Repo {
    pub root: String,
    pub admin: String,
    pub format: String,
    pub base: String,
    pub head: String,
    pub branch: String,
    pub dirty: bool,
}
pub struct Snapshot {
    pub repos: Map<Repo>,
    pub intent: String,
    pub keys: Map<String>,
    pub executables: Map<String>,
    pub dirty: Set<String>,
}

#[cfg(unix)]
pub fn environment() -> Map<String> {
    Map::from([
        ("PATH".into(), "/usr/bin:/bin".into()),
        ("LANG".into(), "C.UTF-8".into()),
    ])
}
#[cfg(windows)]
pub fn environment() -> Map<String> {
    let sys = std::env::var("SystemRoot").unwrap_or_default();
    Map::from([
        ("PATH".into(), format!("{sys}\\System32;{sys}")),
        ("SystemRoot".into(), sys),
    ])
}
pub fn git(root: &str, a: &str, args: &[&str]) -> Result<String> {
    let error = || {
        invalid(format!(
            "GIT_INPUT {a} check Git, root, HEAD and base ({})",
            args[0]
        ))
    };
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let exe = if cfg!(windows) { "git.exe" } else { "git" };
    let bin = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .filter(|p| p.is_absolute())
        .map(|p| p.join(exe))
        .find(|p| p.is_file())
        .ok_or_else(error)?;
    let mut child = Command::new(bin)
        .env_clear()
        .envs(environment())
        .env("GIT_CONFIG_GLOBAL", null)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .args([
            "--no-optional-locks",
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.untrackedCache=false",
            "-c",
            &format!("core.hooksPath={null}"),
            "-C",
            root,
        ])
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| error())?;
    let pipe = child.stdout.take().unwrap();
    let handle = thread::spawn(move || {
        let mut b = Vec::new();
        pipe.take(16777217).read_to_end(&mut b).map(|_| b)
    });
    let start = Instant::now();
    loop {
        if start.elapsed() > Duration::from_secs(15) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error());
        }
        if handle.is_finished()
            && let Some(status) = child.try_wait()?
        {
            if !status.success() {
                return Err(error());
            }
            let b = handle.join().map_err(|_| error())??;
            if b.len() > 16777216 {
                return Err(error());
            }
            return Ok(String::from_utf8_lossy(&b).trim_end_matches('\n').into());
        }
        thread::sleep(Duration::from_micros(200));
    }
}
fn physical(p: &str) -> Result<String> {
    let path = fs::canonicalize(p).map_err(|_| invalid(format!("ROOT_MISSING review path {p}")))?;
    let s = path
        .to_str()
        .ok_or_else(|| invalid("requires UTF-8 paths"))?;
    #[cfg(windows)]
    let s = s.strip_prefix(r"\\?\").unwrap_or(s);
    Ok(s.into())
}
fn oid(x: &str) -> bool {
    matches!(x.len(), 40 | 64) && x.bytes().all(|c| c.is_ascii_hexdigit())
}
pub fn repos(b: &Bindings) -> Result<Map<Repo>> {
    let mut seen = vec![physical(".")?];
    let mut result = Map::new();
    for r in &b.roots {
        let a = &r.alias;
        let root = physical(&r.path)
            .map_err(|_| invalid(format!("ROOT_MISSING {a} check local binding")))?;
        for prev in &seen {
            ensure!(
                !Path::new(prev).starts_with(&root) && !Path::new(&root).starts_with(prev),
                "ROOT_OVERLAP {a}"
            )
        }
        seen.push(root.clone());
        let lines = git(
            &root,
            a,
            &[
                "rev-parse",
                "--show-toplevel",
                "--absolute-git-dir",
                "--show-object-format",
                "HEAD",
            ],
        )?;
        let v: Vec<_> = lines.lines().collect();
        ensure!(
            v.len() == 4 && physical(v[0])? == root && oid(v[3]),
            "invalid Git root or HEAD {a}"
        );
        let base = git(
            &root,
            a,
            &[
                "rev-parse",
                "--verify",
                "--end-of-options",
                &format!("{}^{{commit}}", r.base),
            ],
        )?;
        ensure!(oid(&base), "GIT_INPUT {a} invalid base");
        let status = git(
            &root,
            a,
            &[
                "status",
                "--porcelain=v1",
                "-z",
                "--branch",
                "--untracked-files=all",
                "--ignore-submodules=none",
            ],
        )?;
        let (branch, files) = status
            .strip_prefix("## ")
            .and_then(|s| s.split_once('\0'))
            .ok_or_else(|| invalid(format!("invalid git status {a}")))?;
        result.insert(
            a.clone(),
            Repo {
                root,
                admin: v[1].into(),
                format: v[2].into(),
                head: v[3].into(),
                base,
                branch: branch.into(),
                dirty: !files.is_empty(),
            },
        );
    }
    Ok(result)
}
pub fn inspect(p: &Project) -> Result<Snapshot> {
    let ctx = &p.ctx;
    let repos = repos(&ctx.b)?;
    let mut bases = Map::new();
    for b in &ctx.b.roots {
        if p.scope[&b.alias].mode != Mode::Excluded {
            let r = &repos[&b.alias];
            bases.insert(b.alias.clone(), (&r.root, &r.admin, &b.base));
        }
    }
    // A change of authority or coverage must go through plan review.
    let coverage: Vec<_> = p
        .plan
        .links
        .iter()
        .map(|l| {
            (
                &l.check,
                ctx.checks.contains_key(&l.check),
                ctx.inputs(&l.check),
            )
        })
        .collect();
    let instructions = author::instructions(p, &repos)?;
    let intent = hash(&(
        coverage,
        physical(".")?,
        &ctx.w.workspace_id,
        &p.text,
        &p.plan_text,
        bases,
        instructions,
    ));
    let mut keys = Map::new();
    let mut dirty = Set::new();
    let mut tools = Map::new();
    let mut executables = Map::new();
    for l in &p.plan.links {
        if let Some((aliases, prompt)) = ctx.human(&l.check) {
            let inputs: Vec<_> = aliases
                .iter()
                .map(|a| {
                    let r = &repos[a];
                    if r.dirty {
                        dirty.insert(l.check.clone());
                    }
                    (a, &r.base, &r.head)
                })
                .collect();
            keys.insert(l.check.clone(), hash(&("human", &intent, prompt, inputs)));
            continue;
        }
        let c = &ctx.checks[&l.check];
        let path = &ctx.tools[&c.tool];
        ensure!(
            Path::new(path).is_absolute() && Path::new(path).is_file(),
            "TOOL_MISSING check absolute executable for {}",
            c.id
        );
        if !tools.contains_key(path) {
            let mut h = Sha256::new();
            let mut f = File::open(path)?;
            let mut buf = [0; 65536];
            loop {
                let n = f.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                h.update(&buf[..n]);
            }
            tools.insert(path.clone(), hex(&h.finalize()));
        }
        executables.insert(c.id.clone(), tools[path].clone());
        let inputs: Vec<_> = c
            .inputs
            .iter()
            .map(|a| {
                let r = &repos[a];
                if r.dirty {
                    dirty.insert(c.id.clone());
                }
                (&r.base, &r.head)
            })
            .collect();
        keys.insert(
            c.id.clone(),
            hash(&(
                "rust-b1",
                &intent,
                c,
                path,
                &tools[path],
                &ctx.b.environment,
                environment(),
                inputs,
            )),
        );
    }
    Ok(Snapshot {
        repos,
        intent,
        keys,
        executables,
        dirty,
    })
}
