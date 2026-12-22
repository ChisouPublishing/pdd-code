#!/usr/bin/env python3
"""Check that plain-Rust mirrors of Proven functions match the verified body.

A function proven in verus/*.rs but executed from trusted/ (plain cargo)
is only covered by the proof if the code is the same. This script compares
the body of `reserve` in verus/ch11_stock.rs with the `// mirror: reserve`
block in trusted/src/guarded.rs (whitespace-insensitive).
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAIRS = [
    ("verus/ch11_stock.rs", "reserve", "trusted/src/guarded.rs"),
    ("verus/ch07_first_proof.rs", "shipping_fee", "trusted/src/shipping.rs"),
]


def verus_body(text: str, name: str) -> str:
    m = re.search(rf"^pub fn {name}\(.*?^\{{\n(.*?)^\}}", text, re.S | re.M)
    return m.group(1) if m else ""


def rust_body(text: str, name: str) -> str:
    m = re.search(rf"^pub fn {name}\([^\n]*\{{\n(.*?)^\}}", text, re.S | re.M)
    return m.group(1) if m else ""


def norm(s: str) -> str:
    return re.sub(r"\s+", "", s)


ok = True
for vfile, name, rfile in PAIRS:
    vb = verus_body((ROOT / vfile).read_text(), name)
    rb = rust_body((ROOT / rfile).read_text(), name)
    same = bool(vb) and norm(vb) == norm(rb)
    ok &= same
    print(f"{'OK ' if same else 'BAD'} {name}: {vfile} == {rfile}")
sys.exit(0 if ok else 1)
