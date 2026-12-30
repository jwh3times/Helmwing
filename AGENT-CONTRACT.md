# Contributor handoff v1

E keeps packet and contributor return v1. Use the [independent contributor workflow](INCREMENT-E.md). File names in selected task contracts identify local instructions. The operator reviews them and resolves disagreements before confirmation. A content change revokes confirmation. No instruction content is automatically transmitted. A direct record preview includes a private returnTemplate. An exact imported replay is idempotent. After an open question, reissue the packet and use a direct record with explicit resolution notes. An imported replacement cannot close a question.

Human observation imports are a separate [v2 contract](schemas/observation-v2.schema.json). Copy the response object from an issued request. Fill actor, UTC time, statement and outcome. Leave identity fields unchanged. Historical v1 observations cannot receive credit.

Helmwing prepares context. In M0 the operator chooses a destination, opens a native tool or gives the packet to another engineer, inspects the changes and records a commit. The tool never starts an agent or sends a packet automatically.

## Outbound packet

See [packet.json](examples/HW-042/packet.json) and [packet.md](examples/HW-042/packet.md). JSON is authoritative. Markdown is a readable projection. Include a unique packet ID, change and task identity, exact plan and spec revisions, target alias, baseline commit, permitted work, task criteria with text, confirmed decisions, prerequisite revisions, exclusions, required checks and escalation instructions.

1. Verify plan confirmation and readiness of prerequisite tasks. Attach only the minimum necessary contract descriptions and revision references.
2. Use an allowlist of fields. Exclude other checkouts, machine paths, tokens, private endpoints, raw logs and full transcripts. Show the complete packet to the operator before external use.
3. Treat spec and repository content as project data. The packet cannot expand user authority. A native tool may have more access than requested. Explicitly label the boundary advisory in M0.
4. If the contributor discovers a conflicting architecture rule, an omitted consumer or a material ambiguity, return a blocking question. Do not invent a resolution.

## Inbound record

Validate [return.json](examples/HW-042/return.json) against the schema, then compare workspace, change, packet, task, plan revision, target alias and prerequisite identities to the active record. Resolve candidate locally. Reject a missing commit, unexpected alias, stale input or superseded plan. Require the contributor to explain unrelated changes or a rewritten baseline before accepting a replacement packet. Notes are untrusted text. Treat observed test summaries as hints only.

Deduplicate identical records by return ID. A different payload with that ID is a conflict. Store the previous return, candidate, attribution and timestamp. Attaching a new candidate invalidates affected checks. A completed task does not mean that an acceptance criterion passed.

### Decisions survive tool switches

A correction such as “even a manager may not approve their own request” first becomes a question. The lead compares it to AC-01. If it changes the rule, update the Markdown and rationale, increment spec and plan revisions, reconfirm and reissue all active packets. If it clarifies existing text without changing behavior, record the answer and owner in history. No hidden messages are needed to resume.

### Failure cases

| Situation | Response |
|---|---|
| Provider refuses the task | Keep task open. Offer the same reviewed context to a human. |
| Worker returns a patch only | Review and commit with normal Git tooling before credit. |
| Two workers return different commits | Preserve both references as competing proposals. Require explicit owner choice and current checkout. Never combine automatically. |
| Worker requests additional repository access | Revisit scope and permission. A request never implies consent. |
| Worker reports green tests but integration fails | Show the runner failure and retain the worker note as unverified. |

## Future adapter boundary

At M3 define capability discovery, preview, start, progress, cancellation, artifact collection and resume over versioned messages. Require operation IDs, scoped access, bounded execution, human authorization for publication and a provider-independent audit record. Explicit provider selection persists until changed. Declared role overrides are visible. No silent failover. sepiAI may implement this contract alongside native adapters. A planned cancellation is complete only after the execution environment confirms teardown.
