# ADR 0012 · Select one engine after the two Increment A prototypes

> Historical recommendation. [ADR 0013](0013-Rust.md) selects Rust for B and subsequent development.

**Proposed · December 29, 2026.** Both prototypes have been implemented. No final production language or deployment approval is implied. This updates the evidence for [ADR 0011](0011-Increment-A.md).

## Context

The Linux implementations agree on the supplied acceptance cases and portable evidence. Rust has typed lifecycle variants, smaller binaries and lower observed command latency. Go meets the timing budgets, has a shorter release build and has no external module graph. Development rebuild times are close. See [the measured comparison](../COMPARISON.md).

## Recommendation

Keep Go as the working reference for B. Archive Rust as a functioning comparison until the owning team reviews the decision. Do not implement B twice. A small team would otherwise need to evolve the schema, private state and recovery logic in parallel. Avoid adding a foreign function boundary between the implementations.

Before implementing work packets, strengthen Go's validation of attempt combinations and use controlled constructors. Require explicit tests for prior packet invalidation, stale approvals, canceled attempts and changed intent. Preserve the portable evidence contract as a separate conformance suite.

## When to choose Rust instead

Choose Rust before B if native Windows testing passes and the maintainers want to invest in type-enforced transitions or have a concrete distribution constraint. The three negative compile probes show exactly what Rust currently prevents. Measure one realistic packet supersession change if the team needs more evidence. A change of engine requires re-confirmation and re-verification in a fresh coordination folder. No private state migration is promised.

## Open gates

Native Windows cancellation, descendant containment, lock semantics and recovery require observation. The two-minute reviewer test remains open. Neither prototype has been approved for sensitive production work. Revisit once platform owners, the maintaining team and the security reviewer are identified.
