# Increment E · Local engineering evidence

**Pause field rollout. Hold M1.** During the D review, replaying a stale mandatory observation after changing its prompt restored readiness. The engineering reproduction used disposable checkouts. No real participant was involved. Preserve [the D decision](decision.json) as the earlier study record. See [ADR 0015](../ADR/0015-Current-evidence.md) and [the pilot runbook](PILOT.md) for the E safety boundary.

## E.1 engineering rerun at 81fe865

The CLI still reports 0.5.0-e. Use the executable checksum to distinguish builds. The Windows x64 host (Python 3.14.5, Git 2.56.1) and network-disabled Linux x64 Bookworm container (Python 3.11.2, Git 2.39.5) used Rust 1.101.0 and identical qualification inputs. Both passed dependency policy, the frozen build, eight Rust tests, the demo and all 16 expected synthetic outcomes. Windows passed 53 Python tests and skipped three Unix cases. Linux passed all 56. Formatting and contract checks passed on Windows.

| Host | Status warm p95 | HTML warm p95 |
|---|---:|---:|
| Windows | 1254.746 ms | 1221.712 ms |
| Linux container | 60.400 ms | 69.248 ms |

Each host credited eight of ten mismatches with zero false blocks among five valid controls. Stale and inconclusive cases withheld readiness. The undeclared consumer in X01 remained invisible. The combined scorer returned hold with zero baselines and zero pilot changes. Both runs used the same development machine.

Before correction, optimized Python skipped both local shipping assertions and the retry invocation. The new regression checks caught these failures. The corrected rehearsal includes the cart's upper boundary and runs the retry under optimization. The unsigned Windows ZIP matched its checksum and the extracted guide ran. A separate disposable exercise used only instruction snapshots from two local projects. Breaking a reference in one snapshot blocked that repository and the combined check while the other retained credit. Correcting the reference and retrying restored readiness.

The [review lab](REPLAY.md) reached review-required with six automated passes and no human response. This leaves the independent decision open. The [dogfooding plan](DOGFOOD.md) remains gated on clearance and consent. No project material was sent to another tool provider in this exercise.

## Independent clearance still required

On a fresh operator-owned workspace, require the human observation and complete all other work. Issue and answer it. Save the response privately, change only the prompt, inspect live status, then try to reuse the response. Confirm that readiness stays withheld. Restore the original prompt and attempt the import again after the observed change. Require a fresh issued request. Repeat with changed commits, a revised plan, a replaced request, an edited answer and a v1 observation. Record host, version, input change, resulting decision, exit and any assistance. Preserve private evidence with the stop authority. No automated run counts as an independent sign-off.

## Local checks

Windows x64, Python 3.14.10, Git 2.56.1 for Windows and Rust 1.101.0 MSVC. The staged CLI reports 0.5.0-e. Eight Rust tests, frozen build, formatting, policy, fresh vendor comparison, Cargo Audit and Cargo Deny passed. Contract validation covered ten schemas, five negative controls, 27 backlog records and the existing report and packet samples. The unsigned ZIP extracted successfully and the packaged executable matched the live shipping evidence.

In a separate synthetic two-repository lab the cart and quote suites passed. The combined check observed 0 and 599 cents respectively at the 5000-cent threshold. A revised quote candidate invalidated the quote and combined checks. The unaffected cart retained credit. Reissue and selective retry restored readiness. Both generated reports passed five offline viewport and zoom configurations each in headless Edge. Interactive registration recorded both private bindings. Human review and unaided accessibility testing remain open.

An initial native qualification stopped at the Unicode demo path because redirected Python output used a legacy Windows code page. A regression reproduced the failure. The demo and qualification tools now select UTF-8 for redirected output. Keep the failed attempt separate from later runs.

## Fresh Windows qualification at 2314f8c

The complete rerun passed. Of 52 Python tests, 49 passed and three Linux or Unix cases were skipped (descendant pipes, signals and symlink cleanup). The Unicode-directory demonstration passed. All 16 synthetic outcomes matched. Eight of ten seeded mismatches earned attribution, zero of five valid controls were blocked and no seeded unsafe readiness occurred. Stale and unavailable evidence received zero detection credit. X01 remains a known undeclared-consumer blind spot. A separate offline Edge 159 run passed 35 layout and keyboard checks on seven newly generated transfer reports.

| Operation | Warm median | Warm p95 | Target |
|---|---:|---:|---:|
| Status | 972.555 ms | 1140.549 ms | Under 3000 ms |
| HTML report | 975.462 ms | 1152.518 ms | Under 5000 ms |

Each operation used 30 warm samples after a cold run with eight repositories, 20 criteria and 40 checks. These measurements describe this Windows development host only.

## Linux qualification and combined decision

