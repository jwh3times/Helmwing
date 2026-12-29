# ADR 0005 · Persistence

Proposed · December 28, 2026

## Context

The pilot has one operator, small plans and a strong offline requirement.

## Decision

Use private immutable file generations and OS-held writer locks.

## Alternatives

SQLite offers transactions and queries at the cost of a database dependency and migrations. Sharing mutable JSON in Git risks stale positive decisions.

## Consequences

Pay for explicit recovery behavior. Refuse unsupported filesystems. Never trust a corrupt newer generation or clean up another writer’s work.

## Validation and reconsideration

Run crash and race tests before rollout. Adopt SQLite before claiming durability if the file protocol fails those tests. Hosted state needs transactional storage.
