# Product requirements

**Many paths. One outcome.**

Version 0.2 · Local pilot addendum · December 29, 2026

[The original PDF](Helmwing-PRD.pdf) preserves the 0.1 proposal. This revision adds [Increment D](INCREMENT-D.md) within M0. The pilot thresholds and M1 entry criteria are unchanged.

Product owner for review — Jerry Holland  
Audience — Engineering, product, design and platform leads

Helmwing coordinates AI-assisted changes across independent Git repositories. A team defines the behavior once, gives each contributor the relevant part of the plan, then reviews the combined result against the same acceptance criteria.

> **First decision** — Fund a local pilot that can expose a real disagreement between repositories, explain its impact and verify the correction. Expand only if teams use the result to make better review decisions.

## 01. Product decision

A requester must never approve their own transfer. A web agent hides the button. An API agent accepts the request anyway. Both pull requests pass their existing checks. The reviewer needs to know which rule is broken, who owns the fix and what evidence would justify proceeding.

Helmwing makes the **cross-repository change** the unit of planning and review. The specification describes the intent. Each repository keeps its code, ownership, tools and review process. A single report connects the requirement to the work and its evidence.

### Proposed delivery sequence

| Release | Usable outcome | Dependency |
|---|---|---|
| M0 · Local MVP | Plan one change, hand work to existing agents and review evidence locally. | Two local Git checkouts and a trusted test command |
| M1 · Team review | Link pull requests and publish current evidence for a shared decision. | Successful local pilot |
| M2 · Assisted planning | Suggest affected repositories and replan when intent changes. | Reviewed plans and missed-scope data |
| M3 · Managed agents | Delegate bounded work in isolation and inspect the resulting diffs. | Stable review model and safe execution boundary |
| M4 · Enterprise rollout | Apply organizational policy, identity, access and audit controls. | Proven team adoption and deployment demand |
| M5 · Portfolio coordination | Identify collisions and coordinate dependent changes across teams. | Reliable ownership and dependency data |

### What the team would approve now

Approve M0 discovery and implementation in four increments. The later releases establish direction and dependency order. They carry no delivery dates or staffing commitments. The brand is settled. The interface, scope, thresholds and integration sequence in this document are proposed product choices.

**Reading guide** — Sections 02–04 cover customers and scope. Sections 05–11 define the working product. Sections 12–13 specify the build and pilot. Sections 14–18 define later releases. Section 19 records risks and decisions.

## 02. Customers and the problem

### Initial customer

A product team owns a feature distributed across independent repositories, already uses coding agents, can run repeatable checks locally and has a lead responsible for the integrated result. Start where one person can access the necessary code. Expand to teams with split permissions after the shared review model is proven.

| Person | Decision they need to make | Evidence Helmwing must supply |
|---|---|---|
| Technical lead · primary | Which repositories need work, and what must happen first? | Reviewed scope, owners, dependencies and uncovered requirements |
| Implementing engineer | What can I change, what must stay compatible and how do I know I am done? | Focused instructions, shared contracts and test expectations |
| Reviewer or QA engineer | Do these changes agree with one another? | Criterion-level results tied to the exact revisions, with failures and gaps |
| Platform engineer | Can teams repeat the process and preserve their standards? | Reusable check definitions, explicit exceptions and later policy controls |
| Engineering manager · buyer | Is coordination improving without creating a new bottleneck? | Review effort, repeat usage, missed dependencies and incident evidence |

### Current workflow to investigate

A lead copies requirements into tickets and prompts. Each agent interprets the requirement in its own context. Teams discuss sequencing in chat, validate locally and link pull requests by hand. A correction in one thread may never reach another. The final reviewer reconstructs what changed and which tests still apply.

### Discovery before committing to breadth

Observe at least five recent cross-repository changes across two teams. Ask the lead to replay one late correction. Find where the decision was recorded, who missed it, which check could have exposed the mismatch and how long the reviewer spent reconstructing the change. Capture an example where existing tools worked well.

> **Disconfirming evidence** — If most delays are approval queues or deployment access and reviewers can already answer the cross-repository questions quickly, narrow the target segment before building a broader platform.

## 03. Long-term vision and boundaries

### The experience to build toward

An engineer references a specification and asks which services, consumers, tests and teams are affected. Helmwing proposes a dependency-aware plan and explains each suggestion. Owners correct scope, approve the shared rules and choose people or agents to do the work. Each contributor gets the minimum relevant context.