An archive of 1285e99 ran in a network-disabled Debian Bookworm x64 container on the same Windows development machine. The source digest matched the Windows bundle. Rust 1.101.0, Git 2.39.5 and Python 3.11.2 passed dependency policy, eight Rust tests, the frozen build, all 52 Python tests, the Unicode demo, all 16 synthetic outcomes and the same scale exercise.

| Operation | Warm median | Warm p95 | Target |
|---|---:|---:|---:|
| Status | 83.036 ms | 106.642 ms | Under 3000 ms |
| HTML report | 82.648 ms | 109.073 ms | Under 5000 ms |

The scorer accepted both private bundles and returned hold (exit 2) with the unchanged blank study templates. Both runs credited the same eight mismatches and blocked zero valid controls. X01 still produced ready-for-review with an omitted consumer. These runs cover one set of scenarios. Independent host and accessibility reviews, an unaided handoff and removal, a real two-tool correction and field validation remain open. Zero real cases were enrolled.

## Windows package and replay exercise

The Windows ZIP matched its checksum and the extracted executable matched the staged binary. In a fresh four-repository HW-042 fixture with mandatory human evidence, an identical response was idempotent. Edited and v1 replacements failed with exit 3 while the original valid answer retained credit. Changing the prompt, restoring it after status observed the change, replacing a request, changing the web commit and revising the plan each prevented reuse (record exit 3, status exit 2). Fresh responses restored readiness after the prompt and request exercises.

The automated exercise previewed and applied history cleanup on that fixture, checked status exit 3 and removed the temporary installation. The spec, plan, workspace configuration, bindings, exported reports and repository Python sources retained their original bytes across cleanup. This was an engineering check only. The independent clearance above remains mandatory.

## Synthetic SHIP-1 review

Claude Code reviewed only the synthetic cart packet, cart instructions and sample code statically. It identified missing coverage at 5001 cents and the reliance on Python assertions that optimization can disable. A separate local check called both cart and quote at 4999, 5000 and 5001 cents and compared the outputs explicitly. Both returned 599, 0 and 0 cents. This exercise did not involve a second-tool correction or an independent human reviewer.

---

# Increment D validation · December 29, 2026

**Hold M1.** The [decision record](decision.json) uses the blank field templates and one [Linux automation run](D-linux/qualification.json). It records zero enrolled teams, zero baselines and zero real pilot changes. Independent handoff, native Windows evidence from the pilot environment, operator reviews and PRD §13 outcomes remain outstanding.

The local host ran Debian 13 x64, AMD EPYC 9V74 with nine visible CPUs, Git 2.56.1, Python 3.12.16 and Rust 1.101.0. The staged CLI identified itself as 0.4.0-d. Timings apply to this container. The Windows x64 GNU cross-build completed. It was not executed in this Linux run.

| Exercise | Observed result |
|---|---|
| Offline build and dependency checks | Frozen build, format check, policy inventory and six Rust unit tests passed. External crate versions are unchanged. |
| Native regression suite | All 46 Python tests passed. The CLI cases include competing writers, a corrupt ledger, draft inspection, stale reports, duplicate JSON keys and consent preservation. Study tests use synthetic records. |
| Four-repository demo | Clean draft preflight, matching blocked report, rejection after an API change and a matching final report after retry. |
| [Seeded controls](D-linux/trials.json) | Eight of ten attributed, zero unsafe ready outcomes, zero of five valid controls blocked. Stale and inconclusive evidence received no detection credit. X01 still demonstrates the risk of an unregistered consumer. |
| [Performance](D-linux/timing.csv) | Warm p95 of 143.340 ms for status and 260.646 ms for HTML report. Each operation used 30 warm samples after one cold sample on eight repositories, 20 criteria and 40 checks. |
| [Offline report layout](D-linux/layout.txt) | 35 checks passed in Chromium 151.0.7922.34 across seven reports and five viewport and zoom settings. Human keyboard and zoom observations remain open. |
| Contracts and docs | Eight schemas, five negative controls, seven paired report samples, eight packets, history, draft preflight, local links and 20 backlog items passed validation. |

The initial optional layout step could not launch the system Chromium wrapper because its browser executable was missing. The full native qualification ran again in a fresh directory. The layout test ran separately with Chrome Headless Shell. The older C measurements below belong to the previous build.

---

# Increment C validation · December 29, 2026

Local Linux x64 on Debian with Rust 1.101.0, Git 2.56.1 and Python 3.12.16. The supplied Windows GNU target is cross-compiled. Neither a Windows run nor a hosted CI run is included in these results.

