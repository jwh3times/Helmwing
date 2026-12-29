# ADR 0014 · Recovery, automation and cleanup

**Implemented in the C prototype · 29 December 2026**

An operator can lose a terminal mid-run. The resulting uncertainty must be visible and a prior success must never be selected over a newer incomplete attempt.

Use exclusive per-change locks, flushed generations and generation checkpoints. Publish Running before launching code. On a later locked open, seal an orphan as RUN_INTERRUPTED. The latest attempt still controls each check. Preserve earlier evidence and allow a retry only through the normal trust path.

Separate plan confirmation, check consent and deletion consent. The operator may authorize one unattended verification. Bind it to the selection and the next generation. The worker cannot grant itself approval with --non-interactive. A changed selection or effective input needs a fresh preview. A trusted operator with full access to the coordination directory remains the trust boundary.

Cleanup previews the exact allowlisted files and current byte digests. A changed inventory invalidates confirmation. Erasing all generations requires explicit history scope. Write a purge marker first, and keep ordinary operations blocked until deletion is complete. Leave the lease file, source, bindings, exports and unrecognized files in place. A corrupt entry requires deliberate recovery outside the automated purge.

The design favors inspectability at pilot scale. Complete generations grow with history. Future retention or compaction must preserve interruption and deletion tests and must have a rollback path. Protect pilot folders with local ACLs and encrypted storage where required. No central audit or multi-user authorization is implied.