As work proceeds, Helmwing detects changes to contracts, revisions and decisions. Reviewers see which results still apply and what must run again. The organization can reconstruct which requirement led to each change, who approved exceptions and which behavior was verified before release.

### Product principles

1. **Preserve intent.** One versioned requirement can apply to multiple independent implementations. A correction must be visible to all affected contributors.
2. **Make claims inspectable.** Distinguish a proposal, a human assertion, a test observation and an approval. Every result needs a source.
3. **Keep repository ownership intact.** Each team retains its review, release and rollback authority. Helmwing records dependencies and unresolved conflicts.
4. **Allow mixed execution.** Human contributors and different agents can complete the same work format. Planning and verification must survive a provider change.
5. **Expose uncertainty.** Missing scope, unavailable tests and stale evidence remain visible. Passing checks support a bounded claim about what ran.
6. **Earn autonomy.** A team can use a read-only planning or review workflow indefinitely. Each automated action needs a defined permission boundary.

### Product boundaries

Git hosts remain authoritative for code and merges. Issue trackers retain backlog ownership. CI systems run their existing pipelines. Helmwing owns the relationship between a change, its requirements, participating repositories and evidence.

Native coding tools or sepiAI can consume work packets. A future adapter may route through sepiAI. Provider memory, subscriptions and conversational continuity remain separate concerns. Helmwing must work without sepiAI and must never depend on a proprietary agent transcript.

**Explicit exclusions** — Kubernetes chart management, a replacement source control system, general-purpose project management and atomic multi-repository merges.

## 04. M0 · Minimum viable product

### Promise to a pilot team

From one Markdown specification and two to eight local repositories, a lead can create a reviewed plan, hand repository-specific work to contributors, run approved checks on a recorded set of revisions and give a reviewer a portable report. The process can resume after a terminal restart.

| Included in M0 | Deferred deliberately |
|---|---|
| Local CLI, configuration files, offline HTML and JSON reports | Accounts, hosted workspaces and live dashboards |
| Explicit repository map and user-confirmed dependencies | Automatic impact discovery and code indexing |
| Markdown with structured criteria and a validated plan | Model-generated specs, automatic decomposition and ticket ingestion |
| Portable work packets for existing agents or humans | Launching agents, passing credentials and autonomous writes |
| Local test commands and recorded human observations | Hosted runners, pull request checks and mandatory merge enforcement |
| Current, failed, missing and stale evidence | Organizational policy, attestations and cross-team approvals |
| Windows and Linux pilot paths | Remote execution and managed services |

### Minimum demonstration

A developer starts with an API and web checkout. Existing tests pass. A tester provides a cross-repository check for the shared rule. The first review identifies the API mismatch. After a fix, old evidence becomes stale. The rerun produces a report that a second person can interpret without the author or a chat transcript.

### Operational limits

One active plan writer per change, one local user trust boundary and one coordinated revision set per run. Repositories may use different languages and branch names. No hosting-provider account or model key is required. The demonstration can run without agents. The pilot must include real agent-assisted work.

> **Critical dependency** — A human supplies or approves the check that exercises the requirement. Helmwing can identify missing evidence and organize test failures. It cannot infer an untested business rule from arbitrary code or turn generic green builds into proof.

## 05. Reference change · HW-042

**Requirement AC-01** — A transfer requester cannot approve that transfer, even when the requester otherwise has approval permission.

**Positive control AC-02** — A different authorized approver can approve a pending transfer exactly once. Use isolated, synthetic transactions for all checks.

| Repository | Work and owner role | Required observation |
|---|---|---|
| shared-contracts | Contract owner defines requester and approver identities. | Missing identities fail schema validation. |
| transfers-api | Service owner enforces the rule against the authenticated actor. | A direct self-approval is rejected and state stays pending. |
| accounting-web | UI owner hides the action for the requester. | Requester sees no action. Another authorized user can submit. |
| audit-events | Event owner validates the success event. | No success event on rejection. One success event on valid approval. |

### Sequence and integration proof

The contract is reviewed first. API, UI and audit work may proceed in parallel against that agreed version. The integration check waits for all four candidate revisions. Test the two-repository subset first, then expand to the event and schema checks.

