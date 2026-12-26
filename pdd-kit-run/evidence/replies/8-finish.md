**Pass.** `shipping_fee` is proven directly in the real code for every possible subtotal, and neither adversary could break it. The kit accepted `proved` at commit `8aea6da`.

```text
subtotal → 5000 cents or more? ─ yes → fee 0
                               └ no  → fee 500
```

An order of exactly $50.00 now ships free, as the README says. The original code charged it $5.00, and the original tests didn't catch that.

## Final checks
I ran these after the last commit, and each exited 0:

| Check | Result |
| --- | --- |
| `pdd-kit tool plan check plans/shipping_fee.md` | Passes |
| `cargo test --no-fail-fast` | 7 passed, 0 failed |
| `pdd-kit tool verus trust --crate . --files src/lib.rs,src/verus_specs.rs` | Justified: the body and 5 tests are proven, and both wrong answers are rejected |

The code hasn't changed since the earlier full mutation run, which caught 6 of 7 altered versions. The seventh didn't compile, so it couldn't be judged. `spec-quality` passed on that run.

## Attack round 1
Both adversaries reran `trust` and the tests on `7fefdf9`, and the kit rejected every altered copy they made. In one copy, OpenAI's model made shipping free at 1234 cents only. All 7 tests still passed, but Verus rejected it because the contract covers every subtotal.

## Limits
- **Scope:** the proof doesn't cover how checkout computes the subtotal or what it does with the fee.
- **What it relies on:** no application code is taken on trust. Like any Verus proof, it still depends on Verus, its solver and the Rust compiler being correct.
- **No CI check:** you asked for the proof only, so a later change could break it without failing a build. The kit's 88% reflects that remaining step.
- **Adversary strength:** one adversary was DeepSeek V4.1 Flash, a smaller model than the V4 Pro run you stopped. The research says so.
- **Mutation results:** only I ran the kit's `mutate` and `spec-quality` tools. The adversaries altered the code by hand instead.
- **Public links:** the plan now points to `dda1f68`. I couldn't check that commit from here, and the links open only after you push it.

The contract, the tests and `README.md` stayed as approved throughout the proof. Everything is committed on local `main`, and I pushed nothing. The guarantees are in `plans/shipping_fee.md`, and the evidence and both verdicts are in `research/shipping_fee.md`.
