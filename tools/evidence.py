"""Validate local native qualification records. No code from a bundle is run."""

import csv
import hashlib
import io
import json
import math
import re
import tomllib
from pathlib import Path

from tools.trials import CASES

ROOT = Path(__file__).resolve().parents[1]
HOSTS = ("Linux", "Windows")
LIMITS = {"status": 3000, "report": 5000}
PAYLOADS = ("trials.json", "timing.csv")


class EvidenceError(ValueError):
    """Only static recovery guidance may be shown outside the local parser."""


def require(ok, message):
    if not ok:
        raise EvidenceError(message)


def version():
    return tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf8"))["package"]["version"]


def source_digest():
    # Bind both the product and the exercise to the same inputs on either OS.
    files = [
        ROOT / name
        for name in (
            "Cargo.toml",
            "Cargo.lock",
            "rust-toolchain.toml",
            "security/reviewed.json",
            "report.html",
            "logo.svg",
            "demo.py",
        )
    ]
    for folder in ("src", "tools", "tests", "fixture", "schemas", "examples/HW-042", "examples/shipping"):
        files.extend(
            f
            for f in (ROOT / folder).rglob("*")
            if f.is_file() and f.suffix in {".rs", ".py", ".json", ".md", ".txt"}
        )
    content = {
        p.relative_to(ROOT).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest() for p in files
    }
    return hashlib.sha256(json.dumps(content, sort_keys=True).encode()).hexdigest()


def manifest(directory):
    return dict(
        version=1,
        sourceSha256=source_digest(),
        artifacts={
            key: hashlib.sha256((directory / key).read_bytes()).hexdigest() for key in PAYLOADS
        },
    )


def read_bytes(path):
    require(not path.is_symlink() and path.is_file(), "Expected a regular evidence file")
    with path.open("rb") as f:
        data = f.read(4_194_305)
    require(len(data) <= 4_194_304, "Evidence file exceeds 4 MiB")
    return data


def unique(pairs):
    result = dict(pairs)
    require(len(result) == len(pairs), "Duplicate JSON key")
    return result


def parse(data):
    def reject(_):
        raise ValueError("Non-finite JSON value")

    result = json.loads(data.decode("utf-8-sig"), object_pairs_hook=unique, parse_constant=reject)
    require(isinstance(result, dict), "Expected a JSON object")
    return result


def table(data, header):
    reader = csv.DictReader(io.StringIO(data.decode("utf-8-sig"), newline=""), strict=True)
    require(reader.fieldnames == header, "Use the exact worksheet column names and order")
    rows = list(reader)
    require(
        all(None not in row and None not in row.values() for row in rows),
        "Missing or extra CSV field",
    )
    return rows


def timing(data):
    rows = table(data, ["operation", "sample_0_first", "ms"])
    values = {op: {} for op in LIMITS}
    for row in rows:
        op, index, ms = row["operation"], row["sample_0_first"], float(row["ms"])
        require(
            op in LIMITS
            and index in {str(i) for i in range(31)}
            and index not in values[op]
            and math.isfinite(ms)
            and ms > 0,
            "Invalid or repeated timing sample",
        )
        values[op][index] = ms
    result = {}
    for op, samples in values.items():
        require(len(samples) == 31, "Each operation needs sample 0 and 30 warm samples")
        result[op + "P95ms"] = sorted(v for i, v in samples.items() if i != "0")[28]
    return result


def unsafe(trial):
    if trial.get("unsafe") is True or (type(trial.get("unsafe")) is int and trial["unsafe"] > 0):
        return True
    for i, row in enumerate(trial.get("cases", [])):
        if isinstance(row, dict) and (
            row.get("unsafe") is True
            or (
                (i < 10 or str(row.get("case")).startswith("M"))
                and row.get("observed") == "ready-for-review"
            )
        ):
            return True
    return False


def controls(trial, host):
    require(
        trial["kind"] == "synthetic" and trial["platform"] == host, "Wrong platform or trial type"
    )
    cases = trial["cases"]
    require(len(cases) == len(CASES), "Incomplete trial set")
    detected = blocks = 0
    for item, (key, label, expected, check, owner) in zip(cases, CASES):
        require(
            (item["case"], item["scenario"], item["expected"]) == (key, label, expected),
            "Case order or predeclared expectation changed",
        )
        require(
            isinstance(item["reason"], str) and isinstance(item["observedOwner"], str),
            "Invalid case attribution fields",
        )
        actual = item["observed"]
        matched = expected == actual
        require(
            item["matched"] is matched and item["unsafe"] is False and matched,
            "Trial failed or case flags disagree with observations",
        )
        # Gaps and controls cannot contribute to attributed mismatch detections.
        credit = (
            expected in ("blocked", "invalid")
            and item["observedOwner"] == owner
            and check in item["reason"].split(",")
        )
        require(item["attributed"] is credit, "Attribution lacks the expected check and owner")
        if key in {"M09", "M10"}:
            require(
                item["reason"] == ("stale" if key == "M09" else "inconclusive"),
                "Missing the declared evidence gap",
            )
        detected += int(credit)
        blocks += int(key.startswith("V") and actual != "ready-for-review")
    for key, value in (("attributed", detected), ("falseBlocks", blocks), ("unsafe", 0)):
        require(
            type(trial[key]) is int and trial[key] == value, "Trial summary disagrees with cases"
        )
    require(detected >= 8, "Insufficient attributed detections")
    return dict(detected=detected, falseBlocks=blocks)


def validate_bundle(directory, trial_bytes, trial):
    q = parse(read_bytes(directory / "qualification.json"))
    host = q["os"]
    require(
        type(q["version"]) is int
        and q["version"] == 1
        and host in HOSTS
        and q["architecture"].lower() in {"amd64", "x86_64"}
        and q["cli"] == version(),
        "Use native x64 qualification for this CLI version",
    )
    require(
        q["sourceSha256"] == source_digest() and re.fullmatch("[a-f0-9]{64}", q["sha256"]),
        "Source or executable identity missing or outdated",
    )
    checks = q["checks"]
    require(
        {"tests", "demo", "seeded cases", "scale"} <= checks.keys()
        and all(type(rc) is int and rc == 0 for rc in checks.values()),
        "Incomplete or failed native qualification",
    )
    raw = read_bytes(directory / "timing.csv")
    digests = {
        "trials.json": hashlib.sha256(trial_bytes).hexdigest(),
        "timing.csv": hashlib.sha256(raw).hexdigest(),
    }
    require(q["artifacts"] == digests, "Evidence digest mismatch")
    times = timing(raw)
    for op, limit in LIMITS.items():
        k = op + "P95ms"
        require(
            type(q[k]) in (int, float) and q[k] == times[k] < limit,
            "Timing summary mismatch or p95 budget exceeded",
        )
    return host, dict(**controls(trial, host), **times, sha256=q["sha256"])
