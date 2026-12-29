# Increment C · Pilot preparation

**Release candidate for evaluation · 0.3.0-c · December 29, 2026**

The Rust CLI can recover a run, delegate one reviewed execution to an unattended process and remove private diagnostic material. The delivery decision is **hold M1**. The synthetic suite meets its numerical gates on Linux. Native Windows qualification, unaided use and a field pilot remain open.

| Backlog | Delivery | Acceptance evidence |
|---|---|---|
| C01 · R16, R17 | Exclusive lock, generation checks, interrupted-attempt recovery, history, selective retry, staged file publication | Forced termination, simultaneous writer, failed publication, deleted head and damaged state tests |
| C02 · R10, R18 | One-use authorization for an exact selection, structured diagnostics, stable exit codes, operational error precedence | Automation and command drift tests. A later operational error returns 4 while the existing failing assertion remains visible in JSON. |
| C03 · R07, R10, R17 | Packet and report preview, bounded optional captures, opt-in timing, reviewed cleanup and history removal | [History sample](samples/history.json), cleanup changes, interrupted deletion, private text and symlink tests |
| C04 · R01, R15, R16, R18 | Native qualification utility, Windows job supervision, platform CI steps, accessible offline reports and handoff exercise | [Linux record](validation/RESULTS.md). Windows x64 cross-build available. Native Windows and independent handoff pending. |
| C05 · PRD `13 | Predeclared trial cases, controls, baseline worksheet, pilot scorer, explicit decision record | [Synthetic results](validation/trials-linux.json) and [current decision](validation/decision.json). No real participants or baseline measurements have been entered. |

## First run

Extract the complete archive. Run `py -3 -B demo.py` in PowerShell or `python3 -B demo.py` on Linux. The earlier five stages are followed by a simulated missing event acknowledgement. Compare [inconclusive](samples/inconclusive.html) with [resumed](samples/resumed.html). The other checks keep their results. The last two [history](samples/history.json) records show the exact retry. The demo deletes its own three temporary diagnostics after verifying the preview and keeps the review files.

## Design choices and limitations

- **Recovery.** Each write flushes a private temporary file before publication. New generations have a separate checkpoint. Missing sequence numbers, a checkpoint without its generation, or a corrupt latest record prevent an older success from being used. Orphaned attempts are finalized as inconclusive on the next locked open. Cleanup can remove an unpublished temporary file. This protocol assumes an owner-controlled local disk and cooperative writers. It cannot detect someone deliberately deleting both a generation and its checkpoint.
- **Handoff to automation.** An operator previews and authorizes a fixed command selection in the current generation. The grant binds the selection mode, capture choice, confirmed context, effective inputs, tool and arguments. The first recorded attempt advances the generation, consuming the grant. No credentials are supplied. One local principal controls the workspace. This is protection against accidental reuse, without an independent identity boundary.
- **Supervision.** Linux uses a process group, direct-child parent-death signal and an inherited writer lock. The Windows target starts a suspended process, assigns it to a kill-on-close job and resumes its primary thread. Setup failure denies execution. An arbitrary trusted program can still access files and the network. Recovery after OS or power failure requires platform-specific testing.
- **Publication.** Exports use a fully written sibling and a no-replace hard link. The destination filesystem must support hard links. A failure can leave a hidden temporary sibling. Inspect failed destinations before sharing. Private paths, command arguments and raw output stay outside the report. Content screening cannot identify every business secret.
- **Compatibility.** Public wire formats remain v1. Keep a complete backup before trying C in an existing B workspace. C can deserialize the prior ledger shape, but forward-only changes such as grants and checkpoints make mixing versions unsafe. A new pilot directory and fresh verification are recommended. No A migration is provided.

## Release decision

The automated fixture found seven behavioral failures and one missing scope entry. Two other cases lacked current evidence. Neither earned detection credit. An unregistered consumer remained invisible in a separate boundary experiment. The release depends on the completeness of the reviewed workspace and checks. [The pilot protocol](validation/PILOT.md) requires real-world evidence before expansion.
