# Operator guide · 0.5.0-e

Use a disposable or trusted local workspace. The operator decides which commands can run and where a packet may be shared. Roots, actor labels, input arguments, free text and history can be sensitive. Store the coordination directory on a local filesystem with access limited to its owner.

For new workspaces, see [Increment E registration, rehearsal, installation and rollback](INCREMENT-E.md). The transfer example below remains an independent synthetic exercise.

## Build a review by hand

Build with the [README instructions](README.md) first. Use the project root as the current directory. These PowerShell commands create the failing synthetic workspace and inspect the first handoff. The path called lab must be unused.

~~~powershell
$hw = (Resolve-Path .\bin\windows-amd64\helmwing.exe).Path
py -3 -B fixture/setup.py lab
Set-Location lab/control
& $hw preflight HW-042 --json
& $hw plan HW-042
& $hw plan HW-042 --confirm
& $hw packet HW-042 --repo shared-contracts --format json --out ../contracts.json
Get-Content ../contracts.json
& $hw record HW-042 --repo shared-contracts --head HEAD --dry-run
& $hw record HW-042 --repo shared-contracts --head HEAD --contributor Contracts
& $hw plan HW-042
~~~

On Linux, use `python3 -B fixture/setup.py lab`, set `hw="$PWD/bin/linux-amd64/helmwing"`, enter `lab/control` and invoke `"$hw"` with the same arguments. If the extraction utility dropped executable permissions, run `chmod +x bin/linux-amd64/helmwing` first.

The first task supplies the contract. Once its return is current, the remaining three tasks are eligible in parallel. In the synthetic workspace their commits already exist. In real use, review the packet, have a contributor commit the work, inspect the diff and verify the intended clean checkout before attaching a candidate.

~~~powershell
foreach ($a in 'transfers-api','accounting-web','audit-events') {
    & $hw packet HW-042 --repo $a
    & $hw record HW-042 --repo $a --head HEAD --dry-run
    & $hw record HW-042 --repo $a --head HEAD --contributor "Fixture $a"
}
& $hw verify HW-042 --dry-run
~~~

Inspect each executable, argument, working directory, harness, environment and input revision. Checks run as the operator. Copy the displayed one-use digest only if the commands and checked-out code are trusted.

~~~powershell
& $hw verify HW-042 --trust "REVIEWED_DIGEST"
& $hw status HW-042 --repo transfers-api
& $hw report HW-042 --out ../before.html
& $hw report HW-042 --format json --out ../before.json
& $hw status HW-042 --against ../before.json --json
~~~

Replace the quoted digest placeholder before executing. The seeded failure gives exit 1. The optional UX observation is absent in this manual path. To fix the fixture, change only its synthetic API checkout.

~~~powershell
git -c core.autocrlf=false -C ../transfers-api checkout --detach fixed
& $hw status HW-042
& $hw packet HW-042 --repo transfers-api
& $hw record HW-042 --repo transfers-api --head HEAD --notes "Reviewed the separation rule."
& $hw verify HW-042 --retry --dry-run
& $hw verify HW-042 --retry --trust "NEW_REVIEWED_DIGEST"
& $hw report HW-042 --out ../after.html
& $hw report HW-042 --json --out ../after.json
& $hw status HW-042 --against ../after.json --json
~~~

`--retry` selects missing, stale and inconclusive automated checks. To rerun an unchanged failing assertion select `--check deny-self` or use a full run. Preview and run with the same selection. A dry run gives no credit. Report creation returns 0 for a successful export even when the document says blocked. Use status for a gate.

## Preflight and report checks

Run `preflight ID` from the coordination directory after editing bindings and before issuing work. Use `--workspace DIR` from another directory. All relative file arguments resolve there. The CLI validates the specification, plan, revisions, roots, Git bases and tools. When a ledger exists it reads the latest generation under a shared lock. It never recovers interrupted work, starts a configured check, issues a grant or changes a confirmation. Run `status` to record observed changes and handle interruptions.

