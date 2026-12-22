#!/usr/bin/env python3
"""Print a four-label summary (Markdown) from LABELS.md and results/*.json.

Used as the PR summary in CI (Chapter 16): every merge carries a list of
what is proven, what is tested, and what is trusted.
"""
import json
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
rows = []
for line in (ROOT / "LABELS.md").read_text().splitlines():
    cells = [c.strip() for c in line.strip().strip("|").split("|")]
    if len(cells) == 5 and cells[0] not in ("Item", "---") and not cells[0].startswith("-"):
        rows.append(cells)

count = Counter(r[2].split(" (")[0] for r in rows)
print("## Proof report (four labels)\n")
print(" / ".join(f"**{k}** {v}" for k, v in sorted(count.items())))
print()
for name in ("verify", "mutants"):
    p = ROOT / "results" / f"{name}.json"
    if p.exists():
        d = json.loads(p.read_text())
        bad = [r for r in d["results"] if not r["ok"]]
        print(f"- {name}: {len(d['results'])} checks, "
              f"{'all as expected' if not bad else f'{len(bad)} NOT as expected'}")
    else:
        print(f"- {name}: no results file")
print()
print("| Item | Label | Backed by |\n|---|---|---|")
for item, where, label, backed, _ in rows:
    print(f"| {item} | {label} | {backed} |")
