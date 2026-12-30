"""E.1 · R01, R10, R12, R14, R18 / AT01, AT04, AT07, AT08."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from demo import BINARY, ROOT


class FirstRun(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="HW adoption ")
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)

    def test_guide_is_offline_and_read_only(self):
        p = subprocess.run([BINARY, "guide"], cwd=self.root, capture_output=True,
                           text=True, check=True)
        for step in ("setup", "tool bind", "check add", "change new", "preflight", "--dry-run"):
            self.assertIn(step, p.stdout)
        self.assertEqual(list(self.root.iterdir()), [])

    def test_optimized_shipping_controls(self):
        for repo, before, after in [
            ("cart", "subtotal >= 5000", "subtotal == 5000"),
            ("quote", "subtotal > 5000", "subtotal > 5100"),
        ]:
            with self.subTest(repo=repo):
                file = self.root / (repo + ".py")
                source = (ROOT / "examples/shipping" / file.name).read_text()
                file.write_text(source.replace(before, after))
                p = subprocess.run([sys.executable, "-I", "-B", "-O", file], capture_output=True)
                self.assertEqual(p.returncode, 1)

    def test_optimized_retry(self):
        lab = self.root / "shipping"
        subprocess.run([sys.executable, "-B", "-O", ROOT / "tools/rehearse.py", lab],
                       check=True, timeout=360)
        self.assertEqual(json.loads((lab / "ready.json").read_bytes())["decision"], "ready-for-review")

    def test_side_by_side_install(self):
        cmd = [sys.executable, "-B", ROOT / "tools/install.py", self.root]
        subprocess.run(cmd, check=True)
        exe, = self.root.glob("*/" + BINARY.name)
        self.assertEqual(exe.read_bytes(), BINARY.read_bytes())
        exe.write_bytes(b"preserve")
        self.assertNotEqual(subprocess.run(cmd, capture_output=True).returncode, 0)
        self.assertEqual(exe.read_bytes(), b"preserve")
