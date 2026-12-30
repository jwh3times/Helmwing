//! Change-local maintenance. The caller holds writer.lock throughout.
use crate::*;
use regex_lite::Regex;
use std::io::Read;

pub fn plain(path: &Path) -> Result<()> {
    let meta = fs::symlink_metadata(path)?;
    ensure!(
        meta.file_type().is_file(),
        "UNSAFE_ENTRY expected a regular private file"
    );
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        ensure!(
            meta.file_attributes() & 0x400 == 0,
            "UNSAFE_ENTRY Windows reparse point"
        );
    }
    Ok(())
}
pub fn sync(dir: &str) -> Result<()> {
    #[cfg(unix)]
    File::open(dir)?.sync_all()?;
    #[cfg(windows)]
    let _ = dir;
    Ok(())
}
fn digest(path: &Path) -> Result<String> {
    let mut f = File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = [0; 32768];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex(&h.finalize()))
}
pub fn history(l: &Ledger, o: &Options) -> Result<u8> {
    let rows:Vec<_>=l.attempts.iter().map(|a|{
 let (ended,status,reason)=match &a.phase{
 Phase::Running=>("","inconclusive","RUN_INTERRUPTED"),
 Phase::Finished{ended,outcome}=>{let (state,reason)=match outcome{
 Outcome::Passed(x)=>("passed",x), Outcome::Failed(x)=>("failed",x), Outcome::Inconclusive(x)=>("inconclusive",x)};
 (ended.as_str(),state,reason.as_str())}};
 json!({"check":a.check,"sequence":a.sequence,"started":a.started,"ended":ended,"status":status,"reason":reason,"inputs":a.inputs.iter().map(|(k,v)|(k,&v.head)).collect::<BTreeMap<_,_>>()})
 }).collect();
    emit(
        &json!({"changeId":o.id,"generation":l.generation,"attempts":rows,"notice":"Historical outcomes only. Run status for current credit."}),
        o.json,
    );
    Ok(0)
}
pub fn cleanup(dir: &str, o: &Options) -> Result<u8> {
    let marker = format!("{dir}/purge-in-progress");
    let pending = Path::new(&marker).try_exists()?;
    if pending {
        plain(Path::new(&marker))?;
        ensure!(
            o.purge && fs::read(&marker)? == b"Helmwing cleanup v1",
            "CLEANUP_PENDING inspect cleanup --include-history"
        );
    }
    let pattern=Regex::new(r"^(?:capture-[0-9]+-(stdout|stderr)\.log|inputs-[0-9]+-[0-9]+|pending-[0-9]+-[0-9]+|timing-[0-9]+-[0-9]+\.ndjson)$").unwrap();
    let ledger = Regex::new(r"^[0-9]{8}-[0-9a-f]{64}\.json$").unwrap();
    let seal = Regex::new(r"^seal-[0-9]{8}-[0-9a-f]{64}$").unwrap();
    let mut files = Map::new();
    let mut total = 0u64;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if !pattern.is_match(&name)
            && !(o.purge && (ledger.is_match(&name) || seal.is_match(&name)))
        {
            continue;
        }
        let path = entry.path();
        plain(&path)?;
        let size = fs::metadata(&path)?.len();
        let sha = digest(&path)?;
        if ledger.is_match(&name) {
            ensure!(
                name[9..73] == sha,
                "STATE_CORRUPT preserve damaged history for manual recovery"
            );
        }
        if seal.is_match(&name) {
            ensure!(size == 0, "STATE_CORRUPT unexpected checkpoint");
        }
        total += size;
        files.insert(name, json!({"bytes":size,"sha256":sha}));
    }
    let token = hash(&(
        "cleanup-v1",
        fs::canonicalize(dir)?,
        o.purge,
        pending,
        &files,
    ));
    let action = !o.apply.is_empty();
    if action {
        ensure!(
            o.apply == token,
            "CLEANUP_CHANGED preview again with the same scope"
        );
        if o.purge && !pending {
            create(&marker, b"Helmwing cleanup v1")?;
            sync(dir)?;
        }
        for (name, expected) in &files {
            let path = Path::new(dir).join(name);
            plain(&path)?;
            ensure!(
                digest(&path)? == expected["sha256"],
                "CLEANUP_CHANGED inspect files before retry"
            );
            fs::remove_file(path)?;
        }
        sync(dir)?;
        if o.purge {
            fs::remove_file(marker)?;
            sync(dir)?;
        }
    }
    emit(
        &json!({"changeId":o.id,"location":dir,"includeHistory":o.purge,"interruptedCleanup":pending,"removed":action,"bytes":total,"files":files,"confirmationToken":if action{None}else{Some(token)},"preserved":"Source, plans, bindings, exports, unrelated files, other changes and writer.lock"}),
        o.json,
    );
    Ok(0)
}
pub fn recovery(code: &str) -> &'static str {
    match code {
        "LOCK_BUSY" => "Wait for the active writer. Do not remove writer.lock.",
        "STATE_CORRUPT" => {
            "Preserve the damaged history. Restore a complete trusted backup or start a new control directory."
        }
        "CLEANUP_PENDING" | "CLEANUP_CHANGED" => {
            "Run cleanup with the original scope and review the new inventory before applying it."
        }
        "STALE_REQUEST" | "REQUEST_USED" => {
            "Issue a new request with request ID --check NAME and repeat the observation."
        }
        "INVALID_RESULT" => {
            "Inspect the structured result format, check ID, status and exit code. Retry after correcting the harness."
        }
        "PLAN_REQUIRED" | "REVISION" | "OPEN_ISSUES" => {
            "Review revisions and questions using plan, then confirm the corrected plan."
        }
        "TRUST_REQUIRED" => {
            "Preview the exact selection with verify --dry-run. Review it and grant fresh one-use consent."
        }
        "CANCELLED" | "RUN_INTERRUPTED" | "TIMEOUT" | "CHECK_INCONCLUSIVE" | "OPEN_PIPE" => {
            "Inspect history and remaining processes. Resolve the interruption and preview verify --retry --dry-run."
        }
        "SUPERVISION_FAILED" => {
            "Check Windows job permissions. The check was stopped before it could run."
        }
        "LAUNCH_FAILED" | "TOOL_MISSING" => {
            "Check the bound executable and permissions, then preview verification again."
        }
        "INPUT_CHANGED" | "DIRTY_INPUT" | "CANDIDATE" => {
            "Inspect git status and git ls-files --eol. Review line endings and local changes before committing and refreshing the handoff."
        }
        "INVALID_EVIDENCE" => {
            "Select a full v1 JSON report from report --json. Check the file and its timestamp."
        }
        "EVIDENCE_MISMATCH" => {
            "Run status and inspect the live results. Reverify affected work before sharing a fresh unfiltered report."
        }
        "PLAN_CYCLE" => "Break the displayed prerequisite cycle and increment the plan revision.",
        "COVERAGE_GAP" => {
            "Link mandatory automated evidence to every assigned criterion and include an integration check."
        }
        "GIT_INPUT" | "ROOT_MISSING" | "ROOT_OVERLAP" => {
            "Check the binding, Git installation, base revision and unique repository root."
        }
        "OBSOLETE_PACKET" => {
            "Inspect plan progress and issue a fresh packet after prerequisites return."
        }
        "IO_ERROR" => "Check storage, permissions and the destination. Exports require a new file.",
        _ => "Inspect the indicated field or check and retry after correcting its input.",
    }
}
