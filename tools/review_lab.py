"""Prepare synthetic HW-042 up to the mandatory review. Never answer it."""
import argparse
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
from demo import Session, configure_output
from fixture.setup import write


def prepare_review(root):
    root = root.resolve()
    if root.is_relative_to(ROOT):
        raise ValueError("Choose an unused directory outside the source tree.")
    session = Session(root, True)
    plan = session.cwd / "plans/HW-042.json"
    data = json.loads(plan.read_bytes())
    link, = [item for item in data["links"] if item["check"] == "ux-review"]
    link["required"] = True
    write(plan, data)
    session.fix()
    session.call("plan", "--confirm")
    session.complete()
    session.verify(rc=2)
    session.status(2)
    return session


if __name__ == "__main__":
    configure_output()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    session = prepare_review(parser.parse_args().destination)
    print("Synthetic checkouts and simulated returns. Mandatory review pending.")
    print("Control directory", session.cwd)
    print("Follow validation/REPLAY.md. No observation has been issued or recorded.")
