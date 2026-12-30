use crate::*;
use std::io::Write;

pub fn private(path: &str) -> Result<()> {
    #[cfg(windows)]
    let b = fs::DirBuilder::new();
    #[cfg(unix)]
    let mut b = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        b.mode(0o700);
    }
    if let Err(e) = b.create(path)
        && e.kind() != io::ErrorKind::AlreadyExists
    {
        return Err(e.into());
    }
    check_directory(path)
}
pub fn check_directory(path: &str) -> Result<()> {
    ensure!(
        fs::symlink_metadata(path)?.file_type().is_dir(),
        "unsafe directory {path}"
    );
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        ensure!(
            fs::symlink_metadata(path)?.file_attributes() & 0x400 == 0,
            "UNSAFE_ENTRY reject reparse points"
        );
    }
    Ok(())
}
// Link a fully written sibling into place. Never replace an existing export.
pub fn export(path: &str, data: &[u8]) -> Result<()> {
    let dest = Path::new(path);
    let parent = dest
        .parent()
        .ok_or_else(|| invalid("invalid export path"))?;
    let tmp = parent.join(format!(
        ".hw-export-{}-{}",
        std::process::id(),
        time::OffsetDateTime::now_utc().unix_timestamp_nanos()
    ));
    let tmp = tmp
        .to_str()
        .ok_or_else(|| invalid("non-UTF8 export path"))?;
    create(tmp, data)?;
    let result = fs::hard_link(tmp, dest);
    fs::remove_file(tmp)?;
    result?;
    maintenance::sync(parent.to_str().filter(|p| !p.is_empty()).unwrap_or("."))?;
    Ok(())
}
pub fn create(path: &str, bytes: &[u8]) -> Result<()> {
    let mut o = fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    let mut f = o.create_new(true).write(true).open(path)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    Ok(())
}
pub fn lock(dir: &str) -> Result<File> {
    let mut o = fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    let path = Path::new(dir).join("writer.lock");
    if fs::symlink_metadata(&path).is_ok() {
        maintenance::plain(&path)?;
    }
    let f = o
        .create(true)
        .read(true)
        .write(true)
        .open(format!("{dir}/writer.lock"))?;
    f.try_lock()
        .map_err(|_| operational("LOCK_BUSY wait for active operation"))?;
    Ok(f)
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Outcome {
    Passed(String),
    Failed(String),
    Inconclusive(String),
}
#[derive(Serialize, Deserialize)]
pub enum Phase {
    Running,
    Finished { ended: String, outcome: Outcome },
}
#[derive(Serialize, Deserialize)]
pub struct Attempt {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<runner::Detail>,
    pub check: String,
    pub sequence: usize,
    pub started: String,
    pub key: String,
    pub inputs: Map<Repo>,
    pub environment: String,
    pub tool_hash: String,
    pub definition: Check,
    pub phase: Phase,
}
#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Approval {
    pub intent: String,
    pub text: String,
    pub plan: String,
    pub actor: String,
    pub at: String,
    pub revision: u64,
    pub spec_revision: u64,
    pub repos: Map<Repo>,
}
#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Ledger {
    pub book: handoff::Book,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grant: Option<String>,
    pub generation: usize,
    pub confirmations: Vec<Approval>,
    pub attempts: Vec<Attempt>,
    pub current: String,
    pub last: Map<String>,
    pub epoch: Map<usize>,
}
impl Ledger {
    pub fn open(dir: &str) -> Result<Self> {
        let mut files = Vec::new();
        let mut seals = vec![];
        for entry in fs::read_dir(dir)? {
            let f = entry?.file_name().to_string_lossy().to_string();
            if let Some(seal) = f.strip_prefix("seal-") {
                seals.push(format!("{seal}.json"));
            }
            if f.ends_with(".json") {
                maintenance::plain(&Path::new(dir).join(&f))?;
                files.push(f)
            }
        }
        files.sort();
        if files
            .iter()
            .enumerate()
            .any(|(i, x)| !x.starts_with(&format!("{:08}-", i + 1)))
            || seals.iter().any(|s| files.binary_search(s).is_err())
        {
            return Err(operational(
                "STATE_CORRUPT missing or duplicate published generation",
            ));
        }
        let Some(file) = files.last() else {
            return Ok(Self::default());
        };
        let b = fs::read(format!("{dir}/{file}"))?;
        let bad = || {
            operational(
                "STATE_CORRUPT restore a complete backup or initialize a new coordination directory",
            )
        };
        let l: Self = serde_json::from_slice(&b).map_err(|_| bad())?;
        if l.generation != files.len() || file != &l.filename() {
            return Err(bad());
        }
        Ok(l)
    }
    pub fn recover(&mut self, dir: &str) -> Result<()> {
        let mut changed = false;
        for attempt in &mut self.attempts {
            if matches!(attempt.phase, Phase::Running) {
                attempt.phase = Phase::Finished {
                    ended: now(),
                    outcome: Outcome::Inconclusive("RUN_INTERRUPTED".into()),
                };
                changed = true;
            }
        }
        if changed {
            self.save(dir)?;
        }
        Ok(())
    }
    fn filename(&self) -> String {
        format!("{:08}-{}.json", self.generation, hash(self))
    }
    pub fn save(&mut self, dir: &str) -> Result<()> {
        self.publish(dir, || Ok(()))
    }
    fn publish(&mut self, dir: &str, after_sync: impl FnOnce() -> Result<()>) -> Result<()> {
        self.generation += 1;
        let path = format!(
            "{dir}/pending-{}-{}",
            std::process::id(),
            time::OffsetDateTime::now_utc().unix_timestamp_nanos()
        );
        create(&path, &serde_json::to_vec(self).unwrap())?;
        after_sync()?;
        let name = self.filename();
        fs::rename(path, format!("{dir}/{name}"))?;
        maintenance::sync(dir)?;
        create(
            &format!("{dir}/seal-{}", name.trim_end_matches(".json")),
            b"",
        )?;
        maintenance::sync(dir)?;
        Ok(())
    }
    fn observe(&mut self, s: &Snapshot) -> bool {
        let mut changed = false;
        if !self.current.is_empty() && self.current != s.intent {
            self.current.clear();
            changed = true
        }
        for (a, r) in &s.repos {
            let id = format!("repo:{a}");
            let x = hash(&(&r.head, &r.base, r.dirty));
            if self.last.get(&id) != Some(&x) {
                *self.epoch.entry(id.clone()).or_default() += 1;
                self.last.insert(id, x);
                changed = true;
            }
        }
        for (id, key) in &s.keys {
            let x = hash(&(key, s.dirty.contains(id)));
            if self.last.get(id) != Some(&x) {
                *self.epoch.entry(id.clone()).or_default() += 1;
                self.last.insert(id.clone(), x);
                changed = true
            }
        }
        changed
    }
    pub fn refresh(&mut self, dir: &str, id: &str) -> Result<(Project, Snapshot)> {
        let pair = Project::load(id).and_then(|p| Ok((inspect(&p)?, p)));
        match pair {
            Ok((s, p)) => {
                if self.observe(&s) {
                    self.save(dir)?
                }
                Ok((p, s))
            }
            Err(e) => {
                if !self.current.is_empty() {
                    self.current.clear();
                    for epoch in self.epoch.values_mut() {
                        *epoch += 1
                    }
                    self.save(dir)?
                }
                Err(e)
            }
        }
    }
    pub fn key(&self, s: &Snapshot, id: &str) -> String {
        hash(&(&s.keys[id], self.epoch[id]))
    }
    pub fn confirm(&mut self, dir: &str, p: &Project, s: &Snapshot) -> Result<()> {
        for (a, r) in &s.repos {
            if p.scope[a].mode == Mode::VerifyOnly {
                ensure!(
                    r.head == r.base && !r.dirty,
                    "VERIFY_ONLY {a} restore the clean baseline"
                );
            }
        }
        ensure!(
            p.plan.open_issues.is_empty(),
            "OPEN_ISSUES resolve questions first"
        );
        self.check_revisions(p)?;
        if self.current != s.intent {
            self.add_confirmation(dir, p, s)?;
        }
        Ok(())
    }
    pub fn check_revisions(&self, p: &Project) -> Result<()> {
        let Some(old) = self.confirmations.last() else {
            return Ok(());
        };
        ensure!(
            p.plan.revision >= old.revision && p.spec.revision >= old.spec_revision,
            "REVISION rollback forbidden"
        );
        ensure!(
            p.spec.revision > old.spec_revision || p.text == old.text,
            "REVISION increment spec and plan"
        );
        ensure!(
            p.plan.revision > old.revision || p.plan_text == old.plan,
            "REVISION increment plan"
        );
        Ok(())
    }
    fn add_confirmation(&mut self, dir: &str, p: &Project, s: &Snapshot) -> Result<()> {
        #[cfg(unix)]
        let actor = {
            let uid = unsafe { libc::geteuid() }.to_string();
            fs::read_to_string("/etc/passwd")
                .unwrap_or_default()
                .lines()
                .find(|line| line.split(':').nth(2) == Some(uid.as_str()))
                .map(|line| line.split(':').next().unwrap().to_owned())
                .unwrap_or(uid)
        };
        #[cfg(windows)]
        let actor = std::env::var("USERNAME").unwrap_or_default();
        ensure!(!actor.trim().is_empty(), "set local operator username");
        self.confirmations.push(Approval {
            intent: s.intent.clone(),
            text: p.text.clone(),
            plan: p.plan_text.clone(),
            actor,
            at: now(),
            revision: p.plan.revision,
            spec_revision: p.spec.revision,
            repos: s.repos.clone(),
        });
        self.current = s.intent.clone();
        for k in s.keys.keys() {
            *self.epoch.get_mut(k).unwrap() += 1
        }
        self.save(dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interrupted_publish_cannot_award_credit() {
        let tmp = std::env::temp_dir().join(format!(
            "hw-write-{}-{}",
            std::process::id(),
            time::OffsetDateTime::now_utc().unix_timestamp_nanos()
        ));
        fs::create_dir(&tmp).unwrap();
        let dir = tmp.to_str().unwrap();
        let mut l = Ledger::default();
        l.current = "prior".into();
        l.save(dir).unwrap();
        l.current = "unpublished".into();
        let err = l
            .publish(dir, || Err(operational("simulated loss after sync")))
            .unwrap_err();
        assert_eq!(err.0, 4);
        let mut next = Ledger::open(dir).unwrap();
        assert_eq!(next.generation, 1);
        assert_eq!(next.current, "prior");
        next.save(dir).unwrap();
        assert_eq!(Ledger::open(dir).unwrap().generation, 2);
        fs::remove_dir_all(&tmp).unwrap();
    }
}
