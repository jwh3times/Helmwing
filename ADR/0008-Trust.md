# ADR 0008 · Trust

Proposed · December 28, 2026

## Context

A committed configuration or agent note can request code execution or expose secrets.

## Decision

Separate planning, local command trust, evidence and publication permissions.

## Alternatives

Trusting the entire repository is convenient but can silently expand privileges. Mandatory containers exclude pilot environments.

## Consequences

Require explicit command review and local consent. Restrict output. A trusted local process can still reach user resources. Disable privileged publication by default.

## Validation and reconsideration

Run AT07 and teardown tests. Block M3 until policy can be enforced outside the agent runtime.
