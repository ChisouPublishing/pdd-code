#!/usr/bin/env python3
"""Verify every Verus file and check the expected outcome.

  verus/*.rs        must PASS
  expect-fail/*.rs  must FAIL (a passing file here is a bug in the book)

Usage:
  VERUS=/path/to/verus python3 scripts/verify.py [FILE ...] [--json results/verify.json]

The Verus binary is taken from $VERUS, else `verus` on PATH.
Exit code 0 only if every file has its expected outcome.
"""
from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def verus_bin() -> str:
    exe = os.environ.get("VERUS") or shutil.which("verus")
    if not exe:
        sys.exit("verus not found: set VERUS=/path/to/verus (see README.md)")
    return exe


def run_verus(exe: str, path: Path, timeout: int = 600) -> tuple[bool, float, str]:
    """Return (passed, seconds, output)."""
    t0 = time.monotonic()
    proc = subprocess.run(
        [exe, "--crate-type=lib", str(path)],
        cwd=ROOT,
        capture_output=True,
        text=True,
        timeout=timeout,
    )
    secs = time.monotonic() - t0
    return proc.returncode == 0, secs, proc.stdout + proc.stderr


def expected(path: Path) -> str:
    return "fail" if path.parent.name == "expect-fail" else "pass"


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("files", nargs="*")
    ap.add_argument("--json", default=None, help="write results to this JSON file")
    args = ap.parse_args()

    exe = verus_bin()
    files = [Path(f).resolve() for f in args.files] or sorted(
        list((ROOT / "verus").glob("*.rs")) + list((ROOT / "expect-fail").glob("*.rs"))
    )
    version = subprocess.run([exe, "--version"], capture_output=True, text=True).stdout.strip()

    results = []
    ok_all = True
    for f in files:
        passed, secs, out = run_verus(exe, f)
        exp = expected(f)
        good = passed == (exp == "pass")
        ok_all &= good
        # keep the summary line ("verification results:: N verified, M errors")
        summary = next((l for l in out.splitlines() if "verification results" in l), "")
        first_error = next((l for l in out.splitlines() if l.startswith("error")), "")
        rel = f.relative_to(ROOT).as_posix()
        print(f"{'OK  ' if good else 'BAD '} {rel:45s} expect={exp:4s} "
              f"got={'pass' if passed else 'fail'} {secs:6.1f}s  {summary.strip()}")
        if not good:
            print(out)
        results.append({
            "file": rel, "expect": exp, "got": "pass" if passed else "fail",
            "ok": good, "seconds": round(secs, 2), "summary": summary.strip(),
            "first_error": first_error.strip(),
        })

    if args.json:
        Path(args.json).parent.mkdir(parents=True, exist_ok=True)
        Path(args.json).write_text(json.dumps({
            "date": dt.datetime.now().isoformat(timespec="seconds"),
            "verus": version, "results": results, "all_ok": ok_all,
        }, ensure_ascii=False, indent=2) + "\n")
    print("ALL OK" if ok_all else "SOME FILES DID NOT HAVE THE EXPECTED OUTCOME")
    return 0 if ok_all else 1


if __name__ == "__main__":
    sys.exit(main())
