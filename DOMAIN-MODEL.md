# Domain model | What a decision means

In E a human observation answers one private, issued request. A request binds a check epoch, confirmed intent, prompt and exact input tuples. Reissue invalidates the previous answer. Return questions use the immutable return ID plus a one-based item number. A local replacement records the resolution and replacement identity. See [ADR 0015](ADR/0015-Current-evidence.md).

A change coordinates one intended behavior across repositories. A Git commit identifies code. A plan revision identifies the agreement about what to build. A verification attempt observes that agreement on a particular set of inputs. None of the three can substitute for another.

~~~mermaid
erDiagram
  WORKSPACE ||--o{ REPOSITORY : registers
  WORKSPACE ||--o{ CHANGE : tracks
  CHANGE ||--|{ SPEC_REVISION : preserves
  SPEC_REVISION ||--|{ CRITERION : defines
  SPEC_REVISION ||--o{ PLAN : informs
  PLAN ||--|{ TASK : assigns
  REPOSITORY ||--o{ TASK : hosts
  TASK ||--o{ PACKET : exports
  PACKET ||--o{ RETURN_RECORD : receives
  PLAN ||--|{ REQUIREMENT_LINK : requires
  CRITERION ||--o{ REQUIREMENT_LINK : covers
  CHECK ||--o{ REQUIREMENT_LINK : verifies
  CHECK ||--o{ ATTEMPT : observes
  SNAPSHOT ||--o{ ATTEMPT : binds
  PLAN ||--o{ SNAPSHOT : evaluates
~~~

## Ownership and identifiers

| Boundary | Identity | Invariants |
|---|---|---|
| Workspace | workspace ID and stable alias | Two aliases cannot bind the same checkout. A rename requires a reviewed mapping. Local roots never become portable identity. |
| Change | workspace plus change ID | Current intent points to one spec revision and at most one active confirmed plan. Keep prior revisions accessible. |
| Criterion | change plus AC ID, interpreted at a spec revision | Describe observable behavior. Retire removed IDs permanently. Do not silently reuse identifiers. |
| Plan | change plus strictly increasing plan revision | One disposition per workspace alias. All active work has owners. No unresolved conflict or cycle on confirmation. |
| Task | plan plus task ID | One target alias, at least one criterion and zero or more prerequisite tasks. Output and contract assumptions are explicit. |
| Decision | change plus decision ID and revision | A proposal has no authority until incorporated and confirmed. Keep rationale and supersession history. |
| Packet | plan plus task plus unique export ID | An immutable subset. An old packet can be read but cannot update a new plan. |
| Return | packet plus return ID | A declared candidate, questions and attribution. No authority over test outcomes or approval. |
| Snapshot | plan plus unique snapshot ID | Sorted alias, base, candidate, binding identity, harness and environment references. Never infer freshness from ID alone. |
| Attempt | change plus check ID plus monotonic sequence | One durable start and at most one terminal result. Ignore wall clock for ordering. |
| Report | snapshot plus generation plus export time | A projection. Regenerating it never changes readiness. |

## State transitions

| Entity | Valid progression | Guard |
|---|---|---|
| Plan | Draft → confirmed → superseded | Confirmation requires current inputs and a valid graph. A correction creates a new draft. |
| Task | Planned → available → handed off → returned | Prerequisites have current returns or a recorded verified baseline. A changed prerequisite reopens affected work. |
| Packet | Issued → returned or superseded | Reject conflicting duplicate returns. A corrected return uses a new return ID. |
| Attempt | Running → passed, failed or inconclusive | Persist interruption as inconclusive. Derive missing and stale at evaluation time. |
| Change | Plan required, blocked, review required or ready for review | Always derived. A manual edit to a summary cannot change the outcome. |

## Rules that span boundaries

The plan references one spec revision. A task may implement multiple criteria. A check may cover multiple criteria through separate links and must declare every repository it consumes. Work prerequisites order contributors. Check inputs determine evidence freshness. Release order remains a separate concern.

A material correction invalidates prior confirmation. A new candidate changes the snapshot, and only checks whose effective inputs changed lose credit. A stale return from a changed prerequisite prompts explicit re-acknowledgment from downstream owners. Reaffirmation can reuse a commit, but it cannot reinstate stale test results.

### Worked transition

For HW-042, the requester UI check passes while the direct API test fails. AC-01 is blocked. The API owner commits a fix. Before rerunning, the prior failure is historical and the combined test is stale, so the decision becomes review required. If all current mandatory tests pass and no questions remain, the change becomes ready for review. The change has still not been approved or merged.

### Persistence contract

Value objects are immutable. Generate revisions and attempt sequences inside the write lock. Carry UTC timestamps for display and an expected generation for concurrency. A duplicate identical command with the same request ID returns its existing outcome. A reused ID with different content is a conflict. Local actor names are self-reported and unsuitable for future enterprise authorization.
