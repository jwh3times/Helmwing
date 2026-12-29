use crate::*;
use regex_lite::Regex;
use std::sync::LazyLock;

pub static CATALOG: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("../fixture/observations.json")).unwrap());
static PRIVATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)([/\\]|[\x00-\x1f]|secret|token|bearer|password|api[ _-]?key|credential|private key|ghp_|sk-|@|[a-z0-9_=-]{32,})").unwrap()
});
pub fn safe(s: &str) -> &str {
    if PRIVATE.is_match(s) {
        "[withheld — inspect locally]"
    } else {
        s
    }
}

#[derive(PartialEq, Debug)]
pub enum Evidence<'a> {
    Missing,
    Stale,
    Passed(&'a str),
    Failed(&'a str),
    Inconclusive(&'a str),
}
impl Evidence<'_> {
    pub fn retryable(&self) -> bool {
        matches!(self, Self::Missing | Self::Stale | Self::Inconclusive(_))
    }
    fn describe(&self) -> (&str, &str, String, &str) {
        match self {
            Self::Missing => (
                "missing",
                "",
                "No attempt recorded.".into(),
                "Run the check.",
            ),
            Self::Stale => (
                "stale",
                "",
                "No credit for this input set. Previous attempt is stale.".into(),
                "Review changed inputs and rerun.",
            ),
            Self::Inconclusive(r) => (
                "inconclusive",
                "",
                format!("No verdict. {r}"),
                "Inspect the runner and retry.",
            ),
            Self::Passed(r) => (
                "passed",
                r,
                "Check passed (exit 0).".into(),
                "Review evidence.",
            ),
            Self::Failed(r) => (
                "failed",
                r,
                "Assertion failed (exit 1).".into(),
                "Fix the discrepancy and rerun this check.",
            ),
        }
    }
}
pub fn latest<'a>(l: &'a Ledger, s: &Snapshot, id: &str) -> (Evidence<'a>, usize) {
    let Some(a) = l.attempts.iter().rev().find(|a| a.check == id) else {
        return (Evidence::Missing, 0);
    };
    let state = if a.key != l.key(s, id) || s.dirty.contains(id) {
        Evidence::Stale
    } else {
        match &a.phase {
            Phase::Running => Evidence::Inconclusive("RUN_INTERRUPTED"),
            Phase::Finished { outcome, .. } => match outcome {
                Outcome::Inconclusive(x) => Evidence::Inconclusive(x),
                Outcome::Passed(x) => Evidence::Passed(x),
                Outcome::Failed(x) => Evidence::Failed(x),
            },
        }
    };
    (state, a.sequence)
}
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Clone, Copy)]
#[serde(rename_all = "kebab-case")]
enum Decision {
    ReadyForReview,
    ReviewRequired,
    Blocked,
    PlanRequired,
}
fn contribution(e: &Evidence, required: bool) -> Decision {
    match (required, e) {
        (false, _) | (_, Evidence::Passed(_)) => Decision::ReadyForReview,
        (true, Evidence::Failed(_)) => Decision::Blocked,
        (true, _) => Decision::ReviewRequired,
    }
}
pub fn evaluate(p: &Project, s: &Snapshot, l: &Ledger, stamp: &str) -> Value {
    let mut decision = Decision::ReadyForReview;
    let mut blockers = vec![];
    let mut commits = vec![];
    let mut results = vec![];
    let confirmed = l.current == s.intent && p.plan.open_issues.is_empty();
    if !confirmed {
        decision = Decision::PlanRequired;
        blockers.push("Resolve questions and confirm the current plan.".into())
    }
    for a in &p.ctx.w.repositories {
        if p.scope[a].mode == Mode::Excluded {
            continue;
        }
        let r = &s.repos[a];
        commits.push(json!({"alias":a,"candidate":r.head,"base":r.base}));
        if r.dirty {
            blockers.push(format!(
                "{a} has uncommitted changes. Commit or clean it first."
            ));
            decision = decision.max(Decision::ReviewRequired)
        }
    }
    for (a, scope) in &p.scope {
        if scope.mode == Mode::VerifyOnly && s.repos[a].base != s.repos[a].head {
            blockers.push(format!("{a} · verify-only · restore baseline"));
            decision = decision.max(Decision::ReviewRequired);
        }
    }
    if confirmed {
        for (id, item) in handoff::progress(p, s, l) {
            if item.state != "returned" {
                decision = decision.max(Decision::ReviewRequired);
                blockers.push(format!(
                    "{} · {} · {} · {}",
                    safe(&id),
                    item.repo,
                    item.state,
                    item.action
                ));
            }
        }
    } else {
        for q in &p.plan.open_issues {
            blockers.push(safe(q).into());
        }
    }
    let deps:Vec<_>=p.plan.tasks.iter().map(|t|json!({"task":safe(&t.id),"requires":t.requires.iter().map(|r|safe(r)).collect::<Vec<_>>()})).collect();
    let criteria: Vec<_> = p
        .spec
        .criteria
        .iter()
        .map(|c| json!({"id":c.id,"text":safe(&c.text)}))
        .collect();
    let text: Map<_> = p
        .spec
        .criteria
        .iter()
        .map(|a| (a.id.clone(), safe(&a.text)))
        .collect();
    for link in &p.plan.links {
        let id = &link.check;
        if let Some((aliases, prompt)) = p.ctx.human(id) {
            let owner = safe(&p.scope[&aliases[0]].owner);
            let entry = l
                .book
                .observations
                .iter()
                .enumerate()
                .rev()
                .find(|(_, (_, v))| v.check == *id);
            let (status, observed, n) = match entry {
                None => ("missing", "No human observation recorded.".into(), 0),
                Some((i, (key, v)))
                    if confirmed && *key == l.key(s, id) && !s.dirty.contains(id) =>
                {
                    (
                        v.outcome.as_str(),
                        format!(
                            "Self-reported by {} · {} · {}",
                            safe(&v.actor),
                            v.time,
                            safe(&v.statement)
                        ),
                        i + 1,
                    )
                }
                Some((i, _)) => ("stale", "Earlier self-report is stale.".into(), i + 1),
            };
            if link.required && status != "passed" {
                decision = decision.max(if status == "failed" {
                    Decision::Blocked
                } else {
                    Decision::ReviewRequired
                });
                blockers.push(format!(
                    "{} · {id} · {status} · {owner}",
                    link.criteria.join(", ")
                ));
            }
            results.push(json!({"check":id,"owner":owner,"expected":safe(prompt),"observed":observed,"required":link.required,"nextAction":if status=="passed"{"Review self-report."}else{"Record a current observation."},"inputs":aliases,"source":if n==0{"none"}else{"human"},"criteria":link.criteria,"sequence":n,"status":status}));
            continue;
        }
        let c = &p.ctx.checks[id];
        let (mut e, n) = latest(l, s, id);
        if !confirmed && n != 0 {
            e = Evidence::Stale
        }
        let owner = safe(&p.scope[&c.cwd].owner);
        let (status, reason, mut observed, mut action) = e.describe();
        let mut expected = link
            .criteria
            .iter()
            .map(|a| text[a])
            .collect::<Vec<_>>()
            .join(" ");
        if let Some(d) = CATALOG
            .get(reason)
            .filter(|d| d["Status"] == status && d["Check"] == *id)
        {
            observed = d["Observed"].as_str().unwrap().into();
            if let Some(x) = d["Expected"].as_str() {
                expected = x.into()
            }
            if let Some(x) = d["Action"].as_str() {
                action = x
            }
        }
        let verdict = contribution(&e, link.required);
        if verdict != Decision::ReadyForReview {
            blockers.push(format!(
                "{} · {id} · {status} · {owner}",
                link.criteria.join(", ")
            ))
        }
        decision = decision.max(verdict);
        results.push(json!({"check":id,"owner":owner,"expected":expected,"observed":observed,"required":link.required,"nextAction":action,"inputs":c.inputs,"source":if n==0{"none"}else{"runner"},"criteria":link.criteria,"sequence":n,"status":status}));
    }
    json!({"version":1,"workspaceId":p.ctx.w.workspace_id,"changeId":p.spec.change_id,"specRevision":p.spec.revision,"planRevision":p.plan.revision,"time":stamp,"decision":decision,"snapshotId":format!("C-{}",&hash(&(&p.ctx.w.workspace_id,&p.spec.change_id,p.spec.revision,p.plan.revision,&criteria,&deps,&commits,&results,&blockers,decision))[..16]),"criteria":criteria,"dependencies":deps,"commits":commits,"results":results,"blockers":blockers,"freshnessNotice":"Snapshot only. Recheck status against current commits before review. Verification grants no approval to merge or deploy."})
}
pub fn criterion_state(rows: &[Value], id: &Value) -> &'static str {
    let mut state = "uncovered";
    for row in rows {
        if row["required"] == true && row["criteria"].as_array().unwrap().contains(id) {
            if row["status"] == "failed" {
                return "blocked";
            }
            if row["status"] != "passed" {
                state = "review required"
            } else if state == "uncovered" {
                state = "satisfied"
            }
        }
    }
    state
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn precedence() {
        use Decision::*;
        assert!(
            PlanRequired > Blocked && Blocked > ReviewRequired && ReviewRequired > ReadyForReview
        );
        assert_eq!(contribution(&Evidence::Failed("x"), false), ReadyForReview);
        assert_eq!(contribution(&Evidence::Failed("x"), true), Blocked)
    }
    #[test]
    fn retry() {
        assert!(Evidence::Stale.retryable());
        assert!(!Evidence::Failed("x").retryable());
        assert!(!Evidence::Passed("ok").retryable());
        assert!(Evidence::Inconclusive("cancel").retryable())
    }
    #[test]
    fn sensitive_text() {
        assert_eq!(safe("Jane"), "Jane");
        assert!(safe("/home/test").starts_with("[withheld"))
    }
    #[test]
    fn combined() {
        let rows = json!([{"required":true,"status":"failed","criteria":["AC-01","AC-02"]}]);
        for x in ["AC-01", "AC-02"] {
            assert_eq!(
                criterion_state(rows.as_array().unwrap(), &json!(x)),
                "blocked"
            )
        }
    }
}
