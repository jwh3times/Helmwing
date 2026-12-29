# ADR 0002 · Deployment

Proposed · December 28, 2026

## Context

Two to eight local repositories do not justify a distributed service. Core behavior must work offline.

## Decision

Start with one local process and a pure decision library.

## Alternatives

A web-first service simplifies sharing but introduces identity, hosting and source access. A daemon complicates upgrade and cleanup.

## Consequences

Expose application ports and serialized outputs. Avoid IPC, hosted dependencies and background state in M0.

## Validation and reconsideration

Split a worker only when remote scheduling or a privilege boundary requires independent lifecycle. Reuse conformance cases in every deployment.
