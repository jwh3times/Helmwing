//! Deterministic decision rules. Callers establish freshness and validate coverage
//! before supplying evidence. No Git, ledger, clock, or presentation dependencies.
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Decision {
    ReadyForReview,
    ReviewRequired,
    Blocked,
    PlanRequired,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum State {
    Passed,
    Failed,
    Missing,
    Stale,
    Inconclusive,
}

impl State {
    pub fn parse(value: &str) -> Self {
        match value {
            "passed" => Self::Passed,
            "failed" => Self::Failed,
            "missing" => Self::Missing,
            "stale" => Self::Stale,
            _ => Self::Inconclusive,
        }
    }

    pub fn decision(self, required: bool) -> Decision {
        match (required, self) {
            (false, _) | (_, Self::Passed) => Decision::ReadyForReview,
            (_, Self::Failed) => Decision::Blocked,
            _ => Decision::ReviewRequired,
        }
    }
}

pub struct Evidence<'a> {
    pub check: &'a str,
    pub state: State,
    pub required: bool,
    pub criteria: &'a [String],
}

#[derive(Debug)]
pub struct Evaluation<'a> {
    pub decision: Decision,
    pub criteria: BTreeMap<&'a str, Decision>,
    pub blocking_checks: Vec<&'a str>,
}

pub fn evaluate<'a>(
    confirmed: bool,
    pending_work: bool,
    criteria: impl IntoIterator<Item = &'a str>,
    rows: &[Evidence<'a>],
) -> Evaluation<'a> {
    let mut overall = if !confirmed {
        Decision::PlanRequired
    } else if pending_work {
        Decision::ReviewRequired
    } else {
        Decision::ReadyForReview
    };
    let mut states: BTreeMap<&str, Option<Decision>> =
        criteria.into_iter().map(|id| (id, None)).collect();
    let mut blocking_checks = Vec::new();
    if states.is_empty() {
        overall = Decision::PlanRequired;
    }
    for row in rows.iter().filter(|row| row.required) {
        let verdict = row.state.decision(true);
        overall = overall.max(verdict);
        if verdict != Decision::ReadyForReview {
            blocking_checks.push(row.check)
        }
        for id in row.criteria {
            if let Some(slot) = states.get_mut(id.as_str()) {
                *slot = Some(slot.unwrap_or(Decision::ReadyForReview).max(verdict));
            } else {
                overall = Decision::PlanRequired;
            }
        }
    }
    let criteria = states
        .into_iter()
        .map(|(id, state)| {
            let verdict = state.unwrap_or(Decision::PlanRequired);
            overall = overall.max(verdict);
            (id, verdict)
        })
        .collect();
    Evaluation {
        decision: overall,
        criteria,
        blocking_checks,
    }
}

#[test]
fn fail_closed() {
    use Decision::*;
    let ids = ["AC-01".to_string()];
    let row = |state, required| Evidence {
        state,
        required,
        check: "combined",
        criteria: &ids,
    };
    let run = |rows: &[Evidence]| evaluate(true, false, ["AC-01"], rows).decision;
    assert_eq!(run(&[row(State::Passed, false)]), PlanRequired);
    assert_eq!(
        run(&[row(State::Passed, true), row(State::Failed, false)]),
        ReadyForReview
    );
    assert_eq!(
        run(&[row(State::Stale, true), row(State::Failed, true)]),
        Blocked
    );
    assert_eq!(
        run(&[row(State::parse("unexpected"), true)]),
        ReviewRequired
    );
    assert_eq!(
        evaluate(false, true, ["AC-01"], &[row(State::Failed, true)]).decision,
        PlanRequired
    );
}
