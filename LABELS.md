# Four-label ledger / 4 ラベル台帳

Labels follow PDD Kit's vocabulary (README of githubnext/pdd-kit):
**Proven** — the proof passed for every input the spec covers, under its stated assumptions.
**Tested** — tests passed for specific examples.
**Trusted** — the proof relies on an assumption it does not check.
**Not applicable** — the property is outside this spec.

`scripts/label_report.py` turns this table into the PR summary (Chapter 16).
Status column: `verified` only after `scripts/verify.py` has passed for that
file (see VALIDATION.md).

| Item | Where | Label | Backed by | Status |
|---|---|---|---|---|
| divide / price_per_item | verus/ch02_divide.rs | Proven | Verus | verified 2026-12-22 |
| abs, shipping_fee, sum | verus/ch07_first_proof.rs | Proven | Verus + mutants M1–M4 | verified 2026-12-22 |
| transfer (6 clauses), complete | verus/ch08_transfer.rs | Proven | Verus + mutants M1–M6 | verified 2026-12-22 |
| login (5 clauses), can_delete, read_profile | verus/ch09_login.rs | Proven | Verus + mutants M1–M6 | verified 2026-12-22 |
| verify_password | verus/ch09_login.rs (`external_body`) | Trusted | trusted/src/password.rs, 2 tests | tested |
| clock (`now`) | trusted/src/clock.rs | Trusted | 3 tests | tested |
| token signing | — (not in the sample) | Not applicable | — | — |
| ship / pay / cancel, order_inv | verus/ch10_order_state.rs | Proven | Verus + mutants M1–M3 | verified 2026-12-22 |
| Typestate: no ship before pay | trusted/src/typestate.rs | Tested | compile_fail doctest | tested |
| Typestate: one order shipped once | trusted/src/typestate.rs | Not applicable | needs ch10 invariant or DB constraint | — |
| reserve / release, stock_inv | verus/ch11_stock.rs | Proven | Verus + mutants M1–M2 | verified 2026-12-22 |
| plain-Rust mirror of reserve | trusted/src/guarded.rs | Proven (same body) | scripts/check_mirror.py | checked |
| Mutex mutual exclusion | trusted/src/guarded.rs | Trusted | concurrency test | tested |
| linearizability of the shared stock | — | Not applicable | out of this book's code | — |
| resolve (never above root), is_allowed, may_switch_user | verus/ch12_sandbox.rs | Proven | Verus + mutants M1–M3 | verified 2026-12-22 |
| OS path → components, symlinks | trusted/src/fs_guard.rs | Trusted | 5 tests | tested |
| run time / performance | — | Not applicable | — | — |
