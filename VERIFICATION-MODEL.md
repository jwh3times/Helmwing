# Verification model | Decision contract v1

## E evidence adapters

An exit-only checker supplies 0 for pass or 1 for an assertion failure. An adapter with a result-v1: revision emits one UTF-8 [result object](schemas/result.schema.json) on stdout, at most 65,536 bytes. The check ID and status must agree with the invocation and exit 0, 1 or 75 respectively for passed, failed or inconclusive. Required public summary fields are limited to 512 characters and screened for sensitive patterns. Malformed output, contradictory identities, oversized messages and unexpected exits are inconclusive. The reason code for an operational inconclusive result is CHECK_INCONCLUSIVE. Report text comes from the screened summary. Review the adapter and inspect exports before sharing. The operator controls trust and the plan controls coverage.

The [human review request](ADR/0015-Current-evidence.md) is single-answer and context-bound. Reissuing advances the check epoch even with identical inputs. A superseded or pre-request observation earns no evidence credit.

A ready decision means the declared mandatory checks passed on the currently reviewed inputs. It says nothing about missing requirements, untested code, approval, merge or deployment. Use one evaluator for CLI, report and future hosted calls.

A dirty tree observed by status or verification advances the affected check epoch. An interrupted writer leaves Running in the private ledger and the next read presents it as inconclusive. Observations can update invalidation metadata on reads. B records human observations separately. Every change task needs a current question-free return. Reissuing a packet revokes its return and dependent handoffs. A check definition changing between human and automated, or changing its input aliases, requires reconfirmation.

## Comparing a saved report

D decodes a full v1 report with both the embedded schema and typed records. Duplicate fields, unknown versions and invalid UTC timestamps are rejected. Times more than five minutes ahead of the local clock are invalid. The evaluator refreshes the current inputs under the normal change lock. Every field except generation time must agree, including ordered result rows, blockers, candidates, output text and the snapshot identifier. Matching an incomplete or blocked report preserves that outcome. No saved file creates credit. The check does not authenticate the author or prove when the report was written.

## Input identity

Each check binds to workspace and change IDs, confirmed spec and plan revisions and content, decisions, check definition, harness revision, environment label and a sorted set of input tuples. Each tuple contains alias, private binding identity, base commit and candidate commit. Persist full identifiers and comparable fields. Do not use dates, branch names or human labels as a substitute. Private identities stay out of exported reports.

Work prerequisites order implementation. Verification relies on the explicit transitive inputs of each check. Declare upstream dependencies even if the check runs in a single working directory. An uncertain dependency requires invalidating all potentially affected results. Keep a generation counter per dependency so reverting to earlier content cannot silently revive old evidence.

| Mutation | Scope of invalidation |
|---|---|
| Spec, accepted decision, plan or scope changed | Supersede confirmation and packets. Invalidate all attempts. |
| Base or candidate changed | Invalidate all checks naming that alias and downstream checks whose effective inputs include it. Require refreshed return or explicit baseline acceptance. |
| Check command, harness or relevant environment changed | Revoke affected trust as applicable, invalidate the affected check and those consuming its output. |
| Check starts again | Write Running before launch. Remove prior credit immediately, including after restart. |
| Time passes without input change | No expiry by clock alone in M0. Historical reports always carry their snapshot timestamp. |

## Attempt interpretation

The approved runner contract uses exit 0 for an expected observation and 1 for an observed assertion failure. Unexpected exit values, crashes, invalid output, launch failure, cancellation and timeout are inconclusive. Wrap test tools with ambiguous exit conventions in a reviewed adapter. Withhold credit on incomplete output if a structured result was required. Never infer success from a matching text fragment.

Trusted automated results come from the runner. A manual check requires an explicit actor, UTC time, observation and current input set. Preserve the self-reported label. A manual observation cannot satisfy an automated requirement. Retain all attempts. Only the latest by sequence is considered. A transient environment failure after a prior failure is still visible in history.

~~~text
if invalid plan or confirmation no longer matches
    return Plan required
for each linked check in sorted ID order
    choose latest attempt for this change and check
    if absent, mark Missing
    else if current inputs unavailable or mismatched, mark Stale
    else use latest state, treating orphaned Running as Inconclusive
for each criterion
    collect all linked mandatory statuses
    include all current failures and gaps with owner and next action
    if any current failure, mark Blocked
    else if uncovered or any gap, mark Review required
    else mark Satisfied
if any blocked criterion, return Blocked
if any unsatisfied criterion, missing work return or open question
    return Review required
return Ready for review
~~~

A broken coverage graph is a plan validation error before aggregation. Advisory results never count toward coverage. An advisory failure remains prominent. An operational failure in this invocation takes exit-code precedence even if the existing report also shows a current failure. A read or parse failure must never yield a stale green result.

## Decision vectors for HW-042

| Test | Current condition | Overall status | Status exit |
|---|---|---|---|
| V01 | Required integration link removed | Plan required | 3 |
| V02 | Plan confirmed, no results | Review required | 2 |
| V03 | Local checks pass, deny-self fails, positive control passes | Blocked | 1 |
| V04 | Change only the API candidate after V03 | Review required | 2 |
| V05 | Retry in progress while a different mandatory check fails | Blocked | 1 |
| V06 | Latest required run timed out, no other failure | Review required | 2 |
| V07 | All current required evidence passes, advisory fails | Ready for review | 0 |
| V08 | All pass, unresolved implementation question | Review required | 2 |
| V09 | All current mandatory checks pass, no gaps | Ready for review | 0 |
| V10 | V09 followed by a spec correction | Plan required | 3 |

The example report is a sanitized projection of V03. Preserve the raw attempt sequence locally, show any observed discrepancy and include a reproduction hint. Rerun the single failing assertion for diagnosis, then refresh every stale result for the actual decision. If an already published report is opened later, its recorded decision remains an explicitly dated statement about that snapshot.
