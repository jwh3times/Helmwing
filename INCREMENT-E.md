# Increment E · Local adoption

**0.5.0-e is an unsigned evaluation build. Rollout remains paused pending independent safety review.** Keep the D study record intact. The following exercise is synthetic.

## Start with two independent repositories

From a source checkout with the staged executable, use a new sibling directory. Choose one of these exercises.

~~~powershell
py -3 -B tools/rehearse.py ..\shipping-lab --setup-only
py -3 -B tools/rehearse.py ..\shipping-worked
~~~

The first creates a cart and a quote service on independent Git histories plus an unconfirmed plan. The second runs the complete exercise in a different directory. It authorizes only its own fresh fixture commands, records simulated returns and writes blocked and ready reports. On Linux use python3 and forward slashes.

The cart displays free shipping at 5000 cents. The service charges 599 cents at exactly 5000. Each local suite passes. The combined check evaluates 4999, 5000 and 5001 cents and attributes the disagreement to Pricing.

## Register your own disposable clones

For manual setup, start in an empty control directory outside the checkouts. This example assumes sibling quote and cart repositories containing the shipping example files. Use the installed executable on PATH. Skip registration and authoring for the prepared lab.

~~~powershell
helmwing init
helmwing repo add quote ..\quote
helmwing repo add cart ..\cart
helmwing repo list
$python = (Get-Command python.exe).Source
helmwing tool bind python $python
helmwing check add quote quote quote python exit-1 -- -I -B quote.py
helmwing check add cart cart cart python exit-1 -- -I -B cart.py
helmwing check add shipping quote quote,cart python result-v1:shipping-1 -- -I -B verify.py
helmwing doctor
~~~

For interactive registration use `helmwing setup` in a terminal in place of init and the two repo add commands. Review roots before typing save. Tool and check registration remain explicit. On Linux bind the absolute Python interpreter. Use only a trusted interpreter and inspect scripts before granting consent. The runner clears inherited environment variables. Use reviewed wrappers for checks with additional runtime requirements.

`repo show ALIAS` displays private location and revision details. `repo bind ALIAS PATH [BASE]` rebinds a checkout. New registrations pin the current commit unless you supply a base. Use `repo remove ALIAS --dry-run` before removing an unused registration. Existing plans or check references prevent removal. No registration command changes a checkout.

## Author the change

~~~powershell
helmwing change new SHIP-1 Commerce "Align cart and quote fees." "Charge 599 cents below 5000 and zero from 5000."
helmwing change scope SHIP-1 quote change Pricing "Own the shipping rule."
helmwing change task SHIP-1 quote Pricing "Apply the inclusive threshold." AC-01 -
helmwing change task SHIP-1 cart Storefront "Verify the cart preview." AC-01 -
helmwing change exclude SHIP-1 "No currency conversion."
helmwing change instruction SHIP-1 quote AGENTS.md
helmwing change instruction SHIP-1 cart CLAUDE.md
helmwing change draft SHIP-1
~~~

Review each proposed scope and check mapping. The initial draft assigns every repository to change, creates one task per alias and links all automated checks as required to AC-01. Human checks start advisory. Supply actual owners, criteria and prerequisites before confirmation. A dash means no prerequisites. Use comma-separated IDs without spaces. A task owner and repository owner can differ.

Add or update text with `change criterion SHIP-1 AC-02 "..." `, then update the relevant tasks and use `change link SHIP-1 shipping required AC-01,AC-02`. Inspect draft findings and correct missing coverage. Use `change issue SHIP-1 "Question"` and `change resolve SHIP-1 "Question" "Decision" "Reason"` for a reviewed conflict. A material correction requires revised instructions and fresh evidence. Existing complex plans with several tasks per alias may still need manual edits.

## Run the prepared lab

From the lab's control directory, inspect each command separately. Review the selected instruction files locally. Never paste private plan output into an external tool.

~~~powershell
helmwing preflight SHIP-1 --json
helmwing plan SHIP-1
helmwing plan SHIP-1 --confirm
helmwing packet SHIP-1 --repo quote --dry-run
helmwing packet SHIP-1 --repo quote --out ../quote-work.md
helmwing packet SHIP-1 --repo cart --out ../cart-work.md
~~~

