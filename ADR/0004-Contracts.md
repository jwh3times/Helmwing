# ADR 0004 · Contracts

Proposed · December 28, 2026

## Context

Intent must be readable in Git while identifiers and links require unambiguous parsing.

## Decision

Use Markdown with a fenced JSON object and standalone versioned JSON records.

## Alternatives

Free-form extraction can miss changes. YAML is familiar but adds parsing choices. A database-only spec excludes normal review.

## Consequences

Keep schemas with examples. Reject unknown fields and versions. Inline business decisions in the spec. Convenience importers may arrive later.

## Validation and reconsideration

Exercise AT03 and AT05. Revisit authoring UX if repeated formatting errors dominate setup time. Keep the wire representation stable.
