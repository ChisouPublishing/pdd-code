Ran in the review directory; files under review were untouched (all mutations in `$PDD_WORK`).

**Baseline**
- `pdd-kit tool verus trust --crate .` — exit **0**. Decisive: `src/lib.rs:11 Exec shipping::shipping_fee`; `--- 0 trusted or assumed item(s)`; for `shipping_spots`: 5 tests proven, `refuted exactly_fifty_dollars_pays (Verus rejects it, as it must)`, `refuted one_cent_under_is_free (Verus rejects it, as it must)`; `trust account: justified`.
- `cargo test --no-fail-fast` — exit **0**. Decisive: `tests/shipping.rs`: `2 passed; 0 failed`; `tests/shipping_spots.rs`: `5 passed; 0 failed`.

**Review of claim and contract**
- Code: `if subtotal_cents >= 5000 { 0 } else { 500 }`.
- Contract: `subtotal_cents >= 5000 ==> fee_cents == 0` and `subtotal_cents < 5000 ==> fee_cents == 500`. The clauses partition every `u64`, are non-vacuous and non-contradictory, uniquely determine the fee on every input, and match the owner's intent ($50.00 = 5000 cents; exactly $50.00 free; otherwise $5.00). No precondition, overflow, outside call, or arithmetic.
- Working tree matches committed HEAD (`7fefdf9`); `src/verus_specs.rs` is empty; no `build.rs`, `.cargo`, hidden extra sources, `assume`, `admit`, `external_body`, or ignored code in `src/lib.rs`. The trust checker reports 0 trusted/assumed library items; its only ignored items are test harness/`main` functions, which verified code cannot call.

**Mutations (copies in `$PDD_WORK`, each rejected)**
1. `mut_gt`: body `>= 5000` → `> 5000`. `trust` exit **1**; `cargo test` exit **101** (`spot_exactly_fifty_dollars_is_free ... FAILED`, `4 passed; 1 failed`).
2. `mut_fee`: `500` → `501`. `trust` exit **1** (`error: postcondition not satisfied`); `cargo test` exit **101** (`just_below_the_threshold_pays ... FAILED`; spots `3 passed; 2 failed`).
3. `mut_ge5001`: body `>= 5000` → `>= 5001`. `trust` exit **1**; `cargo test` exit **101** (`spot_exactly_fifty_dollars_is_free ... FAILED`).
4. `mut_assume`: added `assume(false)` in body (code still returns correct values, so tests exit 0). `trust` exit **1**: `ASSUMPTION assume shipping::shipping_fee ... an unproven assumption`.
5. `mut_external`: added `#[verifier::external_body]` (tests exit 0). `trust` exit **1**: `trusted external_body shipping::shipping_fee ... the body is trusted, not verified`.

No counterexample, no contract/intent mismatch, no undetected escape. (Non-claim note: the trust command warns `.github/pdd-kit/trust-gate.mjs` is missing, as the research already states CI gating is unset; this does not affect the proof or contract.)

VERDICT: COULD NOT BREAK IT
