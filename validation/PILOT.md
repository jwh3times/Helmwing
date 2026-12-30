# M0 pilot runbook

Before onboarding, identify two teams, three independent reviewers, a volunteer lead per team, a pilot owner and a stop authority. Agree on allowed repositories, retention, cleanup and permission to collect timing data. Keep identifiers pseudonymous. No code, prompts, credentials or private paths in the worksheet.

## Increment E safety pause

Use the [independent replay exercise](REPLAY.md) and its separate worksheet before scheduling the [dogfooding exercise](DOGFOOD.md). The shipping demo, automated replay tests and disposable instruction snapshots are engineering evidence only.

Review the [observation incident](../ADR/0015-Current-evidence.md) with the stop authority. Before enrolling participants, independently repeat the mandatory prompt-change and replay case on current builds. Keep the earlier decision file unchanged. A successful automated run grants no field clearance.

The deterministic qualification suite requires each predeclared outcome to match, including all valid controls. An unexpected control block fails engineering qualification before the study scorer runs. The original section 13 threshold remains at most one of five. Preserve the failed attempt and investigate rather than editing a bundle.

## Protocol

- Sample at least five baseline changes before onboarding. Match later trials on repository count, criteria count and complexity. Use active minutes from opening the change to correctly naming scope, blockers and next step. Pause for queues. Count plan preparation separately.
- Qualify AT01–AT08 on both platforms. Use ten seeded mismatches and five valid controls with expected outcomes written down before the trial. Include an omitted consumer and undeclared behavior that the test suite cannot see. Missing evidence is safe uncertainty, not a detected mismatch.
- Observe a new user installing on an already configured machine. Measure time to a first portable report. Ask a reviewer unfamiliar with the work to name the rule, owner and corrective action without coaching.
- During four weeks target ten real changes. Log eligibility and voluntary reuse separately from mandated runs. Extend recruitment if the sample is too small. Record any wrong ready result or accidental disclosure immediately and pause.
- Report baseline and pilot medians, sample counts, range and confounders. Improvement equals 1 minus pilot median divided by comparable baseline median. A zero baseline is unscorable. Repeat use requires a subsequent eligible change.

## Review meeting

Require zero unsafe ready results, at least eight detected and attributed mismatches, at most one false block on five valid cases, at least 25% less median active review time without more misses, median setup within 30 minutes and voluntary reuse by a lead at both teams. Record the evidence for each. Use PRD section 13 for advance, revise, pause or narrow decisions. Do not treat a small pilot as a population estimate.

## Current decision

**Pause rollout and hold M1.** The project owner is the initial product decision owner for E. The historical [D decision](decision.json) records an unassigned study, zero enrolled teams and no real observations. Designate a stop authority and independent reviewers, confirm local data handling and collect the baseline before training. Do not count a generated fixture, a self-test or a scripted handoff as a participant. [The independent exercise](HANDOFF.md) is for a receiving team.

## Predeclared automated controls

For a diagnostic run, exercise the controls on disposable checkouts with `python -B tools/trials.py ../trial-run.json`. The program refuses to overwrite an existing output. The D results are in [the Linux qualification directory](D-linux/trials.json). Standalone trials alone cannot satisfy qualification. Cases are declared before execution in the trial script. A failure earns credit only if the predicted check and its owner both match, or if scope validation identifies the correct omitted consumer.

| Cases | Expected evidence |
|---|---|
| M01–M03 | Direct self-approval, visible requester action and an unauthorized role are caught by Payments, Web and Payments checks respectively. |
| M04–M07 | Missing event actor, doubled delivery, identical IDs accepted by the contract and successful replay all cause named check failures. |
| M08 | A missing registered consumer prevents confirmation. The diagnostic must name audit-events. |
| M09–M10 | An API commit after verification and a missing collector acknowledgment withhold readiness. Both score zero detections. |
| V01–V05 | Corrected four-repository work, two-repository work, a verify-only baseline, an advisory failure and reconfirmed work all reach ready. |
| X01 | A fifth unregistered consumer expects an older event shape. It is absent from declared evidence. The decision stays green. This scope blind spot is reported separately from the ten mismatches. |

## Recording and evaluating a real study

