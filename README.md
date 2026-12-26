# pdd-code — sample code for *Proof-Driven Development: Proving AI-Written Rust Code with Verus*

[日本語版 README](README.ja.md)

Repository: https://github.com/ChisouPublishing/pdd-code

Shared by the English and Japanese editions of the book. One running
example — a **checkout core** (shipping fee, store-credit transfer, login,
order state machine, stock reservation, an AI agent's file/command
guardrails) — is built up chapter by chapter.

## Layout

| Path | What | Label |
|---|---|---|
| `verus/` | Verus-verified kernels, one file per chapter. Must **pass**. | Proven |
| `expect-fail/` | Deliberately wrong contracts/invariants. Must **fail**. | — |
| `mutants/` | One planted bug per `ensures` clause (expect *killed*), and weak-spec mutants (expect *survives*). | — |
| `trusted/` | Plain-Rust adapters Verus cannot see (clock, password, file system, lock) and the tests that back them. | Trusted + Tested |
| `scripts/` | `verify.py`, `mutants.py` (incl. vacuity probe), `check_mirror.py`, `label_report.py`, `check_all.sh` | |
| `ci/pdd-verify.yml` | GitHub Actions template (Chapter 16); this repository runs a copy in `.github/workflows/` | |
| `pdd-kit-run/` | A real PDD Kit 0.0.18 run, with prompts, replies and tool output (Chapter 17) | |
| `LABELS.md` | Four-label ledger: Proven / Tested / Trusted / Not applicable | |
| `specs/001-checkout-core/` | The feature written in Spec Kit's layout (hand-written) | |
| `plans/`, `research/` | Intent artifact in the spirit of PDD Kit's `plans/__plan__.md` (hand-written) | |
| `docs/adr/` | ADRs of the sample project | |
| `docs/openspec-example/` | An OpenSpec change with a Spec Delta (hand-written) | |
| `VALIDATION.md` | What was run, with which versions, and the results | |

The Spec Kit, OpenSpec and PDD Kit documents here are written **by hand in
each tool's layout** to show how the layers fit (Chapter 3). They are not
tool output.

## Chapter map

| Chapter | Files |
|---|---|
| 1, 3.6 | `trusted/src/shipping.rs` (example tests miss 5000), `expect-fail/ch07_shipping_off_by_one.rs` |
| 2 | `verus/ch02_divide.rs`, `expect-fail/ch02_divide_no_requires.rs` |
| 6, 14 | `verus/ch14_weak_specs.rs`, `mutants/ch14_weak_specs.json` |
| 7 | `verus/ch07_first_proof.rs`, `expect-fail/ch07_*.rs` |
| 8 | `verus/ch08_transfer.rs`, `mutants/ch08_transfer.json` |
| 9 | `verus/ch09_login.rs`, `trusted/src/{password,clock}.rs` |
| 10 | `verus/ch10_order_state.rs`, `trusted/src/typestate.rs` |
| 11 | `verus/ch11_stock.rs`, `trusted/src/guarded.rs` |
| 12 | `verus/ch12_sandbox.rs`, `trusted/src/fs_guard.rs` |
| 13 | `verus/ch13_contradiction.rs`, `expect-fail/ch13_vacuity_probe.rs` |
| 14 | `scripts/mutants.py`, `mutants/*.json` |
| 16 | `ci/pdd-verify.yml`, `scripts/label_report.py` |
| 17 | `pdd-kit-run/` |

## Requirements

- Verus **0.2026.12.20.7c69201** (https://github.com/verus-lang/verus/releases)
  and the Rust toolchain it names in `version.json` (**1.100.1**):
  `rustup toolchain install 1.100.1`
- Python 3.10+ and a stable Rust toolchain for `trusted/`.

## Run

```sh
git clone https://github.com/ChisouPublishing/pdd-code.git
cd pdd-code
export VERUS=/path/to/verus-arm64-macos/verus   # or verus-x86-linux/verus
python3 scripts/verify.py                 # every file has its expected outcome
python3 scripts/mutants.py --vacuity      # mutants killed / weak specs survive
python3 scripts/check_mirror.py           # plain-Rust mirrors equal the proven bodies
(cd trusted && cargo test)                # Trusted assumptions are Tested
scripts/check_all.sh                      # all of the above
```

## PDD Kit

PDD Kit (githubnext/pdd-kit, MIT, research prototype by Microsoft Research and
GitHub Next) is **not required** to run this code, except in `pdd-kit-run/`, the record of a
real run: it uses the Verus version pinned by PDD Kit, and its `trust` check needs
PDD Kit (see `pdd-kit-run/README.md`). The book shows where its
`pdd-plan` / `pdd-prove` / `pdd-ship` skills fit. Do not confuse it with
`itai-gendler/pdd-kit` (Product-Driven Development, `npx pdd-toolkit`), a
different project with the same abbreviation.

## Paths and CI

Paths in the book are written `pdd-code/...`; they are relative to the root of
this repository (`pdd-code/verus/ch08_transfer.rs` is `verus/ch08_transfer.rs`
here). `ci/pdd-verify.yml` is the template shown in Chapter 16; this repository
runs the same file as `.github/workflows/pdd-verify.yml` on every push to `main`
and every pull request (results: `VALIDATION.md`, `results/ci/`).

## License

MIT (see `LICENSE`)
