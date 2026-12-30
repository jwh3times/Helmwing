# Specification and plan format v1

In E, change new scaffolds one criterion and one task per alias. Use change draft to inspect coverage gaps. Each authoring operation advances the plan revision. Criterion, exclusion and resolution edits also advance the spec revision, rewriting the JSON fence and retaining surrounding prose with normalized line endings. Backups preserve prior bytes. The exact task contract entries “Review AGENTS.md” and “Review CLAUDE.md” select local instruction references for confirmation. See [Increment E](INCREMENT-E.md).

Use [the complete example](examples/HW-042/HW-042.md) with [its reviewed plan input](examples/HW-042/plans/HW-042.json). JSON is the machine format. A Markdown wrapper keeps the human purpose, tradeoffs and scenarios readable in any repository.

## Parsing rules

File name equals the change ID plus .md. Read UTF-8, tolerate an initial BOM, normalize CRLF to LF and reject NUL. Limit v1 spec size to 1 MiB. After the first level-one heading and blank lines expect exactly one fenced block marked helmwing with a JSON object. Do not execute, interpolate, include or resolve references in prose. Disallow duplicate keys, unknown properties, invalid enums and unrecognized versions. Treat IDs as case-sensitive and do not coerce numbers or strings. Report filename, JSON pointer, line when available and recovery instruction.

Schema files under schemas/ use JSON Schema Draft 2020-12. Schema validation precedes graph and cross-document checks. No runtime schema download. Structured fields govern automated behavior. A conflict with prose must be resolved by the owner before confirmation.

| Field | Meaning |
|---|---|
| version, changeId, revision | Format, durable business identifier and monotonically increasing intent revision |
| owner, intent | Team accountable for the change and concise business goal |
| exclusions | Explicitly out-of-scope outcomes. An empty list means the author considered the boundary. |
| criteria | Stable AC IDs and independently observable expectations. Include negative cases and a positive control. |
| decisions | Confirmed interpretations identified by ID, text and rationale. Proposed corrections stay outside this list until reviewed. |

## Plan fields and invariants

A plan is a separate JSON file, so execution details can change without rewriting requirements. Its identity is changeId plus revision. Bind specRevision and workspaceId. Keep scope disposition, reason and owner for every registered alias. Every change alias needs a task. Verify-only aliases contribute evidence, never write tasks. Excluded aliases require a rationale and cannot supply active tasks or check inputs.

Tasks declare target, responsible role, instructions, acceptance references, prerequisite task IDs and contract assumptions. Run a stable topological sort, processing available IDs alphabetically by layer. Print an actual cycle path on rejection. Each criterion must have at least one task and one mandatory check covering it. For each task/criterion pair require at least one mandatory check that includes the task repository. Each verify-only alias must appear in a mandatory check. At least one mandatory automated check must consume two or more distinct aliases.

The plan links check IDs to criterion IDs and marks them required or advisory. No duplicate link for a check ID. One link may cover multiple criteria. All listed criteria must pass for a combined pass. A failed combined check blocks each linked criterion. Separate check IDs improve attribution. Resolve every reference, reject self-edges and show all conflicting owners. Nonempty openIssues prohibits confirmation.

## Change control

Preserve original bytes. Compare normalized spec text and deterministic serialized plan fields. A prose edit counts as material in M0. Refuse reuse of a confirmed revision for different content. On spec correction, increment spec and plan revisions, record rationale, show prior wording, update all affected links and require confirmation. On plan-only edits increment the plan. Accepted decisions cannot be changed through a return record.

Future readers reject unsupported versions with a supported range. A migration must preview differences, write a separate draft and retain the original. Never migrate on status.

## Negative examples

- AC-02 has a task but only an advisory check. Return COVERAGE_GAP with AC-02 and the task ID.
- A task depends on itself via T3 → T2 → T3. Return PLAN_CYCLE and the path.
- The specification says the requester can never approve. An unapproved note proposes a role exception. Keep the original rule and open a blocking question.
