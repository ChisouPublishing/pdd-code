## Proof report (four labels)

**Not applicable** 4 / **Proven** 8 / **Tested** 1 / **Trusted** 4

- verify: 15 checks, all as expected
- mutants: 52 checks, all as expected

| Item | Label | Backed by |
|---|---|---|
| divide / price_per_item | Proven | Verus |
| abs, shipping_fee, sum | Proven | Verus + mutants M1–M4 |
| transfer (6 clauses), complete | Proven | Verus + mutants M1–M6 |
| login (5 clauses), can_delete, read_profile | Proven | Verus + mutants M1–M6 |
| verify_password | Trusted | trusted/src/password.rs, 2 tests |
| clock (`now`) | Trusted | 3 tests |
| token signing | Not applicable | — |
| ship / pay / cancel, order_inv | Proven | Verus + mutants M1–M3 |
| Typestate: no ship before pay | Tested | compile_fail doctest |
| Typestate: one order shipped once | Not applicable | needs ch10 invariant or DB constraint |
| reserve / release, stock_inv | Proven | Verus + mutants M1–M2 |
| plain-Rust mirror of reserve | Proven (same body) | scripts/check_mirror.py |
| Mutex mutual exclusion | Trusted | concurrency test |
| linearizability of the shared stock | Not applicable | out of this book's code |
| resolve (never above root), is_allowed, may_switch_user | Proven | Verus + mutants M1–M3 |
| OS path → components, symlinks | Trusted | 5 tests |
| run time / performance | Not applicable | — |