For the red demonstration, record both existing candidates as simulated returns. For independent work, follow the contributor instructions below and review actual diffs first.

~~~powershell
helmwing record SHIP-1 --repo quote --head HEAD --contributor "Simulated pricing"
helmwing record SHIP-1 --repo cart --head HEAD --contributor "Simulated cart"
helmwing verify SHIP-1 --dry-run
~~~

Inspect the exact executable, arguments, commits, hashes and working directories. Replace the placeholders below only after review. A verification exit of 1 is expected at the original boundary.

~~~powershell
helmwing verify SHIP-1 --trust REVIEWED_DIGEST
helmwing report SHIP-1 --out ../blocked.html
helmwing report SHIP-1 --json --out ../blocked.json
~~~

In the disposable quote repository, make the threshold inclusive and add a boundary assertion. Review and commit that change locally. The old JSON comparison should exit 3. Only the quote handoff and two affected checks need refreshing.

~~~powershell
helmwing status SHIP-1 --against ../blocked.json
helmwing packet SHIP-1 --repo quote --out ../quote-revised.md
helmwing record SHIP-1 --repo quote --head HEAD --notes "Reviewed inclusive threshold."
helmwing verify SHIP-1 --retry --dry-run
helmwing verify SHIP-1 --retry --trust NEW_REVIEWED_DIGEST
helmwing report SHIP-1 --json --out ../ready.json
helmwing status SHIP-1 --against ../ready.json
~~~

## Independent contributors

Open a Codex CLI session in the quote checkout and a separate Claude Code session in cart, or substitute an engineer. Use only authorized tools and repositories. Review the packet and its permitted disclosure first. Give each contributor their own packet, the agreed scope and the local instruction file. Ask them to restate the rule, identify conflicts, stay in the named checkout, test the boundary and return their candidate, notes and open questions. Keep the control directory and other checkouts outside the tool's scope. No agent is started by Helmwing.

Review each diff. Preview the candidate with `record SHIP-1 --repo quote --head HEAD --dry-run`. The private preview includes a return template. Use an accurate contributor label and notes. File imports use `record SHIP-1 --from FILE`. A blocking question requires local resolution and a reissued packet. If the business rule changes, revise the criterion, inspect and reconfirm the plan, reject the previous return and repeat the handoffs.

For a human check, preview `request SHIP-1 --check NAME --dry-run` and then issue it without the preview flag. Give the reviewer the exact question and revisions. Complete the response object with actor, UTC time, statement and outcome. Import with `record SHIP-1 --observation FILE`. A new request retires previous credit.

## Install, upgrade and remove

Build from the source root using `py -3 -B tools/build.py` or `python3 -B tools/build.py`. Run `tools/package.py` with the same interpreter to create a native ZIP and SHA-256 file under bin. Packaging refuses an existing destination. Keep these unsigned files local. Compare the ZIP digest using Get-FileHash or sha256sum against an independently trusted value. A colocated checksum alone cannot establish authenticity.

Extract to a new user-owned version directory. Run the executable with --version, then add that directory to the current shell PATH if desired. The source-only Python rehearsal tools require the checkout. The CLI needs Git plus the tools you register.

Before switching versions, stop operations and privately back up the entire control directory. Preserve the prior executable. Prefer a fresh control directory. Reconfirm, reissue and reverify. E rejects v1 human imports and withholds legacy observation credit. Do not mix ledger writers. Roll back using the matching pre-upgrade copy. Remove the version directory and its PATH entry to uninstall. Inspect private backups and exports separately. Cleanup does not delete your source repositories.

## Exit gates

E01–E06 cover local engineering. E07 requires independent safety review, two native qualifications on identical current sources, an unaided correction and handoff, manual accessibility and removal checks, and the original PRD section 13 study. Record engineering findings separately from field measurements. An unsigned ZIP, a passing demonstration or a successful preflight cannot authorize M1.
