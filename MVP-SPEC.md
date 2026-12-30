# M0 implementation specification

Rust is selected under [ADR 0013](ADR/0013-Rust.md). See [Increment E](INCREMENT-E.md) for delivered behavior and open validation gates.

The release serves one local operator coordinating 2–8 Git repositories. Support Windows x64 and Linux x64. No hosted identity, model call, automatic repository discovery, background daemon or implicit publication. The tables describe the complete M0 target. The current Rust CLI implements init, setup, repo, tool, check, doctor, change, request, preflight, plan, packet, record, verify, status, report, history and cleanup. See [operator commands](OPERATIONS.md) for one-run consent and the executable fixture. Current qualification results and open gates are in [validation](validation/RESULTS.md).

## Implement in dependency order

| Slice | Backlog | Working result | Exit |
|---|---|---|---|
| A | A01–A06 | CLI demonstrates a contradiction despite passing local checks, then shows the correction. | Independent reviewer identifies the failing rule and owner in two minutes. |
| B | B01–B06 | Four repositories, handoffs, changed intent and evidence across tools. | Two contributors complete HW-042. A superseded return is rejected. |
| C | C01–C05 | Recovery, noninteractive operation, OS qualification and a real pilot. | Acceptance suite passes and section 13 of the PRD governs further work. |
| D | D01–D03 | Local setup inspection, evidence comparison and two-platform pilot validation. | Rehearse the full [D walkthrough](INCREMENT-D.md) and show that missing field or platform evidence prevents expansion. |
| E | E01–E07 | Register existing checkouts, draft a change, request current observations and run generic checks. | Rehearse a different domain and independently verify safety before the original pilot. |

D supplies tooling for C04 and C05. Independent acceptance is still required.

## Operator journey

From a separate coordination root, initialize and edit workspace.json, local bindings, HW-042.md and plans/HW-042.json. Plan validates authored work. M0 can scaffold missing entries but cannot invent criteria or infer the affected systems. Resolve draft errors before confirmation.

~~~sh
helmwing init
helmwing preflight HW-042 --json
helmwing plan HW-042.md
helmwing plan HW-042 --confirm
helmwing packet HW-042 --repo shared-contracts
helmwing record HW-042 --repo shared-contracts --head HEAD --dry-run
helmwing record HW-042 --repo shared-contracts --head HEAD
helmwing packet HW-042 --repo transfers-api
helmwing record HW-042 --repo transfers-api --head HEAD
# Repeat packet and record for accounting-web and audit-events.
helmwing verify HW-042 --dry-run
helmwing verify HW-042 --trust "$REVIEWED_TOKEN"
helmwing status HW-042 --json
helmwing report HW-042 --format html
~~~

Repeat handoff and record for all change tasks in prerequisite order. If a repository has multiple tasks require --task. If several packets match require --packet. Resolve HEAD inside the target, show the full commit before saving, and permit a committed human return without an agent. Verify-only repositories take their clean reviewed baseline as candidate. A direct return file uses record ID --from FILE where ID is the change. Validate every field before writing.

## Command contract

| Command | Must do | Never do |
|---|---|---|
| init | Create missing scaffolding and ignored private directories, show existing work, validate aliases on repeat. | Replace authored files, initialize participating Git roots or modify global settings. |
| preflight | Inspect configuration, private state, local tools and Git inputs. Show actionable findings. | Run configured commands, confirm work or award readiness. |
| plan | Present scope, task layers, evidence gaps, decisions and a diff against last confirmation. With --confirm validate and persist actor, revision and input fingerprints. | Execute checks, auto-accept suggestions or trust commands. |
| packet | Emit the active task as JSON or Markdown. Default Markdown. Require current prerequisites. | Read arbitrary agent memory or transmit the packet. |
| request | Issue a v2 human review on clean, confirmed inputs. A new issue retires credit. | Grant credit from preview or a superseded answer. |
| record | Attach a return or --observation FILE to the current plan. Reject dirty, missing, contradictory or stale identities. | Treat completion prose as a test result. |
| verify | Default to all automated checks. --check selects one. --retry selects missing, stale and inconclusive checks. --dry-run lists inputs and trust gaps without starting attempts. | Give a subset a separate overall pass. A known failure requires an explicit rerun. |
| status | Recalculate against current heads without rewriting prior records. Persist detected invalidation and interruption events. Include unresolved scope and questions. With --against compare the complete export with the current projection. | Reuse a cached positive decision blindly. |
| report | Preview a safe projection and export HTML or JSON on request, including blocked reports. | Publish to a service, run checks or overwrite an existing export without consent. |
| history | Present check sequence and outcomes including retries. | Award readiness from historical success. |
| cleanup | List removable private outputs with size and location. Require confirmation and lock. | Delete source, specs, bindings or unrelated files. |

### Global behavior

--workspace selects a coordination root. --json writes one UTF-8 JSON value to stdout, disables formatted progress and places diagnostics on stderr. --non-interactive forbids prompts. Missing consent fails closed. For verification an operator can authorize one exact future selection with --authorize and a reviewed --trust token. The unattended invocation supplies --non-interactive alone alongside the matching selection. --help and --version never read workspace content. Paths with spaces and Unicode must round-trip. Do not color output when redirected. Help must distinguish verification from approval.

| Exit | Meaning and example |
|---|---|
| 0 | Successful operation. For status or verify only, ready for review. A successful preview may return zero even when its displayed decision is blocked. |
| 1 | A current mandatory check failed. |
| 2 | Preflight findings or missing, stale or inconclusive evidence, open question or current running attempt. |
| 3 | Invalid input, missing trust, unconfirmed plan, unsupported format or stale return. |
| 4 | Runtime, lock, launch, cancellation, timeout or storage error in this invocation. |

Errors include code, message, changeId if known, affected alias or criterion and a safe next action. Examples include PLAN_CYCLE, TRUST_REQUIRED, OBSOLETE_PACKET, DIRTY_INPUT, RUN_INTERRUPTED and LOCK_BUSY. For a valid plan an uncommitted candidate is unavailable for credit. Status reports review required unless another current failure blocks. Verify preflight declines the dirty input with exit 3. Exit 4 on a launch failure does not erase individual check failures. A later status uses recorded evidence.

## Acceptance and test ownership

| Scenario | Test strategy | Required assertion |
|---|---|---|
| AT01 and AT02 | Synthetic T1 and T2, separate Git checkouts, both candidate revisions | Role-only API allows T1 and triggers AC-01 failure despite green local tests. Fix returns 403 without a success event. T2 emits exactly one success on repeat. |
| AT03 | Invalid plans and three-node cycles | No confirmation. Show uncovered IDs and cycle path. |
| AT04 | Change one candidate, then change intent | Invalidate only dependent tests first, then all results. Dirty, reverted and missing candidates cannot silently inherit credit. |
| AT05 | Two tools, human fallback and a correction | Handoffs include the corrected criterion. Old plan returns leave current state untouched. |
| AT06 | Kill writer between start and completion, cancel subprocess tree, retry | No lost accepted results or leftover credited Running attempts. |
| AT07 | Dummy secrets, path leaks, untrusted definitions, markup and prompt-like notes | No executable report content, implicit commands or sensitive default export. |
| AT08 | Clean installs on both targets | Meet timing, offline, lock, keyboard, zoom, diagnostic and removal gates. |

## Definition of release

Run all scenarios in CI and preserve sanitized results for both platforms. One new team must be able to install, complete a four-repository review and remove the CLI with the runbook alone. Pilot approval is separate from shipping the local build. See validation/PILOT.md and the original backlog. The included example check is a demonstration of business behavior, not a completed M0 release.
