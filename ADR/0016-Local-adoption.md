# ADR 0016 · Local adoption and decision boundaries

Implemented for local evaluation. Extends ADRs 0002, 0003, 0007 and 0008.

## Decision

Keep one Rust package and extract typed aggregation to the library. The CLI validates coverage, establishes evidence freshness, prepares typed evidence and renders results. Future presenters must reuse these rules. Defer a service or database until a demonstrated requirement justifies it.

Compose existing v1 documents using explicit local commands. Allow incomplete registration counts during setup only. Require strict contracts at execution. Stable workspace and alias pairs identify logical repositories in M0. Physical worktrees, tools, backups and grants stay private. Rebinding requires new review when the effective identity changes. M1 will require an independent mapping to immutable provider identities.

Serialize local edits and normal operations with a workspace lease in addition to the change lease. Keep read-only preflight separate. Save backups before replacing authored files and publish replacements by rename. Multi-document edits are individually published. After interruption, inspect the files and recover a consistent pair from backup before continuing. Use one author and avoid concurrent external editors.

Explicit references to root AGENTS.md and CLAUDE.md files bind normalized contents into confirmation. Only the reference is included in the packet. Never infer commands or grant authority from these files. Native agent policies remain the operator's responsibility.

## Consequences

The lock serializes unrelated changes in one workspace. Reassess concurrency and disk use during dogfooding. Simplicity and local recovery take precedence over background sync. Defer automatic instruction discovery and external execution. Test drift, malformed drafts and a second business domain.
