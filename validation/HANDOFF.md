# Unaided team exercise

Give the receiving team a clean checkout at the reviewed revision, this page and an owner-approved local machine. Keep expected answers and the operator's previous transcript away from the reviewer. Obtain consent before timing anyone. Use an unused folder outside the distribution.

## Operator

1. Verify the source revision with the sender and build the staged CLI. Record the OS, Git version, Python version and CLI version. Use the [installation and operating guide](../OPERATIONS.md). Rehearse only on the provided demo checkouts.
2. Create the four-repository lab with `python -B fixture/setup.py lab`. From its control directory run `helmwing preflight HW-042 --json`, resolve findings and inspect the plan. Explain the first task and which tasks can follow it in parallel. Confirm, preview and issue the packets.
3. Give the API and web packets to separate contributors. Use different agent tools or an agent and a human. Do not grant either tool new privileges. Record reviewed returns and verify all automated checks. Export HTML and full JSON with new filenames. Confirm the JSON matches with `helmwing status HW-042 --against FILE --json`.
4. Give that report alone to the reviewer. After the review, apply the fixture correction in the operating guide. Confirm the previous JSON now returns EVIDENCE_MISMATCH and that unrelated evidence remains current. Preview and run only the affected checks.
5. Correct a decision, increment both revision numbers and update the plan's specRevision. Confirm, reject a saved prior return, reissue all handoffs and obtain the revised rule from each contributor independently.
6. Run verification again and interrupt with Ctrl+C while a check is running. Use history and status to explain the difference between an assertion and an interruption. For repeatable forced termination use the automated qualification suite in a separate test directory. Reauthorize only the retry list.
7. Preview cleanup and remove diagnostic files. After the operator approves removal of the synthetic history, preview again with history included and apply the matching token. Check that the earlier report, spec, plan, bindings and Git checkouts survive. Remove the disposable lab separately when authorized.

## Reviewer

Open the first report offline. Without using the terminal, identify the rule, failing component, responsible owner, reason the local checks were insufficient and next action. Use Tab and Enter to reach an input revision. Repeat at 200% browser zoom. Mark any information that would make the report unsuitable to share.

## Observer

Use [reviewer.csv](reviewer.csv). Stop timing when the reviewer gives all five answers or explicitly gives up. Record assistance, errors, elapsed time and accessibility issues. Count an uncoached complete answer within 120 seconds as a success. Record the evidence for Windows and Linux separately. Review the two contributors' corrected answers against the revised rule. Do not mark the handoff complete based on the guided demo.