1. Seed transfer T1 for requester 17. Give 17 the general approval permission. Confirm the UI hides the action. Call the API directly as 17. Expect HTTP 403, unchanged state and no approval event.
2. Seed T2 and submit as authorized actor 42. Expect approval with both identities recorded. Repeat the request and verify only one success event exists. Use a bounded event collection window defined by the fixture.
3. Introduce a version that checks role only. The API returns success for T1. Local UI and schema checks can remain green. The integration check reports the actual response and AC-01 fails.
4. Commit the fix and rerun affected checks. If the event collector times out, the event check remains inconclusive. The reviewer sees the distinction between a failure and a missing observation.

**Expected report** — The earlier brand mockup’s “3 passed, 1 review” summarizes repository rows. The combined decision also depends on integration evidence. A failing cross-repository check blocks readiness even if all four rows pass.

## 06. M0 requirements · Scope and plan

All requirements numbered R01–R18 are release requirements. The identifiers link directly to the MVP backlog and acceptance scenarios.

| ID | Required behavior | Acceptance condition |
|---|---|---|
| R01 | Initialize or validate a workspace without changing participating repositories. | Resolve stable aliases to local Git roots, show branch and commit, reject duplicate roots, inaccessible paths and ambiguous aliases. |
| R02 | Read a versioned Markdown spec with a change ID, owner, explicit exclusions and uniquely identified acceptance criteria. | Reject duplicate IDs, empty criteria and malformed metadata with file and field guidance. Preserve the original prose. |
| R03 | Define scope as change, verify only or excluded with rationale. | Require an owner and explicit scope decision for every registered repository in the change workspace. Unlisted repositories remain unknown. |
| R04 | Map every criterion to work, affected repositories and required evidence. | Flag dangling references and uncovered criteria. Incomplete plans may be saved as drafts but cannot be confirmed. |
| R05 | Order work by explicit prerequisites and shared contract versions. | List parallel tasks and blocked tasks. Show the path of any cycle. Distinguish work prerequisites from integration-test inputs. |
| R06 | Confirm a plan revision before exporting actionable packets or executing checks. | Show scope, decisions, missing checks and changes since the last confirmation. Record local confirmer and time. A material edit invalidates confirmation. |

### Standard operating rules

A product-wide requirement and repository-specific instructions may disagree. The lead records the conflict, its owner and resolution in the plan. An unresolved conflict prevents confirmation. M0 only knows about instructions explicitly supplied to it. It does not claim complete discovery of local rules.

**Scope change example** — The API agent finds a previously unknown event consumer. Add it to the workspace, record the dependency and review the revised plan. The report must show the newly included consumer. No scope change may happen silently.

## 07. M0 requirements · Work and verification

| ID | Required behavior | Acceptance condition |
|---|---|---|
| R07 | Export Markdown and JSON packets per repository. | Include change and plan IDs, assigned work, relevant criteria, decisions, boundaries, upstream revisions, expected checks and explicit exclusions. Omit unrelated source and transcripts. |
| R08 | Record handoff and returned work. | Capture contributor label, candidate commit, notes and unresolved questions. Reject a packet for another change or superseded plan. A completion claim cannot pass a check. |
| R09 | Capture an execution snapshot. | Record base and candidate commits for every in-scope alias, resolved check inputs, declared environment and plan revision. Reject missing objects or uncommitted inputs for authoritative results. |
| R10 | Run explicitly trusted checks with bounded execution. | Show executable, arguments, directory and input aliases before first trust. Support timeout and cancellation. Treat start failure, cancellation and timeout separately from test failure. |
| R11 | Support checks spanning multiple repositories. | One check can reference several revisions and criteria. A failed integration check blocks every mapped criterion while preserving unrelated passes. |
| R12 | Collect external human observations where declared. | Require observer, time, statement, criterion and input revisions. Label self-reported evidence. Human observations cannot replace a required automated check. |

### Handoff contract

Packets work as files in an existing agent session, an IDE or a human review workflow. The developer chooses whether to disclose them to a provider. A packet includes the new intent after a correction and identifies superseded instructions. A human reviews what the agent changed and commits it in the normal Git workflow.

### Execution contract

Checks execute in a registered checkout or a trusted integration harness. The runner supplies only declared input paths. Record the revisions and working tree state before and after execution. If inputs change during the run, discard readiness credit. Repository code may have side effects. Users must run only trusted commands in an appropriate environment.

## 08. M0 requirements · Review and recovery

