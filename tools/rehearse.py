"""Synthetic local exercise. Executes only the newly created example checkouts."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
from demo import BINARY, configure_output
from fixture.setup import git

CHANGE = "SHIP-1"
SOURCE = ROOT / "examples" / "shipping"


def rehearse(root, setup_only=False):
    root = root.resolve()
    if root.is_relative_to(ROOT):
        raise ValueError("Choose a new destination outside the source tree")
    root.mkdir(mode=0o700)
    control = root / "control"
    control.mkdir()
    for alias, files in {"quote": ["quote.py", "verify.py", "AGENTS.md"],
                         "cart": ["cart.py", "CLAUDE.md"]}.items():
        repo = root / alias
        repo.mkdir()
        git(repo, "init", "-q", "--template=", "-b", "main")
        for filename in files:
            shutil.copyfile(SOURCE / filename, repo / filename)
        git(repo, "add", ".")
        git(repo, "commit", "-qm", "Existing local behavior")
        git(repo, "tag", "baseline")

    def cli(*args, rc=0):
        p = subprocess.run([BINARY, *args], cwd=control, stdin=subprocess.DEVNULL,
                           capture_output=True, encoding="utf8", timeout=180)
        if p.returncode != rc:
            raise RuntimeError(f"{args[0]} expected {rc}, got {p.returncode} {p.stderr} {p.stdout}")
        return p.stdout

    cli("init")
    for alias in ("quote", "cart"):
        cli("repo", "add", alias, root / alias)
    cli("tool", "bind", "python", sys.executable)
    for alias in ("quote", "cart"):
        cli("check", "add", alias, alias, alias, "python", "exit-1", "--",
            "-I", "-B", alias + ".py")
    cli("check", "add", "shipping", "quote", "quote,cart", "python",
        "result-v1:shipping-1", "--", "-I", "-B", "verify.py")
    cli("doctor")
    cli("change", "new", CHANGE, "Commerce", "Align cart and quote shipping fees.",
        "Charge 599 cents below 5000 cents and zero at or above it.")
    for alias, owner, file in [("quote", "Pricing", "AGENTS.md"), ("cart", "Storefront", "CLAUDE.md")]:
        cli("change", "task", CHANGE, alias, owner, f"Check {alias} shipping at the threshold.", "AC-01", "-")
        cli("change", "scope", CHANGE, alias, "change", owner, "Own the shipping fee rule.")
        cli("change", "instruction", CHANGE, alias, file)
    cli("change", "draft", CHANGE)
    cli("preflight", CHANGE)
    print("Synthetic control directory", control, flush=True)
    if setup_only:
        return

    def verify(rc, *selection):
        preview = json.loads(cli("verify", CHANGE, *selection, "--dry-run", "--json"))
        result = json.loads(cli("verify", CHANGE, *selection, "--trust", preview["trustToken"], "--json", rc=rc))
        return result

    def handoff(alias, suffix):
        cli("packet", CHANGE, "--repo", alias, "--out", root / (alias + suffix + ".md"))
        cli("record", CHANGE, "--repo", alias, "--head", "HEAD", "--contributor", "Simulated contributor")

    cli("plan", CHANGE, "--confirm")
    for alias in ("quote", "cart"):
        handoff(alias, "-initial")
    failed = verify(1)
    if [(r["check"], r["status"]) for r in failed["results"]] != [
            ("cart", "passed"), ("quote", "passed"), ("shipping", "failed")]:
        raise RuntimeError("Expected only the cross-repository check to fail")
    cli("report", CHANGE, "--out", root / "blocked.html")
    cli("report", CHANGE, "--json", "--out", root / "blocked.json")
    source = root / "quote" / "quote.py"
    source.write_bytes(source.read_bytes().replace(b"> 5000", b">= 5000"))
    git(source.parent, "commit", "-qam", "Include exact free shipping boundary")
    stale = json.loads(cli("status", CHANGE, "--json", rc=2))
    if [r["check"] for r in stale["results"] if r["status"] == "stale"] != ["quote", "shipping"]:
        raise RuntimeError("Expected quote and shipping evidence to become stale")
    cli("status", CHANGE, "--against", root / "blocked.json", rc=3)
    handoff("quote", "-fixed")
    if verify(0, "--retry")["decision"] != "ready-for-review":
        raise RuntimeError("Expected readiness after selective retry")
    cli("report", CHANGE, "--out", root / "ready.html")
    cli("report", CHANGE, "--json", "--out", root / "ready.json")
    cli("status", CHANGE, "--against", root / "ready.json")
    print("Synthetic shipping rehearsal passed. No field evidence collected.")


if __name__ == "__main__":
    configure_output()
    parser = argparse.ArgumentParser()
    parser.add_argument("destination", type=Path)
    parser.add_argument("--setup-only", action="store_true")
    args = parser.parse_args()
    rehearse(args.destination, args.setup_only)
