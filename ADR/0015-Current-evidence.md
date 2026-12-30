# ADR 0015 · Request-bound observations and check results

Implemented for local evaluation in 0.5.0-e. Independent safety review pending. Extends ADRs 0004, 0006 and 0014.

## Context

In the D fixture a mandatory observation was marked stale after the prompt changed. Reimporting the identical old response associated it with the new evidence key and returned ready. An exact commit set alone cannot identify the question answered. The production runner also knew the transfer demo's expected messages.

## Decision

The operator issues a human review against a confirmed plan and clean inputs. Issuance advances that check's epoch and stores the request ID, issue time and effective evidence key in private state. A v2 response must match that active request, current key and exact clean revisions. An identical replay is idempotent. Replacements require reissuance. Compare timestamps at whole-second precision. Request IDs correlate records within one local trust boundary. They provide no proof of identity or authorship.

Retain v1 historical observations without granting them credit. Reconfirm after upgrading and repeat relevant work. The portable workspace, plan, packet, contributor return and report remain v1. Legacy readers must stay off E state.

Use a reserved harness revision prefix for structured v1 results. Validate process exit, identity, output limits and public summary fields before recording them. Only the reviewed plan defines required coverage. Legacy exit-code adapters remain available. The generic evaluator consumes the same states for both. Transfer vocabulary belongs to the example.

## Consequences

Lost request output requires a new request. A user can still make a dishonest assertion. A trusted adapter can still misrepresent behavior. Before hosted use, authenticate the actor and establish independent evidence provenance. Test prompt changes, reversion, replacement, duplicate returns, malformed output and conflicting process outcomes. Preserve the pause until independent review.
