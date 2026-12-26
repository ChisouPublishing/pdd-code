# VALIDATION — what was run / 実行の記録

| Date | Check | Versions | Result |
|---|---|---|---|
| 2026-12-21 | `cd trusted && cargo test` | rustc stable (aarch64-apple-darwin) | 14 tests + 1 compile_fail doctest passed |
| 2026-12-21 | `scripts/check_mirror.py` | Python 3 | 2/2 mirrors equal |
| 2026-12-21 | `scripts/label_report.py` | Python 3 | report generated |
| 2026-12-22 | `cd trusted && cargo test` (after adding region markers and mutant changes) | rustc stable | 14 tests + 1 compile_fail doctest passed; `check_mirror.py` 2/2 |
| 2026-12-22 | `scripts/verify.py` | Verus 0.2026.12.20.7c69201, toolchain 1.100.1-aarch64-apple-darwin, macOS arm64 | **15/15 as expected**: 9 files in `verus/` pass (0.37–0.45 s each), 6 files in `expect-fail/` fail at the intended line (`ch02_caller_no_requires.rs` added later the same day) (`results/expect-fail-output.txt`) |
| 2026-12-22 | `scripts/mutants.py --vacuity` | same | **52/52 as expected**: 24 mutants killed (16 reported at one clause, 8 at two; ch07 M4 and ch12 M1 are caught at a loop invariant or assertion inside the body; `failed_at` in `results/mutants.json`), 2 weak-spec mutants survive, vacuity probes: 24 killed, `verify_password` trusted, `impossible` (ch13) VACUOUS. Total 19.6 s, max 0.45 s per run |
| 2026-12-22 | `scripts/check_all.sh` | same + rustc stable | ALL OK (26.0 s wall clock) |
| 2026-12-22 | `scripts/check_all.sh` on a fresh `git clone` of https://github.com/ChisouPublishing/pdd-code | same + rustc stable | ALL OK (27.7 s wall clock); `results/*.json` differ from the committed ones only in dates and seconds |
| 2026-12-22 | `.github/workflows/pdd-verify.yml` (copy of `ci/pdd-verify.yml`) on GitHub Actions, run 50945658764 | ubuntu-latest; Verus 0.2026.12.20.7c69201 (`verus-…-x86-linux.zip`), toolchain 1.100.1-x86_64-unknown-linux-gnu | both jobs passed (proofs 1 min 17 s, trusted-tests 17 s); same outcomes as macOS for all 15 files and 52 checks, including `failed_at`. Annotation: `actions/checkout@v4` and `upload-artifact@v4` target the deprecated Node.js 20 |
| 2026-12-22 | same, after moving both actions to `@v7` (Node.js 24), run 50946050678 | same | both jobs passed (proofs 1 min 17 s, trusted-tests 14 s), no annotations; 15/15 and 52/52 as expected, outcomes identical to macOS; verify 0.66–0.84 s per file, mutants 38.1 s in total. Results in `results/ci/` |
| 2026-12-26 | `pdd-kit-run/`: PDD Kit 0.0.18, plan and prove stages on a shipping crate | macOS arm64; the kit's own Verus 0.2026.11.29.f823b28, toolchain 1.100.0 | before the fix: `report` 0 verified, 1 error (`src/lib.rs:14`), `cargo test` 6 passed, 1 failed; after: `trust account: justified`, 7 tests passed, kit status `proved`. Two reviewers approved in round 2; two adversaries did not break it in round 1. Ship stage not run. See `pdd-kit-run/README.md` |

## Fix needed on first run

The first Verus run (2026-12-22) rejected `ch08_transfer.rs`, `ch10_order_state.rs`
and `ch11_stock.rs` with "to dereference a mutable reference parameter in a
postcondition, disambiguate by wrapping it in either `old` or `final`". This Verus
release's new mutable-reference support requires `final(x)` for the value at
function exit in `ensures` (see verus-lang/verus `source/docs/migration-mut-ref.md`).
The postconditions now use `final(balances)`, `*final(state)`, `final(o)`, `final(s)`.

## Where mutants fail

Eight mutants are reported at two clauses (both are listed in `failed_at`):
ch08 M1, M2, M3, M4; ch10 M3; ch11 M1; ch12 M1, M3. In each case one of the two
is the targeted clause.

Since 2026-12-22 the Verus files have passed `verify.py` and `mutants.py` with the
versions above; LABELS.md marks them `verified`. Re-run `scripts/check_all.sh`
after any change to `verus/`, `expect-fail/` or `mutants/`.
2026-12-22 以降、Verus のファイルは上のバージョンで verify.py・mutants.py を通った（LABELS.md は verified）。変更したら check_all.sh をやり直す。