| ID | Required behavior | Acceptance condition |
|---|---|---|
| R13 | Calculate criterion and change readiness deterministically. | Require all mandatory checks to be current and passing, every criterion covered and all blocking questions resolved. Show every blocker, including integration failures. |
| R14 | Invalidate stale evidence. | A spec, plan, decision or scope edit invalidates all results in M0. A changed input revision invalidates checks that name it, including downstream checks that declare it as an input. |
| R15 | Export a portable, self-contained HTML report and versioned JSON. | Show the decision first, then the spec, dependencies, evidence, expected and actual outcomes, revision set, owners and next actions. Work without network access. |
| R16 | Resume interrupted work and retain history. | Preserve completed results, mark interrupted checks incomplete and retry only missing or stale checks when requested. Never report a partial write as a success. |
| R17 | Protect local work and output. | Prevent simultaneous updates to the same change. Keep private paths and raw logs out of portable reports by default. Provide a preview of an export. |
| R18 | Explain invalid input and support repeatable automation. | Provide stable exit codes and machine-readable errors with change, alias or criterion identifiers and recovery instructions. No interactive prompt in noninteractive mode. |

### Reviewer experience

On opening a report, the reviewer sees the affected rule, the repository or combined check, the active revision and what to do next. A filter can narrow the list without hiding the overall decision. The report distinguishes “all required checks passed” from “approved for merge.” Only the team can make the latter decision.

A saved report is a snapshot. It includes generation time and instructions for comparing its recorded commits with current work. It cannot promise continued freshness after export. A live status request must recalculate freshness before displaying readiness.

## 09. Decision rules and edge cases

### Evaluate evidence before aggregating

| Evidence state | Meaning | Required action |
|---|---|---|
| Missing | No result for a required check | Assign or run the check. |
| Running | An attempt has started | Wait or cancel. Retain earlier attempts as history. |
| Passed | Current inputs and expected observation matched | Inspect the recorded evidence. |
| Failed | A valid check observed a contradiction | Correct the implementation or explicitly revise the requirement. |
| Inconclusive | Environment, timeout or ambiguous output prevented a decision | Restore the environment and rerun. |
| Stale | A previously recorded result no longer matches the inputs | Reconfirm the plan if needed and rerun affected checks. |

**Decision precedence** — An invalid or unconfirmed plan is “Plan required.” Otherwise a current mandatory failure yields “Blocked.” Any remaining mandatory gap, pending attempt, conflict or unresolved question yields “Review required.” Only a fully satisfied confirmed plan yields “Ready for review.” Show secondary reasons even when a higher-priority state wins.

### Required invariants

- A confirmed plan must include at least one automated check spanning two or more repositories. A set of independent builds cannot satisfy this requirement.
- The latest attempt for a check on current inputs controls. Starting a retry removes prior readiness credit until the attempt finishes. A later pass retains the earlier failure in history.
- Advisory checks are visible but never count toward mandatory coverage. There is no force-pass switch. Changing a mandatory check to advisory requires a new plan and confirmation.
- A changed base, candidate, check definition, declared environment or harness revision invalidates dependent evidence. Missing or ambiguous dependency information causes conservative invalidation.
- Unknown schema versions, missing repositories, unreadable results and stale locks must produce an actionable explanation. Recovery never silently deletes a valid prior run.

> **Limit of proof** — M0 trusts the local operator, the declared dependency list and the check implementation. It cannot independently verify undeclared inputs, hidden environment changes or the integrity of an edited local report.

## 10. Interface and data contract

The following commands establish the intended workflow. They are proposed interfaces for engineering review. The CLI must also provide a complete example workspace, help for each command and validation without running code.

~~~sh
helmwing init
helmwing plan HW-042.md
helmwing plan HW-042 --confirm
helmwing packet HW-042 --repo transfers-api
helmwing record HW-042 --repo transfers-api --head HEAD
helmwing verify HW-042
helmwing status HW-042 --json
helmwing report HW-042 --format html
~~~

Resolve HEAD inside the named checkout. Repeat packet and record for each contributor. Verification must show the exact candidate set, including unchanged verify-only dependencies. Offer a dry run, explicit retry and noninteractive flags.

### Artifacts and ownership

| Record | Minimum data | Storage and lifetime |
|---|---|---|
| Workspace | Version, aliases, check IDs, dependency declarations | Portable manifest. Local path bindings and trust decisions stay private. |
| Change | Stable ID, owner, current spec, criteria, exclusions, decision history | Versionable Markdown and structured metadata owned by the team |
| Plan | Revision, scope, tasks, owners, criterion links, input aliases, confirmation | Preserve earlier revisions and explain differences. |
| Packet | Plan reference, target alias, relevant tasks and decisions | Regenerable. Superseded packets cannot attach new work. |
| Attempt | Check ID, input set, time, provenance, state, observed result, optional evidence reference | Local history by default. Raw logs require explicit opt-in. |
| Report | Schema version, snapshot, aggregate, blockers, evidence and next steps | Portable export. No embedded execution capability. |

