use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io,
    path::Path,
};

type Map<T> = BTreeMap<String, T>;
type Set<T> = BTreeSet<T>;
#[derive(Debug)]
struct Problem(u8, String);
type Result<T> = std::result::Result<T, Problem>;
fn invalid(x: impl Into<String>) -> Problem {
    Problem(3, x.into())
}
fn operational(x: impl Into<String>) -> Problem {
    Problem(4, x.into())
}
impl From<io::Error> for Problem {
    fn from(e: io::Error) -> Self {
        operational(format!("IO_ERROR {e}"))
    }
}
macro_rules! ensure{($ok:expr,$($arg:tt)*)=>{if !($ok){return Err(invalid(format!($($arg)*)))}}}
mod author;
mod contract;
mod handoff;
mod maintenance;
mod preflight;
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
#[test]
fn known_digest() {
    assert_eq!(
        hex(&Sha256::digest(b"abc")),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
mod decision;
mod inspect;
mod report;
mod runner;
mod state;
#[cfg(windows)]
mod windows_job;
use contract::*;
use decision::*;
use inspect::*;
use report::*;
use state::*;

fn hash(x: &impl Serialize) -> String {
    hex(&Sha256::digest(serde_json::to_vec(x).unwrap()))
}
fn now() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap()
}
fn emit(v: &Value, compact: bool) {
    if compact {
        println!("{v}")
    } else {
        println!("{v:#}")
    }
}
#[derive(Default)]
struct Options {
    cmd: String,
    id: String,
    root: String,
    trust: String,
    format: String,
    out: Option<String>,
    check: Option<String>,
    batch: bool,
    json: bool,
    confirm: bool,
    retry: bool,
    repo: String,
    task: String,
    packet: String,
    head: String,
    contributor: String,
    notes: String,
    question: String,
    from: String,
    observation: String,
    dry: bool,
    authorize: bool,
    capture: bool,
    purge: bool,
    apply: String,
    against: Option<String>,
    timings: bool,
}
fn parse(args: Vec<String>) -> Result<Options> {
    let mut o = Options {
        root: ".".into(),
        format: "html".into(),
        ..Options::default()
    };
    let mut it = args.into_iter();
    let mut pos = vec![];
    let mut seen = Set::new();
    while let Some(arg) = it.next() {
        if !arg.starts_with('-') {
            pos.push(arg);
            continue;
        }
        ensure!(seen.insert(arg.clone()), "duplicate option {arg}");
        let mut take = || {
            it.next()
                .filter(|v| !v.is_empty() && !v.starts_with("--"))
                .ok_or_else(|| invalid(format!("missing value for {arg}")))
        };
        match arg.as_str() {
            "--repo" => o.repo = take()?,
            "--task" => o.task = take()?,
            "--packet" => o.packet = take()?,
            "--head" => o.head = take()?,
            "--contributor" => o.contributor = take()?,
            "--notes" => o.notes = take()?,
            "--question" => o.question = take()?,
            "--from" => o.from = take()?,
            "--observation" => o.observation = take()?,
            "--authorize" => o.authorize = true,
            "--capture-logs" => o.capture = true,
            "--include-history" => o.purge = true,
            "--against" => o.against = Some(take()?),
            "--apply" => o.apply = take()?,
            "--timings" => o.timings = true,
            "--workspace" => o.root = take()?,
            "--json" => o.json = true,
            "--non-interactive" => o.batch = true,
            "--dry-run" => o.dry = true,
            "--retry" => o.retry = true,
            "--confirm" => o.confirm = true,
            "--check" => o.check = Some(take()?),
            "--trust" => o.trust = take()?,
            "--out" => o.out = Some(take()?),
            "--format" => o.format = take()?,
            _ => return Err(invalid(format!("unknown option {arg}"))),
        }
    }
    ensure!(!pos.is_empty(), "see --help");
    o.cmd = pos.remove(0);
    if o.cmd == "init" {
        ensure!(pos.is_empty(), "init needs no ID")
    } else {
        ensure!(
            matches!(
                o.cmd.as_str(),
                "request"
                    | "packet"
                    | "record"
                    | "status"
                    | "report"
                    | "verify"
                    | "plan"
                    | "cleanup"
                    | "history"
                    | "preflight"
            ) && pos.len() == 1,
            "expected command and change ID"
        );
        o.id = pos[0].strip_suffix(".md").unwrap_or(&pos[0]).into();
        ensure!(
            regex_lite::Regex::new("^[A-Z]+-[0-9]+$")
                .unwrap()
                .is_match(&o.id),
            "invalid change ID"
        )
    }
    ensure!(
        o.cmd == "cleanup" || (!o.purge && o.apply.is_empty()),
        "cleanup options require cleanup"
    );
    ensure!(
        o.apply.is_empty() || (!o.batch && !o.dry),
        "cleanup --apply needs explicit local consent"
    );
    ensure!(
        o.cmd == "verify" || (!o.capture && !o.authorize),
        "logging and authorization require verify"
    );
    ensure!(
        !o.authorize || (!o.batch && !o.trust.is_empty() && !o.dry),
        "TRUST_REQUIRED authorize locally with a reviewed token"
    );
    ensure!(
        !o.timings || matches!(o.cmd.as_str(), "status" | "verify" | "report" | "plan"),
        "timings require status, verify, report or plan"
    );
    ensure!(!o.dry || o.out.is_none(), "preview cannot write an export");
    ensure!(
        !o.confirm || o.cmd == "plan" && !o.batch,
        "confirm explicitly"
    );
    ensure!(
        o.cmd == "verify"
            || (o.cmd == "request" && !o.retry && o.trust.is_empty() && !o.batch)
            || (!o.dry || matches!(o.cmd.as_str(), "record" | "packet" | "report" | "cleanup"))
                && !o.retry
                && o.check.is_none()
                && o.trust.is_empty(),
        "verification options require verify"
    );
    ensure!(
        !(o.retry && o.check.is_some() || o.dry && !o.trust.is_empty()),
        "incompatible options"
    );
    ensure!(
        matches!(o.cmd.as_str(), "packet" | "report")
            || o.out.is_none() && !seen.contains("--format"),
        "report options require report"
    );
    ensure!(
        o.cmd == "record"
            || [
                &o.packet,
                &o.head,
                &o.contributor,
                &o.notes,
                &o.question,
                &o.from,
                &o.observation
            ]
            .iter()
            .all(|x| x.is_empty()),
        "return options require record"
    );
    ensure!(
        o.task.is_empty() || matches!(o.cmd.as_str(), "packet" | "record"),
        "unexpected --task"
    );
    ensure!(
        o.repo.is_empty() || matches!(o.cmd.as_str(), "packet" | "record" | "report" | "status"),
        "unexpected --repo"
    );
    ensure!(
        o.against.is_none() || (o.cmd == "status" && o.repo.is_empty()),
        "--against requires unfiltered status"
    );
    if o.cmd == "packet" && !seen.contains("--format") {
        o.format = "markdown".into()
    }
    if o.json {
        o.format = "json".into()
    }
    ensure!(
        o.format == "json"
            || o.format
                == if o.cmd == "packet" {
                    "markdown"
                } else {
                    "html"
                },
        "choose json, html for report or markdown for packet"
    );
    Ok(o)
}
fn scaffold() -> Result<u8> {
    private("plans")?;
    let mut fresh = false;
    let workspace_id = if Path::new("workspace.json").try_exists()? {
        maintenance::plain(Path::new("workspace.json"))?;
        let w: Workspace = serde_json::from_str(&read("workspace.json")?)
            .map_err(|_| invalid("invalid existing workspace"))?;
        ensure!(
            w.version == 1
                && regex_lite::Regex::new("^[a-z][a-z0-9-]{0,62}$")
                    .unwrap()
                    .is_match(&w.workspace_id),
            "unsupported workspace"
        );
        w.workspace_id
    } else {
        ensure!(
            !Path::new(".local/bindings.json").try_exists()?,
            "restore workspace.json before reusing local bindings"
        );
        format!(
            "local-{}",
            time::OffsetDateTime::now_utc().unix_timestamp_nanos()
        )
    };
    for (path, data) in [
        (".gitignore", "/.local/\n/exports/\n"),
        ("workspace.json", include_str!("workspace.txt")),
        (".local/bindings.json", include_str!("bindings.txt")),
    ] {
        if !Path::new(path).try_exists()? {
            let data = data.replace(
                "\"workspaceId\":\"local\"",
                &format!("\"workspaceId\":\"{workspace_id}\""),
            );
            create(path, data.as_bytes())?;
            fresh |= path != ".gitignore"
        }
    }
    if fresh {
        emit(
            &json!({"next":"Check ignore rules, then use repo add ALIAS PATH for each checkout and run doctor."}),
            true,
        )
    } else {
        return author::list();
    }
    Ok(0)
}
fn execute(o: &Options) -> Result<u8> {
    std::env::set_current_dir(&o.root)?;
    if o.cmd == "preflight" {
        return preflight::run(o);
    }
    private(".local")?;
    let _workspace = lock(".local")?;
    if o.cmd == "init" {
        return scaffold();
    }
    let dir = &format!(".local/changes/{}", o.id);
    private(".local/changes")?;
    private(dir)?;
    let lease = lock(dir)?;
    runner::install();
    if o.cmd == "cleanup" {
        return maintenance::cleanup(dir, o);
    }
    if Path::new(&format!("{dir}/purge-in-progress")).try_exists()? {
        return Err(operational(
            "CLEANUP_PENDING inspect cleanup --include-history",
        ));
    }
    let mut l = Ledger::open(dir)?;
    l.recover(dir)?;
    if o.cmd == "history" {
        return maintenance::history(&l, o);
    }
    let started = std::time::Instant::now();
    let (p, s) = l.refresh(dir, &o.id)?;
    ensure!(
        o.repo.is_empty() || p.scope.contains_key(&o.repo),
        "UNKNOWN_ALIAS {}",
        o.repo
    );
    let result = match o.cmd.as_str() {
        "request" => handoff::request(o, &p, &s, &mut l, dir),
        "packet" | "record" => handoff::handle(o, &p, &s, dir, &mut l),
        "plan" => {
            let old = l.confirmations.last().cloned().unwrap_or_default();
            let changed = old.intent != s.intent;
            if o.confirm {
                l.confirm(dir, &p, &s)?
            }
            let prior = l.confirmations.last().cloned().unwrap_or_default();
            let mut info = json!({"changeId":o.id,"criteria":p.spec.criteria,"decisions":p.spec.decisions,"intent":p.spec.intent,"scope":p.plan.scope,"tasks":p.plan.tasks,"layers":p.layers,"checks":p.plan.links,"questions":p.plan.open_issues,"repositories":s.repos,"changed":changed,"confirmed":l.current==s.intent,"actor":prior.actor,"time":prior.at,"specRevision":p.spec.revision,"planRevision":p.plan.revision,"evidence":evaluate(&p,&s,&l,&now())["results"]});
            info["progress"] = json!(handoff::progress(&p, &s, &l));
            info["exclusions"] = json!(p.spec.exclusions);
            if changed && !old.intent.is_empty() {
                info["previous"] = json!(old);
                info["currentSpec"] = json!(p.text);
                info["currentPlan"] = json!(p.plan_text)
            }
            if o.json {
                emit(&info, true)
            } else {
                report::plan(&info)
            }
            Ok(0)
        }
        "verify" => runner::verify(o, &p, &s, dir, &mut l, &lease),
        _ => {
            let live = evaluate(&p, &s, &l, &now());
            if let Some(path) = &o.against {
                preflight::compare(path, &live)?;
            }
            display(&live, o)
        }
    };
    if o.timings {
        let timing = json!({"stage":o.cmd,"elapsedMs":started.elapsed().as_millis(),"repositories":s.repos.len(),"checks":p.plan.links.len(),"exit":match &result{Ok(code)=>*code,Err(problem)=>problem.0}});
        create(
            &format!(
                "{dir}/timing-{}-{}.ndjson",
                std::process::id(),
                time::OffsetDateTime::now_utc().unix_timestamp_nanos()
            ),
            format!("{timing}\n").as_bytes(),
        )?;
    }
    result
}
fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["guide"] {
        print!("{}", include_str!("guide.txt"));
        return std::process::ExitCode::SUCCESS;
    }
    if args.is_empty()
        || args == ["--help"]
        || (args.len() == 2
            && args[1] == "--help"
            && include_str!("help.txt")
                .lines()
                .any(|line| line.split_whitespace().nth(1) == Some(args[0].as_str())))
    {
        println!("{}", include_str!("help.txt"));
        return std::process::ExitCode::SUCCESS;
    }
    if args == ["--version"] {
        println!("{}", env!("CARGO_PKG_VERSION"));
        return std::process::ExitCode::SUCCESS;
    }
    let mut id = args
        .iter()
        .find(|x| {
            regex_lite::Regex::new(r"^[A-Z]+-[0-9]+$")
                .unwrap()
                .is_match(x)
        })
        .cloned()
        .unwrap_or_default();
    let mut check = None;
    let mut alias = None;
    let result = if matches!(
        args[0].as_str(),
        "repo" | "tool" | "check" | "change" | "doctor" | "setup"
    ) {
        author::run(&args)
    } else {
        parse(args).and_then(|o| {
            id = o.id.clone();
            check = o.check.clone();
            if !o.repo.is_empty() {
                alias = Some(o.repo.clone());
            }
            execute(&o)
        })
    };
    match result {
        Ok(code) => code.into(),
        Err(Problem(code, msg)) => {
            let reason = msg
                .split_whitespace()
                .next()
                .filter(|x| x.bytes().all(|b| b.is_ascii_uppercase() || b == b'_'))
                .unwrap_or(if code == 3 {
                    "INVALID_INPUT"
                } else {
                    "OPERATION_FAILED"
                });
            let criterion = msg.split_whitespace().find(|x| x.starts_with("AC-"));
            let subject = msg.split_whitespace().nth(1);
            if alias.is_none()
                && matches!(
                    reason,
                    "MISSING_SCOPE"
                        | "ROOT_MISSING"
                        | "GIT_INPUT"
                        | "DIRTY_REPO"
                        | "UNKNOWN_ALIAS"
                        | "VERIFY_ONLY"
                        | "CANDIDATE"
                )
            {
                alias = subject.map(str::to_owned);
            }
            if check.is_none()
                && matches!(
                    reason,
                    "DIRTY_INPUT"
                        | "TIMEOUT"
                        | "INVALID_RESULT"
                        | "CHECK_INCONCLUSIVE"
                        | "OPEN_PIPE"
                        | "UNEXPECTED_EXIT"
                        | "LAUNCH_FAILED"
                        | "CANCELLED"
                        | "INPUT_CHANGED"
                        | "STREAM_ERROR"
                )
            {
                check = subject.map(str::to_owned);
            }
            eprintln!(
                "{}",
                json!({"version":1,"changeId":id,"exit":code,"error":msg,"code":reason,"check":check,"alias":alias,"criterion":criterion,"nextAction":maintenance::recovery(reason)})
            );
            code.into()
        }
    }
}
