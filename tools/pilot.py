"""Evaluate a pilot without treating missing evidence as a successful rollout."""

import csv, json, math, re, sys
from collections import Counter
from pathlib import Path
from statistics import median

if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from tools.evidence import (
    EvidenceError,
    HOSTS,
    ROOT,
    parse,
    read_bytes,
    require,
    table,
    unsafe,
    validate_bundle,
)

TEMPLATES = ROOT / "validation"
COLUMNS = (TEMPLATES / "pilot-template.csv").read_text().strip().split(",")
FIELDS = json.loads((TEMPLATES / "study-template.json").read_bytes())
PAUSE = dict(
    decision="pause",
    nextAction="Stop trials immediately, preserve evidence and investigate with the stop authority.",
)


def code(x):
    require(
        isinstance(x, str) and re.fullmatch("[a-zA-Z0-9_-]{1,40}", x),
        "use short pseudonymous codes",
    )
    return x


def number(value):
    v = float(value)
    require(math.isfinite(v) and v >= 0, "invalid measurement")
    return v


def stat(rows, key):
    nums = [number(r[key]) for r in rows if r[key] != ""]
    if not nums:
        return dict(n=0, median=None)
    require(math.isfinite(median(nums)), "Measurement out of range")
    return dict(n=len(nums), median=median(nums), low=min(nums), high=max(nums))


def score(rows, study, platforms):
    out = {
        "owner": code(study["owner"]),
        "baseline": 0,
        "pilot": 0,
        "decision": "hold",
        "nextAction": "Complete the missing qualification and pilot evidence.",
    }
    if study.get("safetyIncident") is True or any(
        r.get("unsafeReady") == "yes" or r.get("disclosure") == "yes" for r in rows
    ):
        return PAUSE
    require(study.keys() == FIELDS.keys(), "Study fields differ from the template")
    require(
        all(type(study[k]) is bool for k in FIELDS if k not in ("owner", "weeks")),
        "Study attestations must be JSON booleans",
    )
    require(type(study["weeks"]) in (int, float), "Weeks must be numeric")
    found = min((p["detected"] for p in platforms.values()), default=None)
    blocks = max((p["falseBlocks"] for p in platforms.values()), default=None)
    out.update(detected=found, seeded=10, falseBlocks=blocks, controls=5, platforms=platforms)
    seen = set()
    started = set()
    base = []
    pilot = []
    for r in rows:
        require(code(r["caseId"]) not in seen, "duplicate case")
        seen.add(r["caseId"])
        for k in ("team", "reviewer", "complexity", "confounder"):
            code(r[k])
        require(r["phase"] in ("baseline", "pilot"), "unknown phase")
        require(2 <= int(r["repos"]) <= 8 and int(r["criteria"]) > 0, "scope")
        for k in (
            "missed",
            "unsafeReady",
            "disclosure",
            "eligible",
            "voluntaryLeadReuse",
            "agentAssisted",
        ):
            require(r[k] in ("yes", "no"), "use yes or no for " + k)
        require(r["voluntaryLeadReuse"] == "no" or r["eligible"] == "yes", "ineligible repeat")
        for k in ["activeMinutes", "prepMinutes"]:
            number(r[k])
        if r["setupMinutes"] != "":
            number(r["setupMinutes"])
        if r["phase"] == "baseline":
            require(
                not pilot and r["eligible"] == "no",
                "Baselines must precede pilot cases and cannot count as repeat opportunities",
            )
            base.append(r)
        else:
            require(
                r["eligible"] == "no" or r["team"] in started,
                "Repeat opportunity must follow a pilot case for that team",
            )
            started.add(r["team"])
            pilot.append(r)
    teams = {r["team"] for r in pilot}
    reviewers = {r["reviewer"] for r in pilot}
    repeats = {r["team"] for r in pilot if r["voluntaryLeadReuse"] == "yes"}
    signature = lambda r: (r["team"], int(r["repos"]), int(r["criteria"]), r["complexity"])
    baseline_groups = {signature(r) for r in base}
    comparable = baseline_groups == {signature(r) for r in pilot}
    before = stat(base, "activeMinutes")
    after = stat(pilot, "activeMinutes")
    setup = stat(pilot, "setupMinutes")
    reuse_eligible = {r["team"] for r in pilot if r["eligible"] == "yes"}
    improvement = 1 - after["median"] / before["median"] if before["median"] and pilot else None
    require(improvement is None or math.isfinite(improvement), "Review time ratio out of range")
    misses = [sum(r["missed"] == "yes" for r in part) for part in (base, pilot)]
    out.update(
        baseline=len(base),
        pilot=len(pilot),
        teams=len(teams),
        reviewers=len(reviewers),
        activeBaseline=before,
        activePilot=after,
        setup=setup,
        preparation=stat(pilot, "prepMinutes"),
        baselineMisses=misses[0],
        pilotMisses=misses[1],
        eligibleTeams=len(reuse_eligible),
        repeatTeams=len(repeats),
        confounders=dict(Counter(r["confounder"] for r in rows)),
        improvement=improvement,
    )
    required = {
        "five baselines": len(base) >= 5,
        "ten real changes": len(pilot) >= 10,
        "two teams": len(teams) >= 2,
        "three independent reviewers": len(reviewers) >= 3,
        "comparable strata": comparable,
        "nonzero baseline": improvement is not None,
        "setup per team": {r["team"] for r in pilot if r["setupMinutes"] != ""} == teams
        and bool(teams),
        "repeat opportunity per team": reuse_eligible == teams and bool(teams),
        "agent-assisted change": any(r["agentAssisted"] == "yes" for r in pilot),
        "four weeks": number(study["weeks"]) >= 4,
        "decision owner assigned": study["owner"] != "unassigned",
    }
    for key in [
        "baselineBeforeOnboarding",
        "independentReviewers",
        "windowsQualified",
        "linuxQualified",
        "unaidedHandoff",
        "twoToolCorrection",
        "reviewWithinTwoMinutes",
        "authorizedStudy",
    ]:
        required[key] = study.get(key) is True
    for host in HOSTS:
        required[host + " native evidence"] = host in platforms
    out["missing"] = [k for k, met in required.items() if not met]
    if out["missing"]:
        return out
    gates = {
        "detection": found >= 8,
        "validControls": blocks <= 1,
        "reviewImprovement": improvement >= 0.25,
        "noAdditionalMisses": misses[1] <= misses[0],
        "setup": setup["median"] <= 30,
        "reuse": teams == repeats,
        "concreteBenefit": study.get("concreteBenefit") is True,
    }
    out["failed"] = [k for k, v in gates.items() if not v]
    if not repeats or (study.get("repeatStudy") is True and improvement <= 0):
        return dict(
            out,
            decision="stop-or-narrow",
            nextAction="Reassess the use case against the existing checklist and CI.",
        )
    if out["failed"]:
        return dict(
            out,
            decision="revise",
            nextAction="Address the largest missed threshold and repeat once.",
        )
    return dict(
        out,
        decision="advance",
        nextAction="Ask the decision owner to review the evidence before authorizing M1.",
    )