### Automation behavior

For verification and status, return 0 for ready, 1 for a current required failure, 2 for incomplete or stale work, 3 for invalid configuration or unconfirmed plan and 4 for execution or storage errors. Operational errors take precedence for exit codes. Preserve all individual outcomes in JSON. Other successful commands return 0.

## 11. Quality, privacy and rollout constraints

These are acceptance targets for the proposed pilot, not measured performance. Establish reference hardware and record sample sizes in the release notes.

| Area | Release requirement and test |
|---|---|
| Performance | On a documented developer machine, measure 30 warm runs with eight local checkouts, 20 criteria and 40 results. Target p95 under 3 seconds for status and 5 seconds for report generation. Exclude external test runtime. |
| Reproducibility | Identical recorded inputs produce the same decision, check order and blocker list. Timestamps and run IDs may differ. JSON schemas are versioned and validated. |
| Compatibility | Run the two- and four-repository fixtures on Windows and Linux. Include paths with spaces, Unicode, detached HEAD, missing paths and separate worktrees. |
| Recovery | Interrupt a run while persisting results. Restart without losing completed evidence or silently overwriting a newer plan. Confirm a second writer is rejected. |
| Usability | A new reviewer can locate the failed rule, owner and next action within two minutes. Reports work by keyboard, at 200% zoom and without color cues. |
| Privacy | With network disabled, complete the fixture. Scan default exports for planted dummy secrets, user paths and raw logs. No telemetry or agent calls by default. |

### Trust boundaries

Treat specifications, repository instructions, check output and agent responses as untrusted data. Never execute embedded instructions. Render report content as escaped text. Avoid remote resources and active content in exported reports. Trust a check definition locally, including its executable, arguments and working directory. Reconfirm when that definition changes.

M0 runs commands with the user's permissions. Restrict inherited environment variables, require explicit opt-in for credentials and document that child processes may use the network. M0 provides no sandbox. Keep local history until explicit cleanup. Preview what will be removed and exclude repositories and source specifications from cleanup.

### Release and rollback

Distribute a versioned CLI and fixture with installation and removal instructions. Reject unsupported workspace versions without rewriting them. Back up before migration. A team can stop using Helmwing, keep its Markdown and reports, and continue ordinary Git review immediately.

## 12. MVP build sequence and acceptance

Deliver four working increments. Each has a user-visible result and an independent stop condition. The companion backlog contains dependencies and test links.

| Increment | Deliverable | Exit demonstration |
|---|---|---|
| A · Prove the mismatch | Two local repositories, one spec, a supplied integration check, basic status and offline report | Existing tests pass. The known mismatch blocks review. The corrected candidate passes. A revision change invalidates the result. |
| B · Coordinate the work | Four repositories, dependency plan, change history, packets and return records | Two contributors using different tools work from the same rule. A correction makes an old packet unusable. |
| C · Pilot safely | Recovery, machine-readable output, export review, supported OS tests, installation and pilot runbook | A second team repeats the workflow unaided and can resume an interrupted run. |
| D · Validate pilot inputs | Read-only workspace preflight, current report comparison and validation of native qualification records | A draft passes setup without earning review credit. Changed reports fail comparison. A missing host or missing study evidence keeps M1 on hold. |

### Mandatory acceptance suite

| Test | Setup and expected outcome |
|---|---|
| AT01 | Seed the HW-042 mismatch. Both local suites pass. Direct self-approval succeeds unexpectedly. AC-01 fails and the report names the API. |
| AT02 | Apply the fix. Run negative and positive controls. Both meet expectations and readiness is restored only after all required checks finish. |
| AT03 | Remove the integration check, omit a criterion mapping or introduce a dependency cycle. Confirmation fails with specific corrective guidance. |
| AT04 | Change the API commit after a pass. The API and integration results go stale. Unrelated checks remain valid. Change the spec and all results go stale. |
| AT05 | Use two different agent tools or one agent and one human. Both receive the revised rule. A stale return record is rejected. |
| AT06 | Cancel a check, simulate missing tooling and restart. No false pass. A retry preserves the history and returns the documented status. |
| AT07 | Submit untrusted check changes, hostile markup and dummy secret output. No implicit execution or sensitive default export occurs. |
| AT08 | Run offline on both supported platforms. Confirm locks, paths, accessible output, timing targets and a successful clean removal. |

