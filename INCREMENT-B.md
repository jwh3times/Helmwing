# Increment B · Implementation and acceptance

Historical record. [Increment C](INCREMENT-C.md) describes the current release.

**0.2.0-b | Rust | 29 December 2026**

A lead can coordinate one change across four independent checkouts, hand off current work, combine evidence, correct the spec and verify again. This build targets the B01–B06 functional scope. It leaves human acceptance and native platform qualification open.

| Backlog | Implemented behavior | Evidence |
|---|---|---|
| B01 · R03, R11 | Contracts validate distinct actors. A WSGI API mutates transfer state, a web renderer controls the action and a bounded event collector requires a batch acknowledgement. Two checks read all four revisions. | [Blocked](samples/blocked.html), [fixed](samples/ready.html), collector timeout test |
| B02 · R03, R05, R06 | Scope and owner validation, verify-only baseline, exclusions, cycles, blocking issues, ordered layers, per-task state, previous confirmation and current text. | Graph, scope, revision and prerequisite tests |
| B03 · R07 | Single-target JSON and Markdown packets with shared intent, task criteria, decisions, contract names, explicit exclusions, upstream commits, escalation and linked checks. | [API](samples/packet-transfers-api.json) and [web](samples/packet-accounting-web.json) |
| B04 · R08, R14 | Strict file import or local HEAD capture, immutable receipts, candidate ancestry, idempotent replay, replacement rules and outstanding questions. Plan edits revoke prior authority. | [Revision 2 packet](samples/packet-v2-transfers-api.json) and [expired credit](samples/revised.html) |
| B05 · R12, R13 | Self-reports include actor, UTC time, outcome and exact inputs. Their criterion links come from the plan. Questions withhold readiness. A manual entry cannot fill a runner slot. | Observation, spoofing, authority change and stale-input tests |
| B06 · R13, R15, R18 | Shared decision, blocked criterion mapping, expected and observed behavior, owners, next actions, revision links, filtered projections, JSON errors and fresh-file export. | [Full snapshot](samples/blocked.json), v1 schema checks and hidden-row test |

## How the implementation fits together

`contract.rs` validates the shared schemas and builds the prerequisite graph. `inspect.rs` resolves roots and fingerprints check inputs. `state.rs` records serialized generations under an OS lock. `handoff.rs` evaluates active packets, validates receipts and keeps human evidence separate. `runner.rs` previews and executes trusted commands. `decision.rs` computes readiness. `report.rs` projects that decision. `main.rs` parses options and composes the workflow.

| Change | Handoff credit | Verification credit |
|---|---|---|
| API candidate changes | Replace the API return. T3 and T4 depend only on T1 and remain current. | API, deny-self and allow-other go stale. |
| Reissue T1 at identical commits | T1 and each downstream return need fresh packets and receipts. | Identical evidence stays current. Missing returns still prevent readiness. |
| Correct a rule, change scope or change a check's authority | Confirm again and replace all prior packets. | All prior results lose credit. |
| Change only the executable or harness revision | Existing returns remain attached. | Affected checks require renewed review and execution. |
| Revisit an observed older candidate | The observed repository epoch prevents silent return revival. | Check epochs prevent an earlier result from silently passing again. |

A check can run before handoffs finish for diagnostic purposes. An incomplete task, unresolved question or changed verify-only candidate prevents a ready decision even if all checks pass. A current mandatory failure takes priority over these gaps. Plan confirmation takes priority over all evidence. Filters apply after that computation. The snapshot ID binds the complete review projection before filtering. Separate JSON and HTML exports of unchanged content share the same ID and retain their individual UTC export times.

## Acceptance still to collect

- **A06 and AT05.** Give the blocked report to an unfamiliar reviewer. Record the time to identify AC-01, the API, Payments, the local coverage gap and the next action in [the worksheet](validation/reviewer.csv). Separately give v1 and v2 packets to two independent contributors using different tools or one tool and one human. Check whether both describe the changed rule without private chat history. Synthetic labels exercise the protocol only.
- **AT08 and C.** Qualify real Windows x64 process cleanup, forced termination, file locking, paths, offline use and accessibility. Run representative scale tests against B. Add guarded cleanup, recovery hardening and the remaining noninteractive automation. Run the [pilot](validation/PILOT.md) before claiming enterprise readiness.

Private generations use a B-specific layout. No migration of existing A history is provided. Keep old evidence read-only, copy authored inputs into a separate coordination directory, review local bindings and reverify. Use a trusted local filesystem. The fixture models in-process requests and queued batches. It cannot establish production transport, database or broker behavior.
