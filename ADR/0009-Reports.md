# ADR 0009 · Reports

Proposed · December 28, 2026

## Context

Reviewers need a portable view without an account. Automation needs an independent data contract.

## Decision

Provide versioned JSON plus escaped self-contained HTML.

## Alternatives

A live SPA enables freshness but requires service infrastructure. Terminal output alone is hard to share and inspect.

## Consequences

Render from a sanitized projection. Include snapshot date and currentness caveat. Keep assets local and scripts absent.

## Validation and reconsideration

Test keyboard reading, zoom and markup escaping. At M1 reconcile live heads before publishing host status.