## 13. Pilot, measures and stop conditions

### Proposed evaluation

Recruit two teams and at least three independent reviewers. Collect five comparable baseline examples before onboarding. Target ten real changes across two or more repositories during a four-week pilot. Record repository count, criteria count and change complexity. Revisit enrollment if fewer than ten cases qualify.

Build a separate fixture set of ten known mismatches and five valid controls. Include UI/API disagreement, event contract drift, omitted consumer, stale revision and unavailable evidence. Label each expected result in advance. Include cases outside the configured checks to measure coverage gaps honestly.

| Measure | Calculation | Proposed threshold |
|---|---|---|
| Unsafe readiness | Known violated mandatory checks or stale inputs reported ready | Zero across fixtures and observed pilots |
| Mismatch detection | Seeded mismatches correctly identified and attributed, divided by ten | At least 8 of 10. Missing evidence alone earns no detection credit. |
| Unnecessary blocking | Valid control cases incorrectly withheld after checks complete | At most 1 of 5 |
| Review effort | Median active minutes to identify affected scope, blockers and next step versus comparable baseline | At least 25% lower with no increase in missed issues |
| Setup burden | Median time to first report on a preconfigured development machine | At most 30 minutes |
| Repeat use | Voluntary reuse for a subsequent eligible change | At least one lead on each team reuses it |

Use opt-in local timing logs and reviewer worksheets. Record command stage, duration, counts, result and reason category only. Keep source, prompts and user identities out of analytics. Report raw counts and confounders. This is a directional pilot.

### Decision after the pilot

**Advance** to M1 if safety and outcome thresholds hold, both teams repeat and reviewers identify a concrete benefit. **Revise** if reviewers benefit but setup or coverage misses targets. Fix the largest friction point and repeat once. **Pause** immediately for an unsafe ready result or unapproved disclosure. **Stop or narrow** if neither team reuses the tool, or a repeat study shows no improvement over a checklist plus existing CI.

## 14. M1 · Shared pull request review

**Outcome** — A reviewer opens one change from any linked pull request and sees whether the current group of revisions still satisfies the spec.

### Deliverable

Ship a headless verifier, static cross-repository report and one Git-host integration. Choose GitHub or Azure DevOps based on pilot access. Keep the change model provider-neutral. Teams may publish advisory status before choosing enforcement.

| ID | Capability | Acceptance |
|---|---|---|
| M1.1 | Link a change ID, criteria and repository aliases to pull requests. | From each included PR, an authorized reviewer can reach the same change revision and evidence. |
| M1.2 | Compare current base and candidate revisions with the reviewed snapshot. | A force-push, changed base or edited spec invalidates the affected readiness before the next decision. |
| M1.3 | Ingest CI results and publish one idempotent status per snapshot. | Duplicate and out-of-order events never restore stale success. Retries do not create repeated comments. |
| M1.4 | Respect repository permissions and credential scope. | A reviewer without access cannot retrieve protected names, logs or diffs. Incomplete visibility cannot produce a full-scope approval. |
| M1.5 | Record human review and merge order separately. | A merged prerequisite triggers re-evaluation of the remaining work. Partial delivery is visible and has a named owner. |

### Operating rules

Reconcile missed events on demand. If the host cannot be reached, show unknown freshness and withhold a new positive status. Run untrusted contributions without privileged publication credentials. Keep local report export functional during host outages.

**Exit test** — Two reviewers use one real host across three linked pull requests. Update one branch during review, deliver a late success for the previous commit and simulate a partial merge. Reviewers must see the remaining blockers and correct ownership. Pilot teams may disable publication without losing local history.

**Defer** — Second provider, centralized policy and agent scheduling. If CI integration alone solves the main problem, continue improving review before investing in autonomous execution.

## 15. M2 · Assisted impact analysis

**Outcome** — A lead can ask which repositories are likely affected, inspect why, correct the plan and see the consequences of a revised requirement.

### Deliverable

Build a read-only repository catalog, dependency view, planning assistant and plan comparison. Begin with explicit references, manifests, public interfaces and declared event contracts. Make model-assisted recommendations optional.

