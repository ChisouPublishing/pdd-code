## Review report

**Commands run (exit code → decisive lines)**

1. `pdd-kit tool verus report --crate .` → **exit 101**
   `error: postcondition not satisfied --> src/lib.rs:14:9` (`subtotal_cents >= 5000 ==> fee_cents == 0` fails at the `if subtotal_cents > 5000` body). `verified=0 errors=1`.

2. `cargo test --no-fail-fast` → **exit 101**
   `tests/shipping.rs`: 2 passed. `tests/shipping_spots.rs`: `test result: FAILED. 4 passed; 1 failed` — `spot_exactly_fifty_dollars_is_free`. Matches the research table ("6 passed, 1 failed").

3. `pdd-kit tool verus trust --crate .` → **exit 1**
   `NOT VERIFIED shipping --lib`, `trust account: 15 problem(s)`. Not justified, as expected while the body is unfixed.

4. Fixed copy (in `$PDD_WORK/fixed`, `>`→`>=`): `pdd-kit tool verus trust --crate .` → **justified**; 5 spots proven, both refute twins "refuted". Confirms the contract is satisfiable and non-contradictory, and that the fix is exactly `>=`.

5. `git show 48f8aa5:src/lib.rs` / `git diff 48f8aa5 HEAD` → body logic unchanged since first commit; `aa361227…` is not local (the research already flags this).

**Findings**

- *Contract.* The two `ensures` clauses are mutually exclusive and jointly exhaustive (`>= 5000` vs `< 5000`), so every `u64` is covered exactly once and pinned to exactly one fee (0 or 500). No vacuous case: for any input exactly one antecedent holds. No contradiction. A wrong answer cannot pass. The `>=` in clause 1 matches the owner's confirmation that exactly $50.00 ships free.
- *Tests.* `pdd_spot` covers both boundaries (4999, 5000, 5001) and both extremes (0, `u64::MAX`); the 5000 spot is the one that separates `>=` from `>`. `pdd_refute` twins cover both wrong directions at the threshold (`5000→500`, `4999→0`) and are correctly refused. No gaps that matter.
- *Plan.* States the entrypoint, scope (the body), no precondition, no side effects/security/failure; the ambiguity over "exactly $50" is settled with owner evidence. Diagram and caption are accurate.
- *Research.* Every observation I can check is true: README text, `>` comparison, tests at 4999/5001, only test files call `shipping_fee`, body unchanged since `48f8aa5`. The report/`cargo test`/trust results reproduce exactly. The mutation and `spec-quality` numbers remain author-only-reported (already flagged in the research); I could not reproduce the mutation score on my copy (the tool's trust check couldn't locate the refute twins on a fixed body), but this is a tooling wrinkle, not a plan defect.

**Diagram/contract trace:** boundary 5000 → diagram "5000 or more? yes → fee 0" and clause 1 `>= 5000 ==> 0` agree (the unfixed body returning 500 is the documented defect). Success 5001 → clause 1 → 0; 4999 → clause 2 → 500.

No defect affects the contract, the tests, or the truth of the plan. Style remarks (optional): none.

VERDICT: APPROVE
