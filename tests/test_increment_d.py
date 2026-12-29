"""D01–D02. Test the staged Rust CLI on disposable local repositories."""

import json
from pathlib import Path
import subprocess
import tempfile
import unittest

from demo import Session, git
from fixture.setup import write


class Readiness(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="HW pilot β ")
        self.addCleanup(temp.cleanup)
        self.s = Session(Path(temp.name) / "lab")
        self.cwd = self.s.cwd
        self.report = self.s.root / "evidence.json"

    def reject(self, code, *args, rc=3):
        p = subprocess.run(self.s.cmd(*args), cwd=self.cwd, capture_output=True, timeout=45)
        self.assertEqual(p.returncode, rc, p.stdout + p.stderr)
        self.assertEqual(json.loads(p.stderr)["code"], code, p.stderr)
        self.assertTrue(json.loads(p.stderr)["nextAction"])
        self.assertFalse(p.stdout)

    def preflight(self, rc=0):
        raw = self.s.call("preflight", "--json", "--non-interactive", rc=rc)
        self.assertNotIn(str(self.s.root), raw)
        self.assertNotIn("trustToken", raw)
        self.assertNotIn("decision", raw)
        return json.loads(raw)

    def files(self):
        return {p: p.read_bytes() for p in self.cwd.rglob("*") if p.is_file()}

    def test_draft_and_private_read_only(self):
        (self.s.root / ".git").mkdir()  # Empty ancestor is not a worktree.
        ws = self.cwd / "workspace.json"
        config = json.loads(ws.read_bytes())
        config["checks"][0]["args"] = ["-c", "raise Exception('PRIVATE_TEST')"]
        write(ws, config)
        before = self.files()
        result = self.preflight()
        self.assertFalse(result["confirmed"])
        self.assertEqual(len(result["repositories"]), 2)
        self.assertNotIn("PRIVATE_TEST", str(result))
        self.assertEqual(before, self.files())
        self.s.call("plan", "--confirm")
        before = self.files()
        self.assertTrue(self.preflight()["confirmed"])
        self.assertEqual(before, self.files())
        self.reject("INVALID_INPUT", "preflight", "--trust", "not-consent")

    def test_setup_and_privacy_findings(self):
        (self.s.api / "new").touch()
        (self.cwd / ".gitignore").write_text("/.local/\n")
        findings = self.preflight(2)["findings"]
        self.assertEqual({r["code"] for r in findings}, {"DIRTY_REPO", "PRIVATE_IGNORE"})
        self.assertTrue(all(r["nextAction"] for r in findings))
        git(self.cwd, "init", "-q", "--template=")
        (self.cwd / ".gitignore").write_text("/.local/\n/exports/\n")
        git(self.cwd, "add", "-f", ".local/bindings.json")
        self.assertIn("PRIVATE_TRACKED", str(self.preflight(2)))

    def test_no_ledger_repair_or_implicit_consent(self):
        self.s.call("plan", "--confirm")
        self.s.complete()
        self.s.call("verify", "--authorize", "--trust", self.s.token())
        before = self.files()
        self.preflight()
        self.assertEqual(before, self.files())
        self.s.call("verify", "--non-interactive", rc=1)
        latest = sorted((self.cwd / ".local/changes/HW-042").glob("*.json"))[-1]
        latest.write_bytes(b"corrupt")
        self.reject("STATE_CORRUPT", "preflight", rc=4)

    def test_current_reports_only(self):
        s = self.s
        s.call("plan", "--confirm")
        s.complete()
        s.verify(rc=1)
        s.save("evidence")
        args = ("--against", str(self.report), "--json")
        self.assertEqual(json.loads(s.call("status", *args, rc=1))["decision"], "blocked")
        s.fix()
        self.reject("EVIDENCE_MISMATCH", "status", *args)
        s.complete()
        s.verify("--retry")
        s.save("current")
        current = s.root / "current.json"
        self.assertEqual(
            json.loads(s.call("status", "--against", str(current), "--json"))["decision"],
            "ready-for-review",
        )
        stale = json.loads(current.read_bytes())
        stale["results"][0]["observed"] = "changed without editing snapshotId"
        write(self.report, stale)
        self.reject("EVIDENCE_MISMATCH", "status", *args)
        s.call("report", "--repo", "transfers-api", "--json", "--out", str(s.root / "subset.json"))
        self.reject("EVIDENCE_MISMATCH", "status", "--against", str(s.root / "subset.json"))
        git(s.api, "commit", "--allow-empty", "-qm", "drift")
        self.reject("EVIDENCE_MISMATCH", "status", "--against", str(current))
        self.assertEqual(s.status(2)["decision"], "review-required")

    def test_revision_and_tool_errors(self):
        self.s.call("plan", "--confirm")
        spec = self.cwd / "HW-042.md"
        original = spec.read_bytes()
        spec.write_bytes(original + b"\nEdited intent\n")
        self.reject("REVISION", "preflight")
        spec.write_bytes(original)
        bindings = self.cwd / ".local/bindings.json"
        config = json.loads(bindings.read_bytes())
        config["tools"][0]["executable"] = str(self.cwd / "missing-tool")
        write(bindings, config)
        self.reject("TOOL_MISSING", "preflight")

    def test_invalid_and_ambiguous_evidence(self):
        self.reject("INVALID_INPUT", "verify", "--against", "file")
        self.reject("INVALID_INPUT", "status", "--against", "file", "--repo", "transfers-api")
        raw = self.s.call("report", "--json")
        for data in [
            "{}",
            raw.replace('"version":1', '"version":9,"version":1'),
            raw.replace('"required":true', '"required":false,"required":true'),
            raw.replace('"time":"', '"time":"invalid'),
        ]:
            self.report.write_text(data, encoding="utf-8")
            self.reject("INVALID_EVIDENCE", "status", "--against", str(self.report))
