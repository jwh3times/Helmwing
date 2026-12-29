# ADR 0006 · Evidence

Proposed · December 28, 2026

## Context

Local builds can pass despite a business contradiction. A single approval flag loses the reason for the decision.

## Decision

Derive readiness from current mandatory results with an explicit cross-repository check.

## Alternatives

An LLM verdict is difficult to reproduce. Manual sign-off can remain meaningful but cannot replace automated evidence.

## Consequences

Bind attempts to revisions. Preserve old failures and retry history. A plan edit triggers broad invalidation in M0.

## Validation and reconsideration

Validate V01–V10. Consider finer invalidation only after proving no missed dependencies on the full mismatch suite.
