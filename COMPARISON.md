# Helmwing | Go and Rust at Increment A

> **Historical evidence from Increment A.** The language recommendation is superseded by ADR 0013. Benchmark tools and raw data remain in the dual-prototype archive.


**Decision brief · December 29, 2026 · Linux x64**

**Keep Go as the working baseline for Increment B.** Rust is the stronger choice for a small binary and stricter lifecycle modeling. Go already meets the product's speed targets with fewer dependencies and less implementation code. The strongest reason to switch to Rust would be a team commitment to enforce more workflow transitions at compile time, especially as work packets and supersession arrive. The measured runtime savings alone would not convince me to switch.

The result that most changed the earlier assessment was development speed. After a small source change, typical development builds took **0.70 seconds in Go and 0.77 seconds in Rust**. The much larger difference appeared in optimized builds. The short change experiment also took similarly sized patches. The data do not justify assuming much slower day-to-day feature delivery in Rust.

## What we compared

Both packaged programs independently implement init, plan, verify, status and report. They share authored schemas, deterministic Git fixtures, acceptance checks, visual assets and a test driver. Each has its own Git adapter, plan validation, evidence store, process runner and decision logic. Neither executable delegates decisions to the other. The original Go production source is unchanged.

| Criterion | Go | Rust | Interpretation |
|---|---|---|---|
| Implementation complexity | 1,153 production lines across 9 files | 1,722 across 7 files | Smaller Go implementation. Rust implements more template and process plumbing directly. |
| Domain expressiveness | Structs, booleans and status strings | Enums with variant-specific fields and exhaustive matches | Rust models command kinds and lifecycle phases more precisely. |
| Clean and incremental builds | Release 9.06 s clean, 0.62 s edited | Release 17.39 s clean, 6.42 s edited | Go has the faster release loop. Development rebuilds were close. |
| Dependency count | 0 external Go modules | 6 direct crates on Linux and 28 external packages resolved | Go has less dependency review and offline build work. |
| Test coverage | 12 shared scenarios and 4 unit tests passed. 97.38% of statements | 12 shared scenarios and 4 unit tests passed. 93.28% of lines | Same observed scenario outcomes. Coverage units differ. |
| Invalid-state prevention | All 3 deliberately invalid constructions compiled | All 3 were rejected at compile time | Rust's current types exclude these invalid combinations. Both still need runtime validation. |
| Cancellation and recovery | Passed Linux timeout, interruption, lock and retry cases | Passed the same Linux cases | No observed functional difference. Native Windows testing remains open. |
| Binary size and startup | 4.92 MB and 3.17 ms median | 1.32 MB and 1.80 ms median | Rust has the smaller and faster-starting binary. |
| Ease of a requirement change | 2 files, 8 lines added and 6 removed | 3 files, 8 lines added and 3 removed | Both met the same feature assertions with a small patch. No developer-hours estimate. |

## What a reviewer sees

Run `python -B compare.py` from the extracted root. It creates independent coordination folders and verifies the following outcomes. Each stage matched across every public JSON field after removing only time and snapshotId. The same check IDs, commits, sequence numbers, owners, next actions and blockers came through. The human-readable contents also matched in an offline Chromium comparison after removing those two fields.

| Input | Decision | Why | Go | Rust |
|---|---|---|---|---|
| Initial API and web | Blocked, exit 1 | Direct self-approval succeeds despite the hidden button. Payments owns AC-01. | Review | Review |
| Only the API commit changes | Review required, exit 2 | Three results are stale. The independent web result remains valid. | Review | Review |
| Corrected inputs verified | Ready for review, exit 0 | The requester receives 403. Independent approval emits one event despite retry. | Review | Review |

The portable contract is shared. Private histories, consent tokens and diagnostic previews are implementation-specific. Do not open an existing Go change ledger with Rust or vice versa. A report is a point-in-time verification result. Human merge approval is separate.

## Runtime and distribution

The earlier .NET, Go and Rust experiment used a minimal probe. This comparison runs the complete shipped Go and Rust executables. Eight local repos supply 20 criteria and 40 saved checks, each covering all eight inputs. Both programs re-read Git and render current results. Timed operations exclude fixture setup and execution of the 40 test commands. Startup uses --version. Status captures JSON. Report captures the full HTML stream.

| Operation | Go first | Rust first | Go warm median | Rust warm median | Go warm p95 | Rust warm p95 |
|---|---:|---:|---:|---:|---:|---:|
| Startup | 3.684 | 1.494 | 3.173 | 1.801 | 6.465 | 3.069 |
| Status | 116.585 | 78.792 | 132.475 | 88.084 | 186.828 | 123.486 |
| HTML report | 165.490 | 93.528 | 129.755 | 90.334 | 190.631 | 107.985 |

Times in milliseconds. Each pair alternated launch order on 30 warm trials after the first observation. The p95 is the 29th sorted warm time. No filesystem cache flush was attempted. Both have substantial headroom against 3,000 ms status and 5,000 ms report targets. Rust saved about 63 ms at status p95 and 83 ms at report p95 on this host. Git subprocesses and implementation choices contribute to this difference. It is not a universal language ranking.

| Artifact | Go bytes | Rust bytes |
|---|---:|---:|
| Linux x64 executable | 4,923,552 | 1,324,264 |
| Linux executable alone in a deflated ZIP | 2,013,217 | 578,445 |
| Windows x64 executable | 5,112,320 | 1,864,192 |

