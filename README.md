# Helmwing · Increment E

**Rust CLI 0.5.0-e · December 29, 2026 · local MVP prototype**

Helmwing links one specification to work in several Git repositories. The question in this build is whether a requester who also has approval rights can approve their own transfer. Four local suites pass even when the API permits the forbidden action. The shared check reveals the failure. The report identifies Payments as the owner and shows the correction to make.

**Field rollout paused.** A stale mandatory human response could restore readiness in D. E requires a current review request. Independent reproduction, both native qualifications, unaided handoff and the section 13 field study remain open. The [recorded D decision](validation/decision.json) is historical.

## First run and upgrades

After building, run `py -3 -B tools/install.py "$HOME\Helmwing-Local"` in PowerShell or `python3 -B tools/install.py "$HOME/Helmwing-Local"` on Linux. Choose a private parent directory. The installer copies just the staged native executable into a new directory named by version and build digest, checks the bytes and version, and prints its location. It never changes PATH. Keep the checkout for exercises and documentation. Run the printed executable with `guide` for a read-only walkthrough.

For upgrades, stop writers and privately back up the complete control directory before switching. Build reviewed sources and repeat the install command. Existing directories are preserved. Verify the full digest independently before trusting a build. Keep the previous executable with its matching workspace backup for rollback. See [the upgrade procedure](INCREMENT-E.md) and [independent safety exercise](validation/REPLAY.md).

## Try Increment E

[Register two existing repositories, author a plan and rehearse a shipping mismatch](INCREMENT-E.md). Use a new sibling directory after building. Run `py -3 -B tools/rehearse.py ..\shipping-lab --setup-only` on Windows or `python3 -B tools/rehearse.py ../shipping-lab --setup-only` on Linux. Omit the final flag in a different new directory for a worked example. Both exercises use synthetic local repositories. No real agent is invoked.

## Build and run the demo

A fresh clone contains the source and vendored dependencies. Use an x64 Windows or Linux host with Git on PATH, Python 3.11+, the pinned Rust 1.101.0 toolchain and a system linker. Run the build helper once to stage the native CLI.

~~~sh
git clone https://github.com/jwh3times/Helmwing.git
cd Helmwing
~~~

**Windows PowerShell**

~~~powershell
py -3 -B tools/build.py
py -3 -B demo.py
~~~

**Linux**

~~~sh
python3 -B tools/build.py
python3 -B demo.py
~~~

To inspect the results without executing checks, open [the blocked review](samples/blocked.html) and [the corrected review](samples/ready.html) locally in a browser. The CLI needs Git and each configured check tool. Python runs the fixture.

The demo creates four independent repositories and a control directory under a new temporary path. It authorizes only its own fixture commands. The first blocked result is expected. At the end the command prints the output directory and exits successfully. Specify an unused directory as the final argument to retain a named run. The script refuses an existing destination.

| Open in order | What changed | Expected decision |
|---|---|---|
| [Blocked](samples/blocked.html) | Four local checks, one positive integration control and a simulated UX check pass. Direct self-approval succeeds. | Blocked |
| [Stale](samples/stale.html) | Only the API candidate changed. Its handoff and three checks need attention. | Review required |
| [Ready](samples/ready.html) | The replacement API return is present. The requester gets 403. A separate approver gets 200 then 409 with exactly one event. | Ready for review |
| [Revised](samples/revised.html) | A lead clarifies the manager rule. The plan is reconfirmed and the old receipt is rejected. | Review required |
| [Reverified](samples/reverified.html) | Revised packets, fresh returns and current evidence cover version 2. | Ready for review |
| [Inconclusive](samples/inconclusive.html) | The event collector fails to acknowledge the batch. | Review required |
| [Resumed](samples/resumed.html) | A preauthorized worker reruns only the interrupted check. Both attempts remain in [history](samples/history.json). | Ready for review |

Compare [API packet v1](samples/packet-transfers-api.json), [web packet v1](samples/packet-accounting-web.json) and [API packet v2](samples/packet-v2-transfers-api.json). Each report has a matching v1 JSON export. All contributors and the reviewer in these examples are simulated. No agent runs, network calls, pushes or merges occur in the demo.

