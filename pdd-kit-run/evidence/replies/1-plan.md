The plan for `shipping_fee` is written, but it is still a draft: Verus, the tool that checks Rust code against its contract, rejects the current code. An order of exactly $50.00 is charged $5.00, while the README says "$50.00 or more" ships free.

```text
Subtotal   README    Code today
$49.99     $5.00     $5.00
$50.00     free      $5.00   ← disagree
$50.01     free      free
```

The code compares with `> 5000`, and the existing tests only try 4999 and 5001. I left the function's logic unchanged. Verus reports:

```text
error: postcondition not satisfied
  --> src/lib.rs:14:9
14 |  subtotal_cents >= 5000 ==> fee_cents == 0,
   |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ failed this postcondition
```

## What the checks showed
- **Contract:** it has two rules, free at 5000 cents or more and 500 cents below that. They cover every possible subtotal.
- **`cargo test` now fails:** your 2 existing tests pass, and so do 4 of my 5 new ones. The new test at exactly $50.00 fails because of this bug.
- **Contract tests:** in scratch copies, Verus proved all 5 new tests from the contract and rejected both deliberately wrong answers.
- **Likely fix:** in a scratch copy, changing `>` to `>=` was enough for Verus to accept the function.
- **Deliberately altered contracts:** the tool's run caught 8 of 11. I checked the other 3 separately, and the wrong-answer tests catch them.

## What is not done
- **Independent review:** not done, because it needs other vendors' models.
- **The kit's full gate:** not passed. Its wrong-answer step couldn't find its Rust toolchain, so I checked those answers in a scratch library instead. I didn't run its final contract-quality gate.
- **Plan format check:** it still fails on four code links. It wants web permalinks, and this repository has no remote.

## Changes to your repository
There are two local commits, and nothing was pushed. They are on `main` because creating a branch needed an approval I couldn't get.

Setup added a `vstd` dependency (Verus's standard library) to `Cargo.toml`. `Cargo.lock` was already untracked, so I left it uncommitted, but it has probably picked up the new dependencies.

## Question for you
Should an order of exactly $50.00 ship free? I recommend yes, and the plan assumes it, because the README is the only written rule. The next step would then be the `>=` fix and the proof. If $50.00 should pay, the README, the contract and the $50.00 tests need to change instead.

The plan is in `plans/shipping_fee.md`, and the evidence is in `research/shipping_fee.md`.
