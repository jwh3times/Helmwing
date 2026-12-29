# ADR 0001 · Runtime

Proposed · December 28, 2026. Superseded for Increment A by [0011](0011-Increment-A.md).

## Context

The same rules must survive CLI, CI and service execution. The assumed maintainers know C# and TypeScript.

## Decision

Use C# and .NET 10 LTS for the CLI and the reusable engine.

## Alternatives

Go simplifies distribution. Rust offers tight runtime control. Node fits extensions. The baseline scores and sensitivity analysis are in TECHNOLOGY-STACK.md.

## Consequences

Publish self-contained per target. Pin SDK, dependencies and restore lock. Republish runtime patches. Keep native AOT optional.

## Validation and reconsideration

Run validation/SPIKE.md. Switch to Go if rollout gates fail and Go passes or maintainers change. Reassess before the LTS support window closes.
