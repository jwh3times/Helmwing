# Architecture | Local first, shared decisions

## Increment E implementation

[ADR 0016](ADR/0016-Local-adoption.md) describes the workspace lease and adoption boundary. The Rust library in src/lib.rs folds typed required evidence into criterion and change decisions, with explicit precedence and conservative unknown states. src/decision.rs establishes current inputs from the local ledger and generates the v1 report projection. The CLI, report and comparison paths share this evaluation. Keep provider authority outside this library. Transfer-specific observation descriptions now live in the fixture.

Rust is the implementation for the CLI, evaluator and handoff lifecycle. [ADR 0013](ADR/0013-Rust.md) records that decision. The sections below include later M0 and hosted design targets.

Proposed for M0–M5. The CLI is a modular application with a deterministic center. Deploy one process in M0. Use the same planner and evaluator in future service, CI and local deployments.

Increment D uses one Rust binary with modules for contracts, Git inspection, state, handoffs, execution, decisions and reporting. The decision function accepts a snapshot, ledger and timestamp. [Implementation notes](INCREMENT-B.md) describe the actual boundaries. The diagram includes current packet and future service components.

## Local pilot checks

`preflight` enters before the write path. It validates any existing private directories, holds a shared lock on existing state and reuses the project loader, revision checks and Git snapshot builder. It returns setup findings only. `status --against` uses the ordinary locked refresh and compares the saved JSON with the output of the same evaluator used by reports. The review decision remains in Rust.

The Python qualification harness runs the staged binary against disposable checkouts. The [pilot scorer](tools/pilot.py) validates the resulting platform directories with [evidence.py](tools/evidence.py) and combines measurements with operator attestations. It has no path for importing a positive result into the workspace ledger.

## Runtime view

~~~mermaid
flowchart TD
  CLI["CLI"] --> UC["Application workflows"]
  UC --> Plan["Plan validation"]
  UC --> Eval["Evidence evaluation"]
  UC --> Git["Git snapshot adapter"]
  UC --> Store["Private state store"]
  UC --> Run["Trusted check runner"]
  UC --> Output["Packet and report renderers"]
  Run --> Harness["Project test harness"]
  Git --> Roots["Local checkouts"]
  Harness --> Roots
  Output --> Report["Portable review artifacts"]
~~~

| Rust module | Responsibility |
|---|---|
| contract | Typed inputs, schema validation, scope, task graph and coverage |
| handoff | Current task status, issued packets, work returns and self-reports |
| inspect, state, runner | Git inputs, private history, locking and approved checks |
| decision | Readiness, freshness and criterion rollup |
| maintenance, windows_job | Private history projection, cleanup inventory, diagnostics and Windows job supervision |
| main, report | CLI, structured errors, JSON and static HTML |

The local modules share a single crate. The following ports and future service boundaries are design targets. C uses one exclusive per-change lock even during status so it can record observed input changes.

## Use cases and ports

- PlanChange reads SpecRevision, Workspace and PlanDraft. It returns structured issues, stable task layers, a proposed revision and a semantic diff. Confirmation is a separate write.
- RecordReturn checks packet identity and resolves the candidate through IRepositoryReader. It never imports an agent's assertion as a passing result.
- VerifyChange takes an immutable plan, local trust decisions and an optional selection. ICheckRunner returns a typed observation with a reason and bounded diagnostics. IEvidenceStore appends attempts.
- ReadStatus takes live repository snapshots, the confirmed plan and history. A pure evaluator returns the same decision and ordered reasons to every caller.
- ExportReport creates an allowlisted projection through IReportWriter. Include snapshot time and identifiers. Do not call Git or run tests inside a template.

Inject time, ID generation, filesystem failure points and process supervision. This allows deterministic replay and crash testing. All mutating calls require the workspace ID, change ID and expected generation.

## Verify sequence

1. Resolve the coordination root and acquire a per-change OS lock. Check the generation and schema. A stale caller must reload.
2. Validate the spec and plan against the current workspace. Resolve candidate heads and trusted harness bindings. Produce a dry-run preview before any command.
3. Acquire exclusive run locks for shared checkouts in canonical path order. Fail fast on contention. Re-read input revisions and validate cleanliness after acquiring locks. Record a durable Running attempt before process launch.
4. Execute one approved command at a time. Drain output concurrently under a bounded capture budget. Wait for the supervised process group. On cancellation release resources only after teardown or a recorded teardown failure.
5. Re-read inputs. Commit the outcome with the expected generation. A change during execution prevents credit. If the command never completes, the next lock holder records an interrupted attempt.
6. Recompute status across the whole change and export only on request. Release locks in reverse order. A partial selection cannot mask other missing evidence.

## Persistence and recovery

Use a dedicated coordination directory outside participating checkouts. Version shareable inputs in its own Git project if desired. Ignore .local/ and exports/. For each change keep numbered immutable JSON generations in .local/changes/ID/. Each generation contains the current private state and references to immutable attempt artifacts. Never include raw logs by default.

Write child artifacts first, then a generation in a same-directory temporary file. Flush and publish with a no-overwrite rename on supported local filesystems. Synchronize directory metadata where available. The highest valid published generation is authoritative. Ignore temporary files. A corrupt published head blocks readiness until explicit recovery, even if a prior generation was green. Preserve the damaged generation for diagnosis. Validate crash behavior on both targets. No shared drive support.

Use an OS-held lock, not the presence of a file alone. A dead owner releases the lock. On restart, mark any orphaned Running result inconclusive and require a retry. Never delete another user's lock to make progress. Status takes the same exclusive lease and can persist observed invalidations or an orphaned attempt. [ADR 0014](ADR/0014-Recovery-and-consent.md) defines the recovery and cleanup protocol. Back up before migrations. Unknown major schema versions are read-blocking.

## Trust and data flow

The trust boundary surrounds the developer's local profile. Shareable manifests can propose checks. Only a private approval binds a specific invocation. Child code runs with user permissions. Neither the CLI nor a Git worktree is an isolation mechanism. Never execute a check just by opening a repository or report. Keep trust and results separate. Plan confirmation does not grant execution rights.

Report only IDs, normalized summaries and safe check observations. No raw file paths, unrestricted diffs, environment values, hidden instructions or embedded scripts. Treat external strings as plain text. Stage an export, preview it locally, and let the operator decide what may leave the machine. Default logs contain stage, duration, counts and reason codes. No network telemetry.

## Evolution and failure boundaries

| Milestone | Added boundary | Failure and fallback |
|---|---|---|
| M1 | CI jobs read pinned commits and publish a snapshot via one host adapter. Idempotency key includes project, change, plan, revision set and check. | Re-read current host heads before posting. Missing access or host outage suppresses positive status. Keep the local report. |
| M2 | Read-only catalog records an edge, authorized origin, revision and confidence. Suggestions enter a draft. | Stale or incomplete discovery is labeled. Keep manual planning available. |
| M3 | An isolated job consumes a bounded packet. Broker controls credentials, network and publication. | Reject jobs without required containment. Cancel, preserve output and return to manual handoff. |
| M4 | A modular service stores tenant-scoped metadata, private artifacts and audit events. | Check authorization at read and export. Revoke credentials, test restore and prevent shared-cache leakage. |
| M5 | Reconcile overlapping change graphs and compatibility windows using versioned events. | Deduplicate by event and generation. Reconcile missed notifications before claiming readiness. |

A hosted service does not import workstation trust. Revalidate evidence at the receiving boundary. Never grant cross-repository access by association. Durable queues and independently scaled services need measured operational reasons.
