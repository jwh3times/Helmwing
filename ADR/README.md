# Architecture decision records

[0015 · Current evidence](0015-Current-evidence.md) and [0016 · Local adoption](0016-Local-adoption.md) describe the E prototype. Independent review remains open.

[0014 · Recovery and consent](0014-Recovery-and-consent.md) describes the C implementation.

[0013 · Rust](0013-Rust.md) is accepted. [0012 · Full Go and Rust comparison](0012-Dual-prototype.md) retains the original tradeoffs.

Proposed on December 28, 2026. Accept a record only after its gate is met. Record reviewer, date, evidence and superseding record on change.

- [0011 · Increment A](0011-Increment-A.md) — Go prototype implemented. Production approval pending.
- [0001 · Runtime](0001-Runtime.md) — Superseded for A. Original proposal to use C# and .NET 10 LTS for the CLI and the reusable engine.
- [0002 · Deployment](0002-Deployment.md) — Start with one local process and a pure decision library.
- [0003 · Git](0003-Git.md) — Invoke installed Git through an argument-vector adapter.
- [0004 · Contracts](0004-Contracts.md) — Use Markdown with a fenced JSON object and standalone versioned JSON records.
- [0005 · Persistence](0005-Persistence.md) — Use private immutable file generations and OS-held writer locks.
- [0006 · Evidence](0006-Evidence.md) — Derive readiness from current mandatory results with an explicit cross-repository check.
- [0007 · Handoff](0007-Handoff.md) — Export bounded portable work packets before adding provider execution.
- [0008 · Trust](0008-Trust.md) — Separate planning, local command trust, evidence and publication permissions.
- [0009 · Reports](0009-Reports.md) — Provide versioned JSON plus escaped self-contained HTML.
- [0010 · Host-integration](0010-Host-integration.md) — Select one host at M1 and keep the host boundary narrow.
