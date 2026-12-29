# M0 pilot runbook

Before onboarding, identify two teams, three independent reviewers, a volunteer lead per team, a pilot owner and a stop authority. Agree on allowed repositories, retention, cleanup and permission to collect timing data. Keep identifiers pseudonymous. No code, prompts, credentials or private paths in the worksheet.

## Protocol

- Sample at least five baseline changes before onboarding. Match later trials on repository count, criteria count and complexity. Use active minutes from opening the change to correctly naming scope, blockers and next step. Pause for queues. Count plan preparation separately.
- Qualify AT01–AT08 on both platforms. Use ten seeded mismatches and five valid controls with expected outcomes written down before the trial. Include an omitted consumer and undeclared behavior that the test suite cannot see. Missing evidence is safe uncertainty, not a detected mismatch.
- Observe a new user installing on an already configured machine. Measure time to a first portable report. Ask a reviewer unfamiliar with the work to name the rule, owner and corrective action without coaching.
- During four weeks target ten real changes. Log eligibility and voluntary reuse separately from mandated runs. Extend recruitment if the sample is too small. Record any wrong ready result or accidental disclosure immediately and pause.
- Report baseline and pilot medians, sample counts, range and confounders. Improvement equals 1 minus pilot median divided by comparable baseline median. A zero baseline is unscorable. Repeat use requires a subsequent eligible change.

## Review meeting

Require zero unsafe ready results, at least eight detected and attributed mismatches, at most one false block on five valid cases, at least 25% less median active review time without more misses, median setup within 30 minutes and voluntary reuse by a lead at both teams. Record the evidence for each. Use PRD section 13 for advance, revise, pause or narrow decisions. Do not treat a small pilot as a population estimate.

## Current decision

**Hold M1.** [decision.json](decision.json) records zero enrolled teams and no real observations. The owner is unassigned. Appoint a decision owner and stop authority, confirm local data handling and collect the baseline before training. Do not count a generated fixture, a self-test or a scripted handoff as a participant. [The independent exercise](HANDOFF.md) is for a receiving team.

## Predeclared automated controls

Run the controls on disposable checkouts with `python -B tools/trials.py ../trial-run.json`. The program refuses to overwrite an existing output. The reference Linux evidence is in [trials-linux.json](trials-linux.json). Cases are declared before execution in the trial script. A failure earns credit only if the predicted check and its owner both match, or if scope validation identifies the correct omitted consumer.

| Cases | Expected evidence |
|---|---|
| M01–M03 | Direct self-approval, visible requester action and an unauthorized role are caught by Payments, Web and Payments checks respectively. |
| M04–M07 | Missing event actor, doubled delivery, identical IDs accepted by the contract and successful replay all cause named check failures. |
| M08 | A missing registered consumer prevents confirmation. The diagnostic must name audit-events. |
| M09–M10 | An API commit after verification and a missing collector acknowledgment withhold readiness. Both score zero detections. |
| V01–V05 | Corrected four-repository work, two-repository work, a verify-only baseline, an advisory failure and reconfirmed work all reach ready. |
| X01 | A fifth unregistered consumer expects an older event shape. It is absent from declared evidence. The decision stays green. This scope blind spot is reported separately from the ten mismatches. |

## Recording and evaluating a real study

Work from copies of [pilot-template.csv](pilot-template.csv) and [study-template.json](study-template.json) outside the release tree. Give each case a unique caseId. Use short pseudonyms with letters, numbers, hyphens and underscores for team, reviewer, complexity and confounder. Use none when no confounder is known. Use baseline or pilot for phase. Enter repo and criterion counts as integers, active and prep minutes as numbers, and setup minutes once per new installation. Leave setup blank on repeated runs. Use yes or no for the remaining flags.

The missed flag means an independent adjudicator identified a missed issue. Mark unsafeReady for any known violated mandatory check or stale input that received credit. Report disclosure immediately, even if the row cannot yet be completed. Eligible means a subsequent voluntary opportunity existed. Mark voluntaryLeadReuse only when a lead chose Helmwing for such an opportunity. Record real agent involvement with agentAssisted. Do not enter credentials, prompt content, names, private paths or source.

In the study JSON, replace the owner code, record elapsed weeks and confirm only evidence-backed milestones. Use safetyIncident to halt enrollment immediately. Confirm the reviewer, platform, handoff and benefit fields only after inspecting the supporting worksheets. The scorer checks that team, scope size, criteria count and complexity strata match in both groups. Inspect case mix, raw times and confounders independently.

~~~sh
python -B tools/pilot.py ../cases.csv ../study.json ../trial-run.json
~~~

Exit 0 recommends advance for human review. Exit 1 means pause on a safety signal. Exit 2 covers incomplete data, a recommendation to revise or a stop-or-narrow outcome. Exit 3 indicates invalid data. Run separately with each platform's trial record and use the more conservative result. Keep the two native records and a signed-off review note with the decision owner, unresolved confounders and next action. A tool recommendation cannot approve the rollout.
