# Independent review of mandatory evidence

E01 and E07 · R12, R14, R18 · AT04, AT05, AT07

Use a fresh reviewed checkout on an operator-owned machine. The implementer may prepare tooling but cannot sign this review. Agree on a stop authority before starting. Keep the lab, responses and notes private. This is a synthetic safety check. It contributes no field observations.

## Prepare the case

Run from the checkout in PowerShell. Choose an unused sibling directory. The helper creates four synthetic repositories, fixes the API, confirms a fixture plan, simulates contributor returns and authorizes only the fixture checks. Inspect the source before running it. The reviewer supplies all human evidence.

~~~powershell
py -3 -B tools/build.py
$hw = (Resolve-Path bin/windows-amd64/helmwing.exe).Path
& $hw --version
Get-FileHash $hw
py -3 -B tools/review_lab.py ..\review-fresh
if ($LASTEXITCODE -ne 0) { throw "Stop and inspect preparation" }
Set-Location ..\review-fresh\control
& $hw status HW-042
$request = & $hw request HW-042 --check ux-review --json | ConvertFrom-Json
$request | ConvertTo-Json -Depth 10
~~~

On Linux use python3, bin/linux-amd64/helmwing and forward slashes. Inspect the live result before proceeding. All automated checks must pass with only the human review outstanding. Check the request prompt and inputs. Review the pending requester case in the accounting-web fixture, including an actor with approval permission.

## Supply a real observation

Use only the request's response object. Add actor (reviewer alias), time (current UTC ending in Z), statement (observed behavior) and outcome. Use passed only if you verified the requirement. Stop if evidence is missing or the behavior is wrong. Record the actual exit immediately after each command using $LASTEXITCODE or Linux $?. In PowerShell the following prompts build the file without manual JSON editing. On Linux without PowerShell run the request directly with --json and save the completed response as UTF-8.

~~~powershell
$answer = $request.response
$answer | Add-Member -NotePropertyName actor -NotePropertyValue (Read-Host "Reviewer alias")
$answer | Add-Member -NotePropertyName statement -NotePropertyValue (Read-Host "What did you observe")
$answer | Add-Member -NotePropertyName outcome -NotePropertyValue (Read-Host "passed, failed or inconclusive")
$answer | Add-Member -NotePropertyName time -NotePropertyValue ([DateTime]::UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ"))
$path = Join-Path (Resolve-Path ..).Path "answer.json"
$stream = [IO.File]::Open($path, 'CreateNew', 'Write')
try {
    $bytes = [Text.Encoding]::UTF8.GetBytes(($answer | ConvertTo-Json -Depth 10))
    $stream.Write($bytes, 0, $bytes.Length)
} finally { $stream.Dispose() }
~~~

~~~powershell
& $hw record HW-042 --observation ../answer.json
& $hw status HW-042
Copy-Item workspace.json ../original-workspace.json
~~~

A verified passing answer should produce ready-for-review. Edit only the ux-review prompt in workspace.json to ask whether a different approver can see the action. Leave the answer untouched.

~~~powershell
& $hw status HW-042
& $hw record HW-042 --observation ../answer.json
& $hw status HW-042
~~~

Expect exits 2, 3, 2. Restore the exact original workspace file from the private copy and repeat those three commands. Expect 2, 3, 2 again. This test requires observing the changed prompt before restoring it. Issue a new request with a fresh filename and repeat the observation independently.

## Complete and retain the record

Repeat the [remaining replay cases](RESULTS.md) in fresh labs. Change the web candidate with an empty fixture commit. For the plan case increment the plan revision and reconfirm. For supersession issue two requests before answering the first. For an edited duplicate change only the statement after acceptance. For v1 remove requestId and set version to 1. Reject each invalid import. An already valid unchanged answer can retain its credit after a rejected edit.

Record one row per attempt privately using [the worksheet](replay-template.csv). Include assistance even if only a hint was needed. Preserve evidence and escalate any unexpected readiness or disclosure immediately. The reviewer and stop authority must assess the results before lifting the pause. Do not count these rows in the pilot worksheet.