INVALID = (
    OSError,
    KeyError,
    TypeError,
    ValueError,
    AttributeError,
    OverflowError,
    csv.Error,
    RecursionError,
)


def assess(cases_file, study_file, directories):
    # Inspect independent safety sources first. A partial host bundle must not
    # conceal an unsafe result from the other host or from the field.
    errors = []
    trials = []
    try:
        study = parse(read_bytes(study_file))
        if study.get("safetyIncident") is True:
            return PAUSE
    except INVALID:
        errors.append("study JSON")
    try:
        rows = table(read_bytes(cases_file), COLUMNS)
        if any(row[k] == "yes" for row in rows for k in ("unsafeReady", "disclosure")):
            return PAUSE
    except INVALID:
        errors.append("cases CSV")
    for i, directory in enumerate(directories):
        try:
            raw = read_bytes(directory / "trials.json" if directory.is_dir() else directory)
            trial = parse(raw)
            if unsafe(trial):
                return PAUSE
            trials.append((directory, raw, trial))
        except INVALID:
            errors.append(f"trial set {i+1}")
    require(not errors, "Check " + ", ".join(errors))
    platforms = {}
    for directory, raw, trial in trials:
        require(
            directory.is_dir(),
            "Supply native qualification directories, not standalone trial files",
        )
        host, summary = validate_bundle(directory, raw, trial)
        require(host not in platforms, "Duplicate host platform")
        platforms[host] = summary
    require(
        len({v["sha256"] for v in platforms.values()}) == len(platforms),
        "The Windows and Linux builds must be distinct",
    )
    return score(rows, study, dict(sorted(platforms.items())))


if __name__ == "__main__":
    if len(sys.argv) not in (3, 4, 5):
        print("Usage: pilot.py CASES.csv STUDY.json [NATIVE_DIR [NATIVE_DIR]]", file=sys.stderr)
        sys.exit(3)
    try:
        result = assess(Path(sys.argv[1]), Path(sys.argv[2]), list(map(Path, sys.argv[3:])))
    except INVALID as error:
        # Never print raw inputs, user paths or parser exceptions.
        message = (
            str(error)
            if isinstance(error, EvidenceError)
            else "Check the templates and all required measurements"
        )
        print(json.dumps({"error": "INVALID_PILOT_INPUT", "nextAction": message}), file=sys.stderr)
        sys.exit(3)
    print(json.dumps(result, indent=2, allow_nan=False))
    sys.exit(
        {"advance": 0, "pause": 1, "hold": 2, "revise": 2, "stop-or-narrow": 2}[result["decision"]]
    )
