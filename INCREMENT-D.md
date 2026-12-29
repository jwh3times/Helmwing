# Increment D · Local pilot readiness

**0.4.0-d · December 29, 2026 · M0**

A lead can check the coordination directory before issuing packets. A reviewer with access to that directory can compare an exported JSON report with live evidence. The pilot owner can then evaluate two native qualification runs alongside the field study.

**M1 remains on hold.** The pilot still needs independent participants, native operator qualification and field measurements. [Current decision](validation/decision.json) · [Validation results](validation/RESULTS.md) · [Pilot runbook](validation/PILOT.md)

## Rehearse with disposable repositories

From the root of a fresh clone on Linux x64, use a new destination outside the checkout. See the [operator guide](OPERATIONS.md) for PowerShell.

~~~sh
python3 -B tools/build.py
python3 -B demo.py ../pilot-rehearsal
hw="$PWD/bin/linux-amd64/helmwing"
cd ../pilot-rehearsal/control
"$hw" preflight HW-042 --json
"$hw" status HW-042 --against ../resumed.json --json
"$hw" status HW-042 --against ../blocked.json --json
~~~

The last command deliberately exits 3. The demo changed the API and revised the plan after generating the first report. The resumed report matches the final state. The [draft sample](samples/preflight.json) shows what the operator saw before confirming the first plan. The demo uses synthetic inputs and simulated contributors throughout.

## What each check establishes

| Backlog | Requirements and scenarios | Evidence and limits |
|---|---|---|
| D01 · Workspace preflight | R01, R06, R10, R16–R18 · AT03, AT06–AT08 | [CLI tests](tests/test_increment_d.py) and [lock test](tests/test_cli.py) exercise clean drafts, stale revisions, missing tools, exposed files, corrupt history and competing writers. Setup can pass before confirmation. |
| D02 · Saved report comparison | R09, R13–R15, R18 · AT01, AT02, AT04, AT07 | The live evaluator supplies the decision. [CLI tests](tests/test_increment_d.py) cover blocked and ready matches, drift, edits with an unchanged snapshot ID, duplicate fields and filtered evidence. |
| D03 · Pilot evidence | R15, R17–R18 · AT01–AT08 and PRD §13 | [Bundle tests](tests/test_evidence.py) exercise incomplete runs, duplicate platforms, altered timings, wrong owners and incident precedence. [Decision tests](tests/test_pilot.py) exercise outcome thresholds. Mocked records stay inside the tests. |

D supports the unfinished C04 and C05 exercises. A clean check of a synthetic workspace, a matched report or a successful automated qualification cannot substitute for an unaided review, a team pilot or a release decision.

## Compatibility and limits

- Build from source. Version 0.4.0-d retains the v1 workspace, packet and report formats and the C ledger layout. Back up private state before upgrading. Preview commands again and replace any outstanding C execution grants. Their trust tokens include the CLI version.
- Preflight inspects the declared checkout set and ordinary Git privacy rules. It cannot discover undeclared consumers, guarantee a command will launch, establish host isolation or assess the quality of a business check. Keep the coordination directory owner-controlled.
- Report comparison requires a full JSON export and the original local workspace. An exact match is a point-in-time comparison. Someone who controls the ledger and exports also controls their contents.
- D qualification directories include source and payload digests. A standalone C trial file lacks the native run evidence. Rebuild and run qualification on each host from the same checkout revision. Preserve the complete directories privately. Inspect the build source and binary digests independently.
- No new external crate, background process, network requirement or hosted service was added. See the [dependency record](DEPENDENCIES.md).
