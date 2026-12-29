"""D03. Invented host records exercise the parser only. No field data."""

import csv
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from tools.evidence import manifest, version
from tools.trials import CASES


def write(path, value):
    path.write_text(json.dumps(value), encoding="utf-8")


class Evidence(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        root = Path(temp.name)
        self.csv = root / "cases.csv"
        self.study = root / "study.json"
        self.hosts = [root / "Linux", root / "Windows"]
        for host in self.hosts:
            host.mkdir()
            trial = json.loads(Path("validation/trials-linux.json").read_bytes())
            trial["platform"] = host.name
            for case, (_, _, _, _, owner) in zip(trial["cases"], CASES):
                case["observedOwner"] = owner if case["attributed"] else ""
            write(host / "trials.json", trial)
            with (host / "timing.csv").open("w", newline="") as f:
                writer = csv.writer(f)
                writer.writerow(["operation", "sample_0_first", "ms"])
                for op in ["report", "status"]:
                    writer.writerows((op, i, 100 + i) for i in range(31))
            self.seal(host)
        self.flags = {
            k: True for k in json.loads(Path("validation/study-template.json").read_bytes())
        }
        self.flags.update(owner="example", weeks=4, safetyIncident=False, repeatStudy=False)
        write(self.study, self.flags)
        header = Path("validation/pilot-template.csv").read_text().strip()
        with self.csv.open("w", newline="") as f:
            f.write(header + "\n")
            for i in range(15):
                base = i < 5
                first = i in (5, 6)
                reuse = "no" if base or first else "yes"
                csv.writer(f).writerow(
                    [
                        f"T{i}",
                        "AB"[i % 2],
                        f"R{i%3}",
                        "baseline" if base else "pilot",
                        4,
                        2,
                        "m",
                        "20" if first else "",
                        2,
                        12 if base else 9,
                        "no",
                        "no",
                        "no",
                        reuse,
                        reuse,
                        "yes",
                        "none",
                    ]
                )

    def seal(self, host):
        write(
            host / "qualification.json",
            dict(
                os=host.name,
                architecture="AMD64",
                cli=version(),
                sha256=("a" if host.name == "Linux" else "b") * 64,
                statusP95ms=129,
                reportP95ms=129,
                checks={"demo": 0, "scale": 0, "tests": 0, "seeded cases": 0},
                **manifest(host),
            ),
        )

    def assess(self, rc, *hosts):
        p = subprocess.run(
            [sys.executable, "-B", "tools/pilot.py", self.csv, self.study, *hosts],
            capture_output=True,
            timeout=30,
        )
        self.assertEqual(p.returncode, rc, p.stderr + p.stdout)
        self.assertNotIn(str(self.csv.parent), str(p.stderr + p.stdout))
        return json.loads(p.stderr if rc == 3 else p.stdout)

    def test_pair_required_even_with_manual_flags(self):
        self.assertEqual(self.assess(2)["decision"], "hold")
        self.assertEqual(self.assess(2, self.hosts[0])["decision"], "hold")
        self.assess(3, self.hosts[0], self.hosts[0])
        self.assertEqual(self.assess(0, *reversed(self.hosts))["decision"], "advance")
        self.flags["unaidedHandoff"] = False
        write(self.study, self.flags)
        self.assertEqual(self.assess(2, *self.hosts)["decision"], "hold")

    def test_tampered_or_partial_samples(self):
        host = self.hosts[1]
        path = host / "timing.csv"
        rows = path.read_text().splitlines()
        path.write_text("\n".join(rows[:-1]))
        self.assess(3, *self.hosts)
        self.seal(host)
        self.assess(3, *self.hosts)
        for change in ["status,29,130", "status,30,nan", "status,30,-1"]:
            path.write_text("\n".join(rows[:-1] + [change]))
            self.seal(host)
            self.assess(3, *self.hosts)

    def test_invalid_host_provenance(self):
        path = self.hosts[1] / "qualification.json"
        original = json.loads(path.read_bytes())
        for key, value in [
            ("cli", "0.3.0-c"),
            ("architecture", "ARM64"),
            ("statusP95ms", 1),
            ("sourceSha256", "0" * 64),
            ("checks", {"demo": 0}),
            ("os", "Linux"),
        ]:
            write(path, dict(original, **{key: value}))
            self.assess(3, *self.hosts)

    def test_no_detection_credit_for_missing_or_misattributed_evidence(self):
        host = self.hosts[0]
        path = host / "trials.json"
        trial = json.loads(path.read_bytes())
        trial["cases"][8]["attributed"] = True
        trial["attributed"] = 9
        write(path, trial)
        self.seal(host)
        self.assess(3, *self.hosts)
        trial["cases"][8]["attributed"] = False
        trial["attributed"] = 8
        trial["cases"][0]["observedOwner"] = "Wrong"
        write(path, trial)
        self.seal(host)
        self.assess(3, *self.hosts)

    def test_pause_even_if_unsafe_summary_is_false_or_bundle_incomplete(self):
        path = self.hosts[1] / "trials.json"
        trial = json.loads(path.read_bytes())
        trial["cases"][8]["observed"] = "ready-for-review"
        write(path, trial)
        (self.hosts[0] / "qualification.json").unlink()
        self.assertEqual(self.assess(1, *self.hosts)["decision"], "pause")
        self.flags.update(safetyIncident=True, owner="")
        write(self.study, self.flags)
        self.csv.unlink()
        self.assertEqual(self.assess(1)["decision"], "pause")

    def test_invalid_worksheets(self):
        text = self.csv.read_text()
        for altered in [
            text.replace("caseId", "team"),
            text.replace("12,no", "nan,no"),
            text.replace("no,no,no,no,no", "no,no,no,yes,yes"),
            text + text.splitlines()[-1],
        ]:
            self.csv.write_text(altered)
            self.assess(3, *self.hosts)
        self.csv.write_text(text)
        self.study.write_text('{"weeks":0,' + json.dumps(self.flags)[1:])
        self.assess(3, *self.hosts)
