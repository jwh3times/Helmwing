"""Structured check scoped to the two declared roots."""
import json
import os
import runpy
from pathlib import Path

inputs = json.loads(Path(os.environ["HELMWING_INPUTS"]).read_bytes())
def load(alias, source, name):
    return runpy.run_path(str(Path(inputs[alias]["root"]) / source))[name]

fee = load("quote", "quote.py", "fee")
preview = load("cart", "cart.py", "preview")
passed = all(preview(n) == fee(n) == expected
             for n, expected in [(4999, 599), (5000, 0), (5001, 0)])
print(json.dumps(dict(version=1, check="shipping", status="passed" if passed else "failed",
                      code="MATCH" if passed else "MISMATCH",
                      expected="Shipping costs 599 cents below 5000 and zero from 5000.",
                      observed=f"At 5000 cents the cart shows {preview(5000)} and the service charges {fee(5000)}.",
                      action="Review evidence." if passed else "Check the inclusive boundary in the quote service.")))
raise SystemExit(0 if passed else 1)