| ID | Capability | Acceptance |
|---|---|---|
| M2.1 | Discover dependencies with provenance. | Every suggested edge links to a file, manifest, contract or owner declaration at a known revision. Mark outdated edges. |
| M2.2 | Propose scope, tasks and test gaps. | Explain each suggestion and distinguish direct references, inferred consumers and unknown areas. A lead can accept, reject or add items. |
| M2.3 | Capture corrections from ordinary conversation as proposals. | Before a handoff, show proposed decisions for confirmation. No agent statement can silently supersede a confirmed rule. |
| M2.4 | Compare old and new plans. | Show added owners, changed contracts, invalid evidence and newly blocked tasks. Require confirmation before publishing new packets. |
| M2.5 | Respect data boundaries. | Search only authorized repositories. Display the context to be sent to any optional model. An offline manual planning route remains available. |

### Evaluation and release gate

Replay at least 20 historical changes. Two maintainers establish expected scope independently and reconcile disagreements before scoring. Withhold final diffs from planning input. Separate affected repositories from unrelated cleanup changes.

Target at least 90% recall and 70% precision for proposed repository scope. Also measure time to confirm a plan and reasons for overrides. A silent omission of a declared critical consumer blocks default enablement. If suggestions waste reviewer time, keep the catalog and manual planner while revising ranking.

**Dependency** — Use confirmed plans and missed-scope feedback from M0 and M1. Do not publish organization-wide indexes until access isolation is demonstrated.

## 16. M3 · Managed agent execution

**Outcome** — A lead delegates an approved plan to multiple workers, inspects the resulting diffs and resumes after failure without losing corrections or overwriting another contributor.

### Execution model

| ID | Capability | Acceptance |
|---|---|---|
| M3.1 | Preview assignment and context. | Show worker, provider, repository, base revision, permitted paths, commands, limits and expected evidence before dispatch. |
| M3.2 | Run bounded workers. | Enforce file, credential, process and network boundaries outside the model. Block dispatch if required isolation is unavailable. A Git worktree alone is insufficient. |
| M3.3 | Coordinate dependencies and writers. | Start independent tasks concurrently. Serialize writers targeting the same output. Block dependents after a failed prerequisite. |
| M3.4 | Handle cancellation and retry. | Stop active work, preserve partial diffs, prevent duplicate publication and resume only against a validated current plan. |
| M3.5 | Change providers or return to a human. | Export the approved spec, decisions, constraints, outstanding work and verification state. Preserve the selected provider until explicitly changed or a declared role override applies. |
| M3.6 | Separate writing from review. | Revoke stale approval when the reviewed diff changes. Require an authorized person before publishing externally. An agent cannot approve its own changes. |

### Boundaries and failure handling

Deliver one execution adapter and a manual fallback first. Add a second provider to prove portability before calling the workflow provider-independent. A sepiAI adapter is optional. Keep native sessions available for manual work and label their evidence accordingly.

A user can set per-run time, concurrency and cost ceilings. If cost is unavailable, disclose that limitation and decline runs requiring a strict cost cap. No silent provider fallback. No automatic merge, deployment or destructive cleanup.

**Exit test** — Execute a four-repository change with two providers. Cancel one worker, introduce a corrected criterion, resume through another provider and verify that stale work cannot publish. A boundary violation, lost work or duplicate external action pauses rollout. Manual packets remain available.

## 17. M4 · Enterprise controls

**Outcome** — Platform owners can standardize requirements across teams while repository owners retain control of their code and release decisions.

### Deliverable

Choose a managed service with customer-controlled runners or a customer-hosted deployment based on data residency, connectivity and support constraints. Deliver one supported deployment profile before committing to both.

| ID | Capability | Acceptance |
|---|---|---|
| M4.1 | Organization sign-in, scoped roles and lifecycle management | Revocation blocks access to hosted reports, runners and future exports. Prior downloads remain outside platform control. Test team, project and tenant boundaries, including cached results. |
| M4.2 | Versioned standards with inheritance | Show the effective rule and source for each decision. A repository can tighten a mandatory baseline. A relaxation requires an explicit exception. |
| M4.3 | Exceptions and separation of duties | Capture reason, approving role, affected scope, compensating evidence and expiry. Show an exception as an exception. Never relabel a failed test as passed. |
| M4.4 | Audit, retention and export | Reconstruct spec changes, access, assignments, evidence, approvals and overrides. Restrict logs, apply retention rules and demonstrate deletion or documented holds. |
| M4.5 | Runner administration and reliability | Register and revoke runners, constrain provider destinations, detect unavailable workers, restore backups and reconcile interrupted jobs. |
| M4.6 | Second source host and work tracking | Link host and work-item IDs without granting access across boundaries. Demonstrate equivalent review semantics on both supported hosts. |

