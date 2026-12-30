//! Local setup inspection never creates a ledger, recovers an attempt or authorizes a run.
use crate::*;

pub fn compare(path: &str, live: &Value) -> Result<()> {
    let bad = || invalid("INVALID_EVIDENCE expected a complete v1 JSON report");
    maintenance::plain(Path::new(path)).map_err(|_| bad())?;
    let text = read(path).map_err(|_| bad())?;
    let saved: SavedReport = decode(
        "report",
        &text,
        include_str!("../schemas/report.schema.json"),
    )
    .map_err(|_| bad())?;
    handoff::time_ok(&saved.time).map_err(|_| bad())?;
    ensure!(
        saved.workspace_id == live["workspaceId"] && saved.change_id == live["changeId"],
        "EVIDENCE_MISMATCH different workspace or change"
    );
    // Only generation time varies between identical live projections.
    let mut expected = json!(saved);
    expected["time"] = live["time"].clone();
    ensure!(
        expected == *live,
        "EVIDENCE_MISMATCH report differs from current evidence"
    );
    Ok(())
}

fn existing_state(dir: &str) -> Result<Option<File>> {
    check_directory(".local")?;
    maintenance::plain(Path::new(".local/bindings.json"))?;
    for path in [".local/changes", dir] {
        match fs::symlink_metadata(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            _ => check_directory(path)?,
        }
    }
    let lock_path = Path::new(dir).join("writer.lock");
    if !lock_path.try_exists()? {
        return Err(operational("STATE_CORRUPT missing writer lock"));
    }
    maintenance::plain(&lock_path)?;
    let f = File::open(lock_path)?;
    f.try_lock_shared()
        .map_err(|_| operational("LOCK_BUSY wait for active operation"))?;
    if Path::new(dir).join("purge-in-progress").try_exists()? {
        return Err(operational(
            "CLEANUP_PENDING inspect cleanup --include-history",
        ));
    }
    Ok(Some(f))
}

pub fn privacy(findings: &mut Vec<Value>) -> Result<()> {
    // An empty .git directory in an ancestor is not a worktree. If a real
    // worktree marker exists, failure to inspect its index must fail closed.
    let in_git = std::env::current_dir()?.ancestors().any(|d| {
        let marker = d.join(".git");
        marker.is_file() || marker.join("HEAD").exists()
    });
    if in_git
        && !git(
            ".",
            "control",
            &["ls-files", "-z", "--", ".local", "exports"],
        )?
        .is_empty()
    {
        findings.push(json!({"code":"PRIVATE_TRACKED","nextAction":"Review tracked .local and exports files before sharing this workspace."}));
    }
    let rules = if !in_git && Path::new(".gitignore").try_exists()? {
        maintenance::plain(Path::new(".gitignore"))?;
        read(".gitignore")?
    } else {
        String::new()
    };
    for folder in [".local", "exports"] {
        let ignored = if in_git {
            git(
                ".",
                "control",
                &["check-ignore", "--no-index", "--", &format!("{folder}/")],
            )
            .is_ok()
        } else {
            // Without a Git worktree only recognize the simple scaffold rules.
            rules
                .lines()
                .any(|r| r.trim_start_matches('/') == format!("{folder}/"))
                && !rules.lines().any(|r| r.starts_with('!'))
        };
        if !ignored {
            findings.push(json!({"code":"PRIVATE_IGNORE","directory":folder,
                "nextAction":format!("Exclude /{folder}/ in the coordination .gitignore and check for overrides.")}));
        }
    }
    Ok(())
}

pub fn run(o: &Options) -> Result<u8> {
    let dir = format!(".local/changes/{}", o.id);
    let lease = existing_state(&dir)?;
    let ledger = if lease.is_some() {
        Ledger::open(&dir)?
    } else {
        Ledger::default()
    };
    let p = Project::load(&o.id)?;
    ledger.check_revisions(&p)?;
    let s = inspect(&p)?;
    let mut findings = vec![];
    privacy(&mut findings)?;
    if ledger
        .attempts
        .iter()
        .any(|a| matches!(a.phase, Phase::Running))
    {
        findings.push(json!({"code":"RUN_INTERRUPTED","nextAction":"Run status to recover the interrupted attempt, then inspect history."}));
    }
    if !p.plan.open_issues.is_empty() {
        findings.push(json!({"code":"OPEN_ISSUES","nextAction":"Resolve open plan questions before confirmation."}));
    }
    let mut repositories = vec![];
    for (alias, r) in &s.repos {
        let mode = &p.scope[alias].mode;
        repositories
            .push(json!({"alias":alias,"mode":mode,"dirty":r.dirty,"atBase":r.base==r.head}));
        if *mode != Mode::Excluded && r.dirty {
            findings.push(json!({"code":"DIRTY_REPO","alias":alias,"nextAction":"Review and commit or restore the intended inputs."}));
        }
        if *mode == Mode::VerifyOnly && r.head != r.base {
            findings.push(json!({"code":"VERIFY_ONLY","alias":alias,"nextAction":"Restore the reviewed baseline."}));
        }
    }
    #[cfg(unix)]
    for (check, c) in &p.ctx.checks {
        use std::os::unix::fs::PermissionsExt;
        if s.executables.contains_key(check)
            && fs::metadata(&p.ctx.tools[&c.tool])?.permissions().mode() & 0o111 == 0
        {
            findings.push(json!({"code":"TOOL_PERMISSIONS","check":check,"nextAction":"Bind a reviewed executable with execute permission."}));
        }
    }
    // Do not imply that a setup check can establish current review credit.
    let confirmed = ledger.current == s.intent && p.plan.open_issues.is_empty();
    let next = if !findings.is_empty() {
        "Correct the findings and repeat preflight."
    } else if !confirmed {
        "Review the plan before confirming it."
    } else {
        "Run status for current evidence and handoff gaps."
    };
    emit(
        &json!({"version":1,"changeId":o.id,"setupOk":findings.is_empty(),
        "confirmed":confirmed,"repositories":repositories,"automatedChecks":s.executables.len(),
        "criteria":p.spec.criteria.len(),"findings":findings,"nextAction":next}),
        o.json,
    );
    Ok(if findings.is_empty() { 0 } else { 2 })
}
