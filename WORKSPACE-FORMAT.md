# Workspace format v1

E authoring begins with empty repository, check, root and tool arrays. The CLI permits these draft counts during registration. The published execution schemas still require a complete workspace. Use [the registration guide](INCREMENT-E.md) to reach a valid configuration. Keep .local/backups and writer locks private. A backup is taken on replacement. An interrupted multi-file edit can require restoring a consistent pair manually. Inspect and back up before migration.

Use a harnessRevision beginning with result-v1: followed by a nonempty revision to request the strict [structured result](schemas/result.schema.json). Ordinary check revisions retain exit-only behavior. The result-v namespace is reserved.

A workspace is a coordination directory. Keep it separate from all participating repositories. The checked-in manifest describes intent and possible commands. The machine-local profile identifies physical code and consent.

| Path relative to root | Purpose | Sharing |
|---|---|---|
| workspace.json | Stable workspace ID, repositories and proposed checks | Versionable |
| HW-042.md and plans/HW-042.json | Specification and authored plan | Versionable after review |
| .local/bindings.json | Alias to physical checkout, base reference, local executable choices and environment label | Private |
| One-use --trust token | The CLI uses an explicit preview digest. A one-use unattended grant is bound to the next ledger generation. | Private |
| .local/changes/ID/ | Generations, checkpoints, attempts, locks, optional captures and timings | Private |
| exports/ | Explicit packets and reports | Ignored by default, inspect before sharing |

[Manifest](examples/HW-042/workspace.json) and [binding template](examples/HW-042/bindings.example.json) are illustrative. Copy the template to .local/bindings.json only in a separate test workspace. Resolve relative checkout paths from the coordination root, never the current shell directory. Do not expand user-supplied shell syntax.

## Binding procedure

1. Validate 2–8 unique, lowercase aliases. Reject case collisions and unknown or missing bindings. Resolve paths through symlinks and junctions. Require distinct canonical Git worktree roots. Reject nested roots, bare repositories and a coordination directory inside a checkout.
2. Ask installed Git for the top-level root, worktree-specific administrative directory and current object format. Parse machine output using stable porcelain and NUL delimiters. Handle spaces, Unicode, detached heads and multiple worktrees. Use full commit object IDs. Never assume a fixed branch name or a .git directory.
3. Resolve configured base locally to a commit and record it at plan confirmation. The runner checks clean HEAD. C pins each return to the observed candidate. A verify-only candidate must match its clean base. No fetch, pull, checkout, reset or automatic staging. If a base moves, require review and invalidate dependent results. On a local binding change require explicit rebind, re-confirmation and renewed trust.
4. Reject authoritative verification for staged, unstaged, untracked or conflicted content. Refuse unresolved submodule or sparse input ambiguity. Ignored files and system dependencies are outside Git proof. Declare relevant inputs as harness or environment revisions.
5. Snapshot before and after each check. Changing a candidate makes affected records stale. A dirty tree that later returns to clean requires explicit acknowledgment and rerun for any check interrupted by that change. Never promise detection of transient changes between inspections.

## Check definitions

An automated check has a stable ID, input aliases, working directory alias, tool key, argument array, timeout in seconds and harness revision. Resolve the tool key to a privately bound absolute executable. The working directory must be an input. Use one executable plus argument vector. No shell strings, pipeline expansion, automatic package installation, command discovery from prose or PATH lookup in unattended runs.

The runner supplies an input map via a private temporary JSON file pointed to by HELMWING_INPUTS. Keys are the check's declared aliases. Values are objects containing root and commit. Delete the file after use, never print it and exclude it from the portable result. This map limits supplied context, not OS access.

The trust preview shows actual executable, argument boundaries, resolved checkout, input set, harness revision, timeout, environment variable names and whether the runner will execute checked-out code. Bind consent to these fields and executable identity. A change to executable, check command, harness code or working root revokes trust. Separate secrets from argument lists. A new candidate always prompts a review of the code to be run. No implicit execution from a cloned workspace.

Human checks have inputs and an observation prompt only. The plan chooses whether a check is mandatory. Changing a referenced definition invalidates its results. Adding or removing aliases requires a new scope review.

## Local limits

Timeout range 1–3600 seconds. Capture at most 64 KiB per stream in memory and continue draining after the cap. Discard raw streams by default. Capture up to 64 KiB of each completed stream with --capture-logs. Keep diagnostics private and opt in to raw logs explicitly. Limit locking to supported local filesystems. Any unsupported or unreadable input prevents a positive decision.