The Rust Linux binary is approximately 73% smaller. Go uses CGO_ENABLED=0 and the shipped binary is statically linked. The Rust GNU Linux executable depends on the system loader, glibc and libgcc_s. Both use installed Git and whatever tools the project declares. Both Windows binaries are unsigned cross-builds. Their sizes do not establish Windows compatibility.

## Build feedback

Two runs per compiler and profile used separate empty build caches, rotating compiler order. Dependency source downloads were excluded. The no-op build repeated the identical command. Each of three subsequent edits per run changed the compiled observation string in the evaluator. These medians cover two clean, two no-op and six edited invocations per cell group.

| Profile | Go clean | Rust clean | Go no-op | Rust no-op | Go edit | Rust edit |
|---|---:|---:|---:|---:|---:|---:|
| Release | 9.056 s | 17.390 s | 0.069 s | 0.041 s | 0.622 s | 6.421 s |
| Development | 10.151 s | 9.934 s | 0.081 s | 0.042 s | 0.699 s | 0.769 s |

The Go development profile omits stripping. Cargo development uses its default debug profile. Release uses stripped Go and Cargo release outputs. These are practical workflows with different optimization defaults. The samples are too small to draw conclusions from differences of a few hundredths of a second. Measure larger refactors and full test loops before budgeting developer productivity.

## Where correctness differs

Go's attempt struct permits independently assigning status, reason and end time. The runner controls those assignments. Rust separates Phase::Running from Phase::Finished, which requires both an end timestamp and an Outcome. A separate Evidence enum derives staleness and missing results from current inputs. A human declaration has no executable fields. The runner accepts an automated Check only.

The negative compile exercise injected these constructions into disposable copies of the actual domain code. Both baseline builds succeeded first.

| Construction | Go compiler | Rust compiler |
|---|---|---|
| Running with a completion timestamp | Accepted | Rejected, E0559 |
| Finished with no outcome | Accepted | Rejected, E0063 |
| Unrecognized outcome variant | Accepted as a string | Rejected, E0599 |

None of these invalid examples was executed. A Go compile success here does not mean the running CLI awarded incorrect credit. The three cases were chosen to test the representation. Neither approach proves that a check tested the right business rule or that every input was declared. Both must inspect repo state, enforce consent and fail closed on unreadable evidence.

If Go continues, make lifecycle constructors the only ordinary creation path, validate decoded attempts before evaluation and add negative tests for cross-field combinations. If Rust continues, keep reasons and timestamps validated at the storage boundary and move more of the plan-to-execution transition behind typed APIs.

## Complexity and dependency exposure

The inventory counts formatted nonblank production .go and .rs lines excluding standalone // comments, unit tests, templates, schemas, scripts and generated files. Go uses html/template for the body. Rust constructs the body in report.rs while sharing the CSS and logo. That alone places 158 lines on the Rust side. Lines and files are maintenance indicators, not person-hours.

Rust depends directly on serde, serde_json, regex-lite, sha2, time and Linux libc. Cargo metadata resolves 28 external packages in the pinned graph, including optional resolution entries. The normal and build dependency tree includes 27 external packages. No external Go modules are present. Runtime libraries, Git, the test harness and SDKs are separate from these counts. Cargo.lock and notices are included.

## Safety and behavioral coverage

Both Linux release suites passed with socket and connect calls disabled. The twelve scenarios cover complete verification, selective invalidation, dirty and reverted candidates, changed definitions and environment, swapped checkouts, dependency errors, command consent and replay, output floods, failed launch, timeout, descendant pipe retention, concurrent writers, cancellation, forced interruption, corrupt history, mid-run dirtiness, advisory evidence and multi-criterion failures.

| Drill | Observed in both |
|---|---|
| Ctrl+C during a check | Attempt becomes inconclusive. Retry restores credit only after a fresh pass. |
| Kill writer after Running is published | Next status reports interruption. A retry preserves accepted history. |
| Descendant retains a pipe | Command reports OPEN_PIPE and the test found no live descendant. |
| Lock contention or damaged latest snapshot | Operation fails closed. No fallback to a prior green result. |
| Inputs change while the check runs | Result is inconclusive and cannot regain credit merely by clearing dirtiness. |

The shared suite covered 668 of 686 Go statements and 1,193 of 1,279 Rust executable lines. Coverage used separate instrumented builds and excludes native unit suites. The units, build profiles and instrumentation differ, so percentages are diagnostic within each implementation. The browser check covered 320, 520 and 1024 CSS pixels, offline rendering and keyboard access to a revision link.

Unqualified areas include native Windows behavior, deliberately detached process trees, tamper resistance, power-loss durability, large-scale retention and an unfamiliar reviewer's two-minute usability test. Both tools run trusted checks with local user privileges. Neither provides an execution sandbox.

## Requirement change experiment

In two disposable copies, add `verify --failed-only` to select just the currently failing checks. Require a fresh consent preview, reject combination with --retry or --check and preserve the full verdict. Both patches passed. Initial missing checks were skipped, only deny-self was selected on red, only its sequence advanced, and stale and green checks were skipped. The new flag stays out of both shipped binaries. The Rust help text lives in a separate file, explaining the extra touched file.

This is one narrow selection-rule change. It tells us little about a large schema migration, distributed scheduling or team onboarding. Re-run with the first B work-packet supersession requirement if the permanent team is split on the choice.

## Reproduce and decide

Use the experiment guide for toolchains, raw observations, test logs, compiler probes and command lines. ADR 0012 records the recommended next step. The original spike remains the only .NET evidence. It cannot support a comparison of a complete .NET product with these two CLIs.
