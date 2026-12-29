# ADR 0011 · Go for the Increment A prototype

> Historical recommendation. [ADR 0013](0013-Rust.md) selects Rust for B and subsequent development.

**Implemented on December 29, 2026.** Supersedes the implementation choice in [0001](0001-Runtime.md) for this prototype. Production runtime approval is pending.

## Decision

Use Go for the CLI and the deterministic evaluator. Keep the versioned JSON formats independent of the implementation. The prototype ships unsigned Linux and Windows x64 binaries. Do not introduce a second readiness engine in the dashboard or future service.

## Why change the original preference?

The earlier matrix scored .NET 87, Go 84 and Rust 79 under a C#-experienced team assumption. Under the already documented distribution-sensitive weighting, Go scored 88 and the other two scored 85. The prototype prioritizes trying a local checkout without installing another runtime. That priority is a delivery judgment for A, independent of an eventual customer's policy.

[The spike](../validation/SPIKE.md) found ample Linux timing headroom for all three. The ordinary self-contained .NET probe used 191 files and a 35.9 MB download. That is acceptable for many enterprise distributions. It is a weak reason on its own to abandon C# expertise. Re-evaluate a single-file or AOT sample if target IT teams already standardize on .NET or the maintenance team prefers it.

Rust yielded the smallest native probe and lowest status p95. Compiling this full feature set in Rust would require selecting and maintaining a parsing, schema and templating stack. No Rust engineering effort was measured. Its footprint advantage currently buys little against a sub-5 MB Linux CLI.

Go gave us compiled templates, standard-library process control, no external module dependencies and both target outputs on the same build host. The main costs are explicit state handling, maintaining a narrow schema reader and testing OS-specific teardown. Keep the embedded schema keyword set under conformance tests. Evaluate a maintained schema validator before expanding the formats.

## Consequences and reversal

Keep one evaluator callable from a Go worker or command. Before B, separate the current main package into domain and adapter packages with stable conformance vectors. At M1 run the same CLI behind a thin host adapter. At M3 isolate check execution from credentials. At M4 prefer a Go worker reading a versioned request. An ASP.NET Core service remains possible behind that boundary. A service may persist decisions and serve authorized views without reimplementing freshness.

Reopen after Windows qualification, a deployment size ruling or assignment of a permanent team. If containment, recovery or maintenance gates fail, replay the same fixture, report schema and decision vectors against the replacement. Preserve the original PRD. Private prototype state has no guaranteed migration path. Retain reports and reverify before cutover.
