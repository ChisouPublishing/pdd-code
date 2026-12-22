#!/usr/bin/env bash
# Run every check the book relies on. Needs VERUS=/path/to/verus.
set -euo pipefail
cd "$(dirname "$0")/.."
python3 scripts/verify.py --json results/verify.json
python3 scripts/mutants.py --vacuity --json results/mutants.json
python3 scripts/check_mirror.py
(cd trusted && cargo test --quiet)
python3 scripts/label_report.py > results/label_report.md
echo "check_all: ALL OK"
