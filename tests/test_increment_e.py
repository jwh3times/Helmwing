"""R12–14, R18 / AT04–07. Only disposable synthetic repositories."""
import json
import subprocess
import tempfile
import unittest
from pathlib import Path
from demo import Session, BINARY
from fixture.setup import write


class Adoption(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="Helmwing E ")
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)

    def test_malformed_automation(self):
        for flag in ("--help", "--version"):
            result = subprocess.run([BINARY, "status", "HW-042", "--repo", flag, "--json"],
                                    cwd=self.root, capture_output=True)
            self.assertEqual(result.returncode, 3)
            self.assertEqual(json.loads(result.stderr)["exit"], 3)

    def test_replayed_review(self):
        from tools.review_lab import prepare_review
        s = prepare_review(self.root / "lab")
        s.manual()
        s.status(0)
        answer = s.root / "observation.json"
        original_answer = json.loads(answer.read_bytes())
        args = ("record", "--observation", str(answer))
        s.call(*args)
        write(answer, dict(original_answer, statement="Changed statement"))
        s.call(*args, rc=3)
        legacy = dict(original_answer, version=1)
        del legacy["requestId"]
        write(answer, legacy)
        s.call(*args, rc=3)
        s.status(0)
        write(answer, original_answer)
        workspace = s.cwd / "workspace.json"
        w = json.loads(workspace.read_bytes())
        original = w["checks"][-1]["prompt"]
        w["checks"][-1]["prompt"] = "Did the other approver see both identities?"
        write(workspace, w)
        s.status(2)
        s.call(*args, rc=3)
        s.status(2)
        w["checks"][-1]["prompt"] = original
        write(workspace, w)
        s.call(*args, rc=3)
        s.status(2)
        s.manual()
        s.status(0)
        s.call("request", "--check", "ux-review")
        s.status(2)
        s.call(*args, rc=3)

    def test_authoring_and_instruction_drift(self):
        from tools.rehearse import rehearse
        lab = self.root / "shipping"
        rehearse(lab, setup_only=True)
        def call(*args, rc=0):
            p = subprocess.run([BINARY, *args], cwd=lab/"control", capture_output=True)
            self.assertEqual(p.returncode, rc, p.stderr)
            return p.stdout
        call("repo", "add", "same", lab/"cart", rc=3)
        call("repo", "remove", "cart", rc=3)
        call("change", "issue", "SHIP-1", "Include exact threshold?")
        call("plan", "SHIP-1", "--confirm", rc=3)
        call("change", "resolve", "SHIP-1", "Include exact threshold?", "Include it.", "Published offer.")
        call("plan", "SHIP-1", "--confirm")
        call("packet", "SHIP-1", "--repo", "cart", "--dry-run")
        (lab/"cart/CLAUDE.md").write_text("Different instructions.")
        self.assertFalse(json.loads(call("plan", "SHIP-1", "--json"))["confirmed"])
        call("change", "criterion", "SHIP-1", "AC-02", "Keep the advertised threshold.")
        self.assertGreaterEqual(len(json.loads(call("change", "draft", "SHIP-1", rc=2))["findings"]), 2)
        call("plan", "SHIP-1", "--confirm", rc=3)

    def test_import_cannot_close_question(self):
        s = Session(self.root / "question", True)
        s.call("plan", "--confirm")
        packet = s.packet("shared-contracts")
        file = s.root / "return.json"
        write(file, dict(s.returned(packet), questions=["Include both identities?"]))
        s.call("record", "--from", file)
        s.call("record", "--from", file)
        replacement = s.packet("shared-contracts")
        write(file, s.returned(replacement))
        s.call("record", "--from", file, rc=3)
        s.call("record", "--repo", "shared-contracts", "--head", "HEAD",
               "--notes", "Both identities are mandatory.")
        self.assertEqual(s.plan()["progress"]["T1"]["state"], "returned")

    def test_structured_check_rejects_unrelated_success(self):
        s = Session(self.root / "wire")
        path = s.cwd / "workspace.json"
        config = json.loads(path.read_bytes())
        item = next(x for x in config["checks"] if x["id"] == "deny-self")
        item["args"][-1] = "authorization"
        write(path, config)
        s.call("plan", "--confirm")
        s.verify("--check", "deny-self", rc=4)
        row = next(r for r in s.status(2)["results"] if r["check"] == "deny-self")
        self.assertEqual(row["status"], "inconclusive")
        self.assertIn("INVALID_RESULT", row["observed"])

    def test_redirected_unicode_lab(self):
        import io
        import contextlib
        from unittest.mock import patch
        import demo
        raw = io.BytesIO()
        with io.TextIOWrapper(raw, encoding="cp1252") as output:
            with patch.object(demo, "Session") as session, contextlib.redirect_stdout(output):
                session.return_value.cwd = self.root / "handoff β"
                session.return_value.call.side_effect = InterruptedError
                with self.assertRaises(InterruptedError):
                    demo.demo(self.root)
                output.flush()
                self.assertIn("handoff β".encode("utf8"), raw.getvalue())