## Check a pilot workspace

With the staged executable on PATH, run these commands from the coordination directory. Replace HW-042 with the change ID and use a new filename for the export.

~~~sh
helmwing preflight HW-042 --json
helmwing report HW-042 --json --out ../review.json
helmwing status HW-042 --against ../review.json --json
~~~

[Preflight](samples/preflight.json) checks setup without granting trust or changing history. It can pass with an unconfirmed plan. The last command checks the full report against current inputs and returns the live status code. A current blocked report still exits 1. Stale or edited exports exit 3. Follow the [walkthrough](INCREMENT-D.md) to see both a match and a mismatch.

## Brand kit

Browse the [full Helmwing brand kit](brand/), preview the [visual overview](brand/Helmwing-Overview.png), or read the [12-page brand guide](brand/Helmwing-Brand-Guide.pdf).

[Logos and icons](brand/01-Logo/) · [Design system](brand/02-System/) · [Product mockups](brand/03-Product/) · [Marketing materials](brand/04-Marketing/) · [Brand applications](brand/05-Applications/)

After cloning the repository, open `brand/index.html` in a browser to explore the gallery and interactive mockups offline. No build or server is required.

## Package map

- [Operator guide](OPERATIONS.md) covers manual use, trust, returns, evidence, export and recovery.
- [Increment D](INCREMENT-D.md) covers D01–D03. [Increment C](INCREMENT-C.md) covers C01–C05. [Increment B](INCREMENT-B.md) preserves the earlier handoff design. [Validation record](validation/RESULTS.md) separates test evidence from outstanding qualification.
- [Rust decision](ADR/0013-Rust.md) supersedes the earlier Go recommendation. The [dependency policy](DEPENDENCIES.md) explains the lock, offline source inventory, checks, updates and signature.
- [Product requirements](Helmwing-PRD.md), [MVP specification](MVP-SPEC.md), [backlog](Helmwing-MVP-Backlog.csv), [architecture](ARCHITECTURE.md), [agent contract](AGENT-CONTRACT.md) and [pilot](validation/PILOT.md) preserve the longer-term product plan.

After building, the Linux binary is under `bin/linux-amd64`. The Windows executable is under `bin/windows-amd64`. The older C archive and its test signature apply only to that release. Build E on each target before running the pilot. Use fresh private state for a pilot. The [independent handoff](validation/HANDOFF.md) and [pilot worksheet](validation/pilot-template.csv) are included.

## Build and test from source

With Rust 1.101.0, its native target, a system linker, Git and Python 3.11+, run from the project root. Substitute `python` or `py -3` for `python3` as needed.

~~~sh
python3 -B tools/policy.py
cargo fmt --check
cargo test --frozen
python3 -B tools/build.py
python3 -B -m unittest discover -s tests -v
python3 -B demo.py
~~~

The build helper remaps the absolute checkout path to `/helmwing` in compiler diagnostics. On Linux with MinGW and the Windows GNU Rust target installed, use `python3 -B tools/build.py --windows-gnu` for the cross-build. The default build stages a replacement native executable under `bin`. Cargo reads the included vendor directory. The optional wire format validator requires the Python packages in `tools/requirements.txt`. Install them in a separate environment and run `python3 -B tools/validate.py`. The independent Python reference in `tools/demo.py` is for design comparison. The top-level demo exercises the Rust product.

## Evaluate the prototype on another machine

Run the staged test suite, demo, 16 synthetic cases and performance harness from the project root. The destination must be new and outside the release directory. The command does not install packages or modify an existing checkout.

~~~powershell
py -3 -B tools/qualify.py ..\helmwing-windows-results
~~~

After native qualification, evaluate the two result directories with the approved study records. Running with just the blank templates lists missing evidence and returns 2.

~~~sh
python3 -B tools/pilot.py validation/pilot-template.csv validation/study-template.json
python3 -B tools/pilot.py ../cases.csv ../study.json ../helmwing-linux-results ../helmwing-windows-results
~~~

See [the pilot runbook](validation/PILOT.md) for required evidence and the distinction between automated qualification and a field trial. The [D decision](validation/decision.json) remains on hold.