### Launch gates

Two teams adopt a common rule with distinct local extensions. Demonstrate expired exceptions, an identity revocation mid-run, cross-tenant denial, a host outage and a recovery exercise. Define support ownership, incident response, data handling and service objectives with a design partner before general availability.

**Commercial hypothesis** — Team coordination may support paid workspaces. Governance, controlled runners and auditability may justify enterprise licensing. Test buyer willingness to pay and deployment cost before choosing a pricing unit.

## 18. M5 · Portfolio coordination

**Outcome** — Multiple teams can identify overlapping work, sequence compatible releases and explain which specifications are affected by a proposed contract change.

| ID | Capability | Acceptance |
|---|---|---|
| M5.1 | Observe concurrent changes across teams. | Flag two open changes that modify the same contract incompatibly. Show the relevant revisions, owners and affected consumers. |
| M5.2 | Plan compatible rollout and recovery. | Capture producer and consumer version ranges, migration windows, rollback constraints and owners. Make partial release explicit. |
| M5.3 | Reevaluate downstream evidence. | A changed prerequisite reopens the affected checks without discarding unrelated evidence. Explain why each result changed. |
| M5.4 | Connect external systems through documented APIs and events. | Export change summaries and consume build or release evidence with scoped access, stable versions and duplicate handling. |
| M5.5 | Measure coordination outcomes. | Show review effort, repeated failures, overrides and missed impact by team or system. Avoid developer rankings or volume-based productivity claims. |

### Demonstration

Team A changes an approval event. Team B is adding a new consumer against the old contract. Helmwing shows both active specifications, explains the conflict and names the owners. The teams agree on an additive event change and a deprecation window. A partial release leaves the old consumer visible until its compatibility check passes.

### Exit and strategic options

Prove the scenario across at least two independently owned teams and one real release sequence. Track owner-confirmed collisions, alert fatigue, time to resolution and missed conflicts. Keep recommendations advisory until teams accept the accuracy and can reverse mistakes.

Possible extensions include IDE views, private adapter distribution, reusable domain-specific checks and release evidence from production. Each requires a named customer problem, a measurable baseline and its own investment decision. Coordination must remain useful even if every implementation is performed by a human.

## 19. Risks, decisions and kickoff

### Risks to monitor

| Risk and early signal | Response | Owner role |
|---|---|---|
| False confidence from weak checks. Reviewers interpret passing as correctness. | Label the exact claim, require integration evidence and test known counterexamples. | QA lead |
| Plan maintenance outweighs the benefit. Teams copy stale files or skip updates. | Measure preparation time, remove duplicate fields and compare with a checklist. | Product lead |
| Dependency omissions. A consumer is discovered after approval. | Record unknown scope, review exclusions and track misses for M2. | Technical lead |
| Private context escapes. Packets include unrelated code or secrets. | Default to local storage, preview exports and constrain later provider access. | Security lead |
| Scope grows into a second coding environment. | Require the same acceptance flow to work with a human contributor. | Product lead |
| A partial merge breaks compatibility. | Record order, owners and recovery steps. Preserve existing branch protections. | Release lead |

### Decisions to validate before expansion

- **Before A** — Identify the first two pilot repositories and the person who owns a reliable integration check. Use the synthetic HW-042 fixture until access is available.
- **Before B** — Observe the agents and handoff formats already used by the pilot team. Validate Windows paths, local setup and where the spec should live.
- **Before C** — Agree on collection consent, baseline cases and who can stop the trial. Confirm whether local command execution is permitted.
- **Before M1** — Choose the first host from pilot demand. Azure DevOps is a candidate for enterprise use and GitHub for broader developer adoption. Preserve both as options.
- **Before M3 and M4** — Validate permitted providers, deployment constraints, ownership of execution infrastructure and which approvals must remain human.

### First engineering assignment

Build the smallest repeatable demonstration of AT01 and AT02. Ship a failing fixture, its corrected version, a runnable integration check, a sample plan and a report a reviewer can open offline. Ask an engineer unfamiliar with the change to explain what failed. Use the answer to decide which report details to improve before adding agent execution.

**Document status** — The approved identity and attached brand guide inform the terminology and example. All milestone scope, test fixtures, thresholds and commands are proposals. No release, customer adoption or performance result is implied.