| Check | Result |
|---|---|
| cargo fmt --check and cargo test --frozen | Formatting clean. Six Rust tests passed including injected failure after syncing a generation and before publication. |
| Python unittest discovery | 34 passed. Twelve A cases, nine B cases, eight C cases, three pilot scoring tests and two dependency-policy tests. [Test record](tests.txt) |
| Guided demo with socket and connect denied | Blocked → review required → ready for review → reconfirmation required → review required → ready for review. Obsolete return rejected. Simulated collector timeout followed by a one-check authorized retry and verified diagnostic cleanup. |
| Product exports | Seven HTML and JSON pairs, eight issued packets, a return and a human observation. JSON Schema validation uses jsonschema 4.26.0. |
| Chromium offline layout | All seven reports fit 320, 520 and 1024 pixel viewports plus 768 and 1280 with 200% CSS zoom. All 13 links on each page received keyboard focus and Enter reached the final revision anchor. Status words convey outcomes independently of color. [Layout runs](layout-linux.txt). Independent browser zoom and usability review remain open. |
| Dependency inventory | Six direct declarations. 28 external lockfile packages. All files matched independent Cargo vendoring from the local registry cache. The generated SBOM passed the CycloneDX 1.6 JSON schema validator. |
| RustSec | cargo-audit 0.23.0 scanned 29 packages including Helmwing against 1,698 advisories. Exit 0 with warnings denied using a downloaded advisory snapshot. |
| License, bans and sources | cargo-deny 0.22.3 passed these three checks offline. Its online advisory check is configured in CI. |
| [Registry review](../security/registry-review.tsv) | 28 of 28 locked versions present, matching checksums and no yanks. No direct package crossed the age threshold. This is a point-in-time signal. |
| Packaging | Linux x64 and Windows x64 binaries, offline source tree, signed checksums and local build declaration. The signing key was generated for this prototype only. |

The RustSec main-branch archive used for the offline scan had SHA-256 `73dcbb2bb6f2451e96ac7b25cf5f41d5378e7d631a5ca5c4789a2d6402b6c183`. The scan used `cargo audit --no-fetch --db PATH_TO_SNAPSHOT --deny warnings`. Future runs should refresh the advisory database. No static scan guarantees ongoing support or absence of vulnerabilities.

## Timing and compatibility

The Linux run used an Intel Xeon Platinum 8573C environment with nine visible CPUs. Treat the figures as evidence for this container. Repeat on a representative developer machine before qualification. [Raw timings](performance-linux.csv) include the first sample followed by 30 warm samples for each operation. The test uses eight local checkouts, 20 criteria and 40 current checks. Each measurement includes process launch and live Git inspection. Initial setup and check execution are excluded. P95 is warm rank 29 of 30.

| Operation | First | Median | p95 | Target |
|---|---:|---:|---:|---:|
| status --json | 144.327 ms | 105.140 ms | 165.296 ms | <3,000 ms |
| report HTML | 123.619 ms | 98.864 ms | 147.207 ms | <5,000 ms |

Both repository fixtures ran on Linux, including paths with spaces and Unicode, detached commits, worktrees, missing roots and duplicate roots. Tests covered cancellation, killed writer, missing publication, changed command, competing access, replay, secret output, hostile markup and changed cleanup inventories. [The seeded matrix](trials-linux.json) attributed eight of ten mismatches, withheld two without attribution and accepted five valid controls. X01 demonstrates the limit of an unregistered consumer.

## Open evidence

There was no native Windows machine in this build session. The Windows CLI is a GNU cross-build. The native CI job and qualification utility are supplied for subsequent execution. CSS zoom emulation and keyboard automation cannot replace an independent reviewer. The two-tool test, unaided team handoff, reviewer timing, representative laptop results and live pilot have no measured data. The [decision record](decision.json) keeps expansion on hold.

For a control run from the package root use Python 3.11+ and Git. Supply an unused destination outside the extracted tree. This runs the packaged CLI, tests, demo, seeded trials and timing harness. Disconnect networking separately for an offline qualification. The utility records the machine, executable hash, stage exits and p95 values. It only automates the synthetic stages.

~~~powershell
py -3 -B tools/qualify.py ..\helmwing-windows-results
~~~

~~~sh
python3 -B tools/qualify.py ../helmwing-linux-results
~~~

For the optional layout checks install Python Playwright and provide the path to an installed Chromium browser with --chromium. The separate layout script accepts --container for an isolated test container without a browser sandbox. Native users should keep browser sandboxing enabled.

A second invocation of the [qualification utility](../tools/qualify.py) with sockets and connect calls denied ran the 34 tests, demo, trial matrix and scale harness together. Its [summary](qualification-linux.json) and [raw measurements](repeat-linux.csv) show warm p95 of 112.985 ms for status and 114.629 ms for report. These are separate runs. Neither set of timings replaces a native pilot measurement.
