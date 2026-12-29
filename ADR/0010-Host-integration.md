# ADR 0010 · Host-integration

Proposed · December 28, 2026

## Context

Teams may use Azure DevOps or GitHub. Their authorization rules and status lifecycles differ.

## Decision

Select one host at M1 and keep the host boundary narrow.

## Alternatives

Dual launch doubles permission testing. Hard-coding a host into the plan would hinder portability.

## Consequences

Use opaque provider IDs with scoped reads, current-head reconciliation and idempotent status writes. Unknown permissions withhold positive results.

## Validation and reconsideration

Demonstrate a stale webhook, partial merge and revoked access on the first host. Add the second at M4 or earlier only with funded demand.
