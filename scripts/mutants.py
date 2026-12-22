#!/usr/bin/env python3
"""Mutation testing for Verus specs (Chapter 14).

Two kinds of mutants are run on a temporary copy; the original file is
never modified.

1. Manifest mutants (mutants/<file>.json): each plants a bug aimed at one
   ensures clause. "killed" = Verus rejects the mutant (the clause works).
   "survives" = Verus still passes (the clause is missing or too weak).
2. Vacuity probes (--vacuity): insert `proof { assert(false); }` at the top
   of every exec function body. Verus must reject it. If it passes, the
   function's preconditions contradict each other (or the body is not
   checked: #[verifier::external_body] — reported as "trusted").

Usage:
  VERUS=/path/to/verus python3 scripts/mutants.py [mutants/ch08_transfer.json ...]
                                                  [--vacuity] [--json results/mutants.json]
Exit code 0 only if every mutant has its expected outcome.
"""
from __future__ import annotations

import argparse
import datetime as dt
import json
import re
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from verify import ROOT, run_verus, verus_bin  # noqa: E402

FN_RE = re.compile(r"^pub fn (\w+)")


ANSI = re.compile(r"\x1b\[[0-9;]*m")


def first_failure(out: str) -> str:
    """Every Verus error as '<kind> @ <first source line>', joined by ' | '."""
    lines = [ANSI.sub("", l) for l in out.splitlines()]
    found = []
    for i, l in enumerate(lines):
        if l.startswith("error") and "aborting" not in l:
            kind = l.split(":", 1)[-1].strip()
            src = ""
            for m in lines[i + 1:i + 8]:
                mm = re.match(r"^\s*\d+\s*\|\s?[/|]?\s*(.*\S)", m)
                if mm:
                    src = mm.group(1).strip()
                    break
            found.append(f"{kind} @ {src}" if src else kind)
    return " | ".join(found)


def run_on_text(exe: str, text: str, name: str) -> tuple[bool, float, str]:
    with tempfile.TemporaryDirectory() as d:
        p = Path(d) / name
        p.write_text(text)
        passed, secs, out = run_verus(exe, p)
        return passed, secs, first_failure(out)


def manifest_mutants(exe: str, manifest: Path) -> list[dict]:
    m = json.loads(manifest.read_text())
    src_path = ROOT / m["file"]
    src = src_path.read_text()
    out = []
    for mu in m["mutants"]:
        n = src.count(mu["find"])
        if n != 1:
            out.append({**mu, "file": m["file"], "outcome": f"find matched {n} times",
                        "ok": False})
            continue
        passed, secs, why = run_on_text(exe, src.replace(mu["find"], mu["replace"]), src_path.name)
        outcome = "survives" if passed else "killed"
        out.append({"file": m["file"], "id": mu["id"], "target": mu["target"],
                    "expect": mu["expect"], "outcome": outcome, "failed_at": why,
                    "ok": outcome == mu["expect"], "seconds": round(secs, 2)})
    return out


def vacuity_probes(exe: str, src_path: Path) -> list[dict]:
    lines = src_path.read_text().splitlines(keepends=True)
    out = []
    current = None
    external = False
    for i, line in enumerate(lines):
        if line.startswith("#[verifier::external_body]"):
            external = True
        mt = FN_RE.match(line)
        if mt:
            current = mt.group(1)
            continue
        if current and line.rstrip("\n") == "{":
            probed = lines[: i + 1] + ["    proof { assert(false); }\n"] + lines[i + 1:]
            passed, secs, why = run_on_text(exe, "".join(probed), src_path.name)
            if external:
                outcome, ok = ("trusted (body not checked)" if passed else "killed"), True
            else:
                outcome = "VACUOUS (preconditions contradict)" if passed else "killed"
                # ch13_contradiction.rs is the book's deliberate example
                ok = (not passed) or src_path.name == "ch13_contradiction.rs"
            out.append({"file": src_path.relative_to(ROOT).as_posix(), "id": f"V:{current}",
                        "target": f"{current}: preconditions satisfiable",
                        "expect": "killed", "outcome": outcome, "failed_at": why, "ok": ok,
                        "seconds": round(secs, 2)})
            current, external = None, False
    return out


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("manifests", nargs="*")
    ap.add_argument("--vacuity", action="store_true")
    ap.add_argument("--json", default=None)
    args = ap.parse_args()
    exe = verus_bin()

    manifests = [Path(p).resolve() for p in args.manifests] or sorted((ROOT / "mutants").glob("*.json"))
    results: list[dict] = []
    for mf in manifests:
        results += manifest_mutants(exe, mf)
    if args.vacuity:
        for f in sorted((ROOT / "verus").glob("*.rs")):
            results += vacuity_probes(exe, f)

    for r in results:
        print(f"{'OK ' if r['ok'] else 'BAD'} {r['file']:32s} {r['id']:22s} "
              f"expect={r['expect']:8s} got={r['outcome']:30s} {r['target']}")
        if r.get("failed_at"):
            print(f"      failed at: {r['failed_at']}")
    ok_all = all(r["ok"] for r in results)
    if args.json:
        Path(args.json).parent.mkdir(parents=True, exist_ok=True)
        Path(args.json).write_text(json.dumps({
            "date": dt.datetime.now().isoformat(timespec="seconds"),
            "results": results, "all_ok": ok_all}, ensure_ascii=False, indent=2) + "\n")
    print("ALL OK" if ok_all else "SOME MUTANTS DID NOT HAVE THE EXPECTED OUTCOME")
    return 0 if ok_all else 1


if __name__ == "__main__":
    sys.exit(main())