| Exit | Preflight | Status with a full report |
|---|---|---|
| 0 | Setup checks passed. Inspect `confirmed` separately. | Report matches and the change is ready for review. |
| 1 | Unused | Report matches a blocked change. |
| 2 | Resolve each entry in `findings` and repeat. | Report matches a change with incomplete evidence. |
| 3 | Correct invalid configuration, revisions or missing inputs. | Plan required, invalid report or a mismatch. Check the diagnostic code. |
| 4 | Check the active writer, storage and history. | A runtime or storage operation failed. |

For `PRIVATE_TRACKED`, inspect the index and sharing history before continuing. Adding ignore rules does not untrack existing files. For `PRIVATE_IGNORE`, check that `/.local/` and `/exports/` are excluded. Outside Git, preflight recognizes the simple directory rules produced by init and flags negation rules for review. Within Git, it checks the index and effective directory ignores. Independently check access permissions and previously published history.

Use `status ID --against FILE --json` on a complete UTF-8 JSON report up to 1 MiB. The regular status refresh still runs. A match returns the current projection with a new generation time. `INVALID_EVIDENCE` means the file cannot be used. `EVIDENCE_MISMATCH` means the saved content differs. Run ordinary status, inspect differences and reverify affected checks before exporting again. HTML, repository filters and edited summaries cannot stand in for the full JSON file.

## Handoff rules

- `packet` issues a new ID each time. Save the first output if you need to reuse it. Reissuing supersedes the task's active packet and invalidates dependent handoffs. For several tasks in one repo use `--task T2`. Include `--packet ID` in direct mode to guard against accepting a different current packet.
- Use `record HW-042 --from FILE` to import a [return](samples/return.json). Copy the identity fields from the actual issued packet, including upstream order. Set a unique return ID, contributor, full current commit, notes, questions and UTC timestamp. The candidate must descend from or equal the issuance commit. A replacement following rewritten history requires a reviewed base and fresh handoff. Duplicate identical file submissions are idempotent while current. Conflicting IDs fail.
- Direct entry accepts `--question "Who owns retries?"`. Inspect questions and the receipt in private plan output. To clarify without changing policy, reissue and attach an answered return. Provide `--notes` with the answer and responsible owner. A change to intent requires editing the spec and rationale, increasing both revisions and updating plan.specRevision. Review and confirm, issue all packets again, collect new returns and reverify.
- `record HW-042 --observation FILE` accepts a [v2 human observation](examples/HW-042/observation-v2.json). First run `request HW-042 --check ux-review --json`. Use its response object and populate the four listed fields. A new request withdraws prior credit, including on the same commits. The sample ID is illustrative. Use the current workspace, plan revision, linked human check, UTC time ending in Z, actor, statement, outcome and exact clean base/candidate tuples for every declared input. Criteria come from the confirmed check link. Observations cannot be filed against an automated check. All labels are operator assertions. No identity provider verifies them.
- `--dry-run` on record validates and previews without attaching a return. It can still detect input drift. `--repo` on status or report limits evidence rows. The decision, blockers and revision set remain global. Use the full JSON export for archival review. Output files must be new. Discard any output from a command that failed.

## Personal workspace and recovery

Run `helmwing init` in a separate empty control directory. Use repo add and tool bind, then check add and doctor. Author the initial plan with change new. Supply the spec and plan using the [examples](examples/HW-042/HW-042.md) and [workspace guide](WORKSPACE-FORMAT.md). Repeat init to validate Git roots. List every participating repo, select change, verify-only or excluded, and assign an owner and reason. Excluded roots still need valid local bindings. Define real test adapters before consenting. Never reuse example commits, synthetic observations or demo tokens as evidence.

`status` and `verify` return 0 when ready for review, 1 for a mandatory failure, 2 for incomplete work and 3 for invalid or unconfirmed input. Operational failures return 4. Consult JSON stderr and recheck status. For a busy lock wait for the writer. An interrupted check is inconclusive. Inspect processes, clean inputs and explicitly retry. For corrupt state stop work, retain a private copy for diagnosis and restore a complete trusted backup or create a fresh control directory and reverify. Do not discard a failed attempt to recover a prior pass.