Work from copies of [pilot-template.csv](pilot-template.csv) and [study-template.json](study-template.json) outside the release tree. Keep the exact template headers and use chronological order with all baseline rows first. Give each case a unique caseId. Use short pseudonyms with letters, numbers, hyphens and underscores for team, reviewer, complexity and confounder. Use none when no confounder is known. Use baseline or pilot for phase. Enter repo and criterion counts as integers, active and prep minutes as numbers, and setup minutes once per new installation. Leave setup blank on repeated runs. Use yes or no for the remaining flags.

The missed flag means an independent adjudicator identified a missed issue. Mark unsafeReady for any known violated mandatory check or stale input that received credit. Report disclosure immediately, even if the row cannot yet be completed. Eligible means a subsequent voluntary opportunity existed after that team used Helmwing in the pilot. Enter no for baselines and the first pilot row per team. Mark voluntaryLeadReuse only when a lead chose Helmwing for such an opportunity. Record real agent involvement with agentAssisted. Do not enter credentials, prompt content, names, private paths or source.

In the study JSON, replace the owner code, record elapsed weeks and confirm only evidence-backed milestones. Use safetyIncident to halt enrollment immediately. Confirm the reviewer, platform, handoff and benefit fields only after inspecting the supporting worksheets. The scorer checks that team, scope size, criteria count and complexity strata match in both groups. Inspect case mix, raw times and confounders independently.

## Qualifying a host

Use a clean checkout at the same revision on each native x64 host. Start from the release root, with the pinned build tools installed. Keep the output outside the checkout. On Windows substitute `py -3` for `python3` and use a distinct directory such as `../host-windows`.

~~~sh
python3 -B tools/build.py
python3 -B tools/qualify.py ../host-linux
~~~

Run the [unaided handoff](HANDOFF.md) separately. Retain its worksheets privately. Check host isolation, performance on representative hardware, keyboard and zoom behavior, permissions and removal. A successful automated run cannot set any manual study flag.

The harness writes three files. Copy the complete directory without rewriting line endings. Review all three before transferring them between authorized machines.

| File | Checks performed by the scorer |
|---|---|
| `qualification.json` | v1, current CLI version, distinct native executable digests, x64 host, matching source fingerprint, successful tests, demo, controls and scale runs |
| `trials.json` | Recorded digest, host, exact 16 predeclared cases, expected outcomes, match flags, check and owner attribution, gap reasons and recomputed totals |
| `timing.csv` | Recorded digest, exact columns, one first sample and 30 unique positive finite warm samples per operation, p95 at rank 29, agreement with recorded summaries and strict budgets of 3 s for status and 5 s for report |

Both native runs must complete the existing regression suite. The scorer uses the lower detection count and higher false-block count across accepted runs. A failed regression run cannot be used to qualify a host. The source fingerprint covers the Rust sources, dependency inventory, schemas, fixtures, examples, demo, tests and tooling. Use the same source checkout when scoring. Review the recorded binary digest against the executable on each host. Hashes can reveal accidental edits and mixed runs. They cannot establish operator identity, host authenticity or the truth of manually entered data.

## Making the decision

Run these from the project root. The first command shows missing study evidence. The D Linux bundle belongs to the earlier source revision and must be rejected by E. For an actual decision, supply both new host directories with the private study files.

~~~sh
python3 -B tools/pilot.py validation/pilot-template.csv validation/study-template.json
python3 -B tools/pilot.py ../cases.csv ../study.json ../host-linux ../host-windows
~~~

| Exit | Action |
|---|---|
| 0 | Review the advance recommendation with the decision owner. No rollout occurs automatically. |
| 1 | Pause immediately. A declared incident, a worksheet disclosure or a known unsafe ready result takes precedence over missing evidence from another host. |
| 2 | Inspect the missing or failed gates. Hold for absent evidence, revise when a threshold is missed, or stop or narrow under the reuse and repeat-study rules. |
| 3 | Correct invalid records. Replace partial or mixed qualification directories by rerunning the entire exercise in a fresh location. |

Supply zero or one directory to see remaining gaps. Two copies of one host cannot satisfy the pair. A legacy standalone trials file cannot qualify a platform. Preserve reviewed results with the decision owner, unresolved confounders and next action. Never place private worksheets, identities, check output or source material in a public commit.
