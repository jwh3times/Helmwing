# Runtime spike | December 29, 2026

> **Historical evidence from Increment A.** The language recommendation is superseded by ADR 0013. Benchmark tools and raw data remain in the dual-prototype archive.


Historical record. Rust now has a separate complete implementation. See the comparative run for current results. The .NET measurements below are still limited to the small probe.

**Use Go for Increment A. Keep the production decision open.** All three Linux probes cleared the timing budgets. Rust gave the smallest artifact. Go combined a small single binary with a successful cross-build for both target platforms using one standard-library codebase. The .NET team-fit advantage remains relevant. No distribution policy or independent technical sign-off was available.

## First measure the actual product

The compiled Go CLI read eight independent local repositories with 20 criteria and 40 current results. Each required check named all eight revisions. Initial verification used a controlled Python no-op as a successful check. No check time is included. One invocation rebuilt live status and wrote JSON to a captured pipe. The other rendered and flushed the complete HTML report to the pipe. Each includes parent process launch and capture overhead.

| Operation | First observed | Warm median | Warm p95 | PRD budget |
|---|---:|---:|---:|---:|
| status --json | 170.682 ms | 158.815 ms | 222.887 ms | <3,000 ms |
| report --format html | 123.055 ms | 141.428 ms | 191.427 ms | <5,000 ms |

62 product observations · Reproduction script. The installed product binaries are 4,923,552 bytes on Linux x64 and 5,112,320 bytes for the Windows x64 cross-build. They include the schema subset, validation, Git inspection, verification, state and templates. Only Linux execution is measured. The earlier timing thresholds are useful screens. This machine is a container, not a representative enterprise laptop.

## Then isolate the runtime choice

Three independent implementations run the same narrow slice. Each invokes Git eight times, reads the same 40 saved rows for 20 criteria, counts the distinct failed criteria and optionally writes a common HTML fragment. The test driver verifies the failure count and identical report bytes, exercises 1 MiB on each subprocess stream and checks that a missing tool exits unsuccessfully. The worktree path uses spaces and Unicode. One checkout is a detached linked worktree. These probes use fixed synthetic text. They are unsuitable as product report generators.

| Linux x64 probe | Files | Installed bytes | ZIP bytes | Report peak KiB |
|---|---:|---:|---:|---:|
| .NET 10, self-contained | 191 | 82,687,153 | 35,874,183 | 36,440 |
| Go, stripped | 1 | 1,900,704 | 851,510 | 7,936 |
| Rust, optimized and stripped | 1 | 409,568 | 199,050 | 7,936 |

| Probe | First status | Status median | Status p95 | First report | Report median | Report p95 |
|---|---:|---:|---:|---:|---:|---:|
| .NET | 167.773 | 132.599 | 198.927 | 121.812 | 161.019 | 200.662 |
| Go | 43.976 | 24.636 | 35.183 | 27.934 | 31.539 | 52.439 |
| Rust | 33.940 | 20.493 | 29.391 | 19.605 | 26.546 | 59.895 |

Times are milliseconds. Each row uses the first invocation separately, then 30 warm launches with rotating candidate order. The p95 is sorted warm sample 29 of 30. The machine cache was never flushed. First observations cannot establish physical cold start. Peak RSS is one Linux RUSAGE_CHILDREN high-water observation per report in a fresh parent, inclusive of subprocess effects. It cannot isolate the runtime heap. ZIP deflate excludes PDB files. These are ordinary self-contained .NET Release outputs. Single-file, trimming, framework-dependent deployment and Native AOT are unmeasured. Millisecond differences between Go and Rust could change with process scheduling.

186 probe observations · Summary · Harness · Runtime decision

## Reproduce the probes

The run used Debian 13, Linux 6.18.64 x86-64, Intel Xeon Platinum 8573C, about 9.7 GiB visible RAM, an ext4 virtual disk, ordinary UID 1000, Git 2.56.1 and Python 3.12.16. Physical storage and endpoint protection were unknown. Hosted CPU, cache and I/O were uncontrolled. Inputs were generated locally by the included harness. No business source was used. Use a clean output directory and run from the extracted root. Restore may require network access while building the .NET probe. Benchmarking requires no provider account.

~~~sh
mkdir -p build/probes
dotnet publish spike/dot -c Release -r linux-x64 --self-contained true -o build/probes/net
go build -buildvcs=false -trimpath -ldflags="-s -w" -o build/probes/go-probe spike/go.go
rustc --edition=2021 -O -C strip=symbols spike/rust.rs -o build/probes/rust-probe
ulimit -c 0
python3 -B spike/benchmark.py build/probes/net/probe build/probes/go-probe build/probes/rust-probe
~~~

The tested toolchains were .NET SDK 10.0.405 with .NET runtime 10.0.16, Go 1.27.5 and rustc 1.101.0. Run on a copy to retain the published CSV and JSON. For Windows use win-x64 and .exe paths on a native host. Record machine policy and capture Windows process memory separately. The harness does not report it there.

## Qualification boundary

| Gate | Measured here | Still required |
|---|---|---|
| Equivalent slice | Linux timing, bytes, byte parity, process output and missing tool on all three | Windows comparison, true cold launch, clean-machine install, signing policy, endpoint protection |
| Runner safety | Actual Go CLI on Linux passed pre-cancel, Ctrl+C, timeout, non-executable, unexpected exit, output floods and inherited-pipe teardown | Windows job containment and survivor tests. No equivalent full runner was built in .NET or Rust. |
| State safety | Go CLI rejected concurrent confirmation and corrupt latest state. Forced interruption after Running publication removed prior credit. Unit test covers old and new published generations. | Fault injection during rename, missing tail detection, disk-full, power-loss and Windows durability |
| Offline | Linux CLI integration suite passed under a process filter refusing socket and connect system calls | Separate clean Windows and Linux workstation installation and uninstall observations |
| Review | HTML opened offline in Chromium at 320, 520 and 1024 CSS pixels. Revision links received keyboard focus. | Independent two-minute review, actual 200% zoom, screen reader pass and all C gates |

No candidate receives enterprise approval from this experiment. Resolve safety failures before rollout regardless of weighted score. Agree on size limits before making any deployment rejection. Retain these observations as a baseline and record the next reviewer and machine in a separate dated run.