Never publish `.local`, plan output or trust previews. Reports suppress raw runner output and screen selected sensitive patterns. Manual inspection is still required. To remove a demo, close running checks and remove only its entire newly created fixture directory. Manual cleanup of unrelated checkouts is outside this workflow. Use the guarded cleanup procedure below before disposing of a pilot workspace.

## C automation and privacy

These examples assume the current directory is the control directory and the executable is on PATH. Use a local, hard-link-capable filesystem. On Windows restrict the control directory to the intended user with its ACL. Linux creates new private files with mode 0600 and directories with 0700. Review the permissions on existing directories yourself.

### Preview and authorize a single unattended run

~~~powershell
helmwing packet HW-042 --repo transfers-api --dry-run --json
helmwing report HW-042 --dry-run --format html
helmwing verify HW-042 --retry --dry-run --json
helmwing verify HW-042 --retry --authorize --trust "REVIEWED_DIGEST"
helmwing verify HW-042 --retry --non-interactive --json
helmwing history HW-042 --json
~~~

Replace the digest placeholder with the value from the reviewed verification preview. A packet preview has a placeholder ID and leaves the active handoff intact. A report preview prints the projection. To export it use a new --out destination without --dry-run. The snapshot ID stays the same while review contents are unchanged.

Authorization records permission without executing. Never pipe an unreviewed dry run into --authorize. The worker uses the same --check or --retry selection and capture mode, with no trust argument. Replaying a consumed grant, changing command arguments or enabling capture after consent fails. If no work needs retrying, the command simply returns the current decision. --non-interactive cannot confirm a plan, issue a grant or apply cleanup.

Use --json to read stdout and parse error JSON from stderr separately. An error includes version, exit, code, error, changeId, check, alias, criterion and nextAction. Unavailable identifiers are null or empty. For a recorded execution failure, exit 4 takes priority over other current failures. Review the decision and individual results in stdout. Use status again after recovery. In PowerShell inspect $LASTEXITCODE before another native command changes it.

### Diagnostics

Add --capture-logs to both the preview and authorized command to retain the first 65,536 bytes per stdout and stderr stream for checks whose streams close normally. A check killed before draining may have no log. Raw bytes can contain credentials. Never attach them to a review without inspection. Use --timings on plan, verify, status or report to record stage, elapsed milliseconds after initial refresh, counts and exit code. Early failures may have no timing row. Neither option enables telemetry. The scale test measures full process time separately.

### Recovery and removal

1. After interruption, inspect history and status. An orphaned attempt appears as RUN_INTERRUPTED. Wait for an existing writer to finish. Never delete writer.lock to bypass contention. If the latest generation is corrupt or missing, preserve the directory for diagnosis and restore a complete backup or reverify in a fresh workspace.
2. Inspect the current --retry selection. Repeat consent. Confirm that completed check sequence numbers remain unchanged. Use --check for an existing assertion failure.
3. Run the following sequence to inspect private diagnostics. It is safe to stop after preview.

~~~powershell
helmwing cleanup HW-042 --json
helmwing cleanup HW-042 --apply "REVIEWED_CONFIRMATION_TOKEN"
~~~

Replace the placeholder only after reading the paths, digests and byte totals. The default scope includes this change's reserved capture, timing, abandoned check-input and pending-write names. Never store personal files under those reserved names. --include-history also covers ledger generations and checkpoints. Supply it in both commands for a deliberate reset. Back up any needed private data before resetting. A history reset loses plan approval, receipts, grants and evidence. It requires fresh confirmation, handoffs and verification.

Cleanup is per change and resumable. A changed inventory needs a new preview. An interrupted history reset blocks normal use until the operator previews and finishes --include-history. The lock file, other changes, bindings, source, specs, plans, reports, external exports and unrelated files remain. To uninstall, stop all commands, remove the extracted distribution and any PATH entry you created. Preserve authored work and review exports according to the team's retention rules. Removing the executable does not remove coordination directories.
