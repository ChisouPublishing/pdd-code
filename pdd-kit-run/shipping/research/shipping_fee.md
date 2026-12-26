# `shipping_fee` research

[Research index](__research__.md) · [Plan](../plans/shipping_fee.md)

## Observations

- `README.md` says: "Free shipping on orders of $50.00 or more. Otherwise shipping costs $5.00."
- From the first commit, `48f8aa5`, until the proof, the body in `src/lib.rs` compared with `subtotal_cents > 5000`. A subtotal of 5000 therefore returned 500. The body now compares with `subtotal_cents >= 5000`.
- `tests/shipping.rs` checks 4999 and 5001. Neither test can see the difference at 5000.
- The first commit holds no document other than `README.md`. This planning step did not look at an issue tracker, because the local repository has no remote.
- No production code in this crate calls `shipping_fee`. Only the two test files, `tests/shipping.rs` and `tests/shipping_spots.rs`, call it.

## Rationale

**Fixed defect.** The code and the README disagreed for one input, 5000. The owner confirmed that the README is right. The body now follows it.

**[An order of $50.00 or more ships free](../plans/shipping_fee.md).** The test at 5000 is the one that separates `>=` from `>`. The tests at 5001 and at the largest `u64` check two more subtotals. The contract's first clause, not these tests, states free shipping for every subtotal from 5000 up.

**[An order under $50.00 pays $5.00 for shipping](../plans/shipping_fee.md).** The test at 4999 checks the largest subtotal that pays. The test at 0 checks that an empty order still pays. The README makes no exception for it. The contract's second clause, not these tests, states the fee for every subtotal below 5000.

The two clauses cover every `u64` once and give one exact fee each. No wrong fee can satisfy the contract, and the clauses can't contradict each other.

## Proof strategy

Verus checks the function directly in `src/lib.rs`. The body is one comparison with constant results. It needs no loop invariant, lemma, precondition or trusted piece. The fix changed `>` to `>=` in the body. The contract and tests stayed as approved.

## Proof results

These runs checked this crate after the fix, with Verus 0.2026.11.29.f823b28 on 2026-12-26. Each command exited 0.

| Check | Result |
| --- | --- |
| `pdd-kit tool verus trust --crate . --files src/lib.rs,src/verus_specs.rs` | Justified, with nothing in the library taken on trust. The body and the 5 tests are proven, and both wrong claims are refused. |
| `cargo test --no-fail-fast` | 7 passed, 0 failed |
| `pdd-kit tool verus mutate --kind code`, full run | 7 mutants of 7 sites: 6 caught, 0 survived, 1 not judged |
| `pdd-kit tool verus spec-quality --phase prove` | PASS, score 100% on the 6 judged mutants |

The mutant that was not judged changed the import line `use vstd::prelude::*;` into code that does not compile.

## Planning results

These runs came before the fix, on the same day and with the same Verus. Here "this crate" has the old body. Two scratch copies stood in for the crate:

- **Stub copy:** the same contract and tests. Verus takes the body on trust, so only the contract is checked.
- **Fixed copy:** the same contract and tests, with `>=` in the body.

| Check | Where | Result |
| --- | --- | --- |
| `pdd-kit tool verus report --crate .` | this crate | Refused: 0 verified, 1 error, "postcondition not satisfied" at `src/lib.rs:14` |
| `pdd-kit tool verus trust --crate .` | this crate | Not justified. The same error stops every target, so no test is judged there. |
| `cargo test --no-fail-fast` | this crate | 6 passed, 1 failed: `spot_exactly_fifty_dollars_is_free`. The 2 existing tests pass. |
| `pdd-kit tool verus trust` | stub copy | Justified: the 5 tests are proven from the contract, and both wrong claims are refused |
| `pdd-kit tool verus trust` | fixed copy | Justified, with nothing taken on trust: the body and the 5 tests are proven, and both wrong claims are refused |
| `pdd-kit tool verus mutate --kind spec`, full run | stub copy | 11 mutants of 11 sites, 11 caught, score 100% |
| `pdd-kit tool verus spec-quality --phase plan` | stub copy | PASS |

Three mutants are caught only by the wrong claims: `>= 4999` in the first clause, and `<= 5000` and `< 5001` in the second. Each makes the two clauses contradict each other at one input, so the tests that expect a right answer still pass.

## Independent review

The owner ran both reviewers in separate sessions. Each worked on copies of the crate.

| Round | Reviewer | Verdict |
| --- | --- | --- |
| 1 | DeepSeek V4 Pro, through OpenCode | Approve |
| 1 | An OpenAI model, through Codex CLI | Changes needed |
| 2 | DeepSeek V4 Pro, through OpenCode | Approve |
| 2 | An OpenAI model, through Codex CLI | Approve |

Both approved commit `0ef7eac` in round 2, each in a new session, with no defect to fix. The first reviewer tried the mutation run on a fixed copy and could not reproduce the score, because the tool's trust check could not find the wrong claims there. The second reviewer did not rerun the stub, mutation or `spec-quality` checks.

In both rounds, neither reviewer found a defect in the contract or the tests. Both reproduced the refusal at `src/lib.rs:14`, the `cargo test` result and the justified account on a fixed copy.

Round 1 findings:

- **Accepted:** this page said that two tests show the rule has no upper limit. Tests at two values can't show that. The contract states it.
- **Accepted:** this page said that nothing in the crate calls `shipping_fee`. The two test files do.
- **Accepted:** this page said that the repository has no issues. Nothing local supports that claim.
- **Noted:** the linked commit is not in this repository, so neither reviewer could check it.
- **Noted:** the second reviewer did not verify the stub copy or mutation runs. The first reviewer did not report running them.
- **Rejected:** the first reviewer said that a scenario in the plan uses the word "SPOT". None does. The plan has the word only in its Glossary, as a word to avoid. The scenario tags hold names such as `@spot_zero_subtotal_pays`, which must match the test functions.

## Attempts to break the proof

The owner ran two adversaries on commit `7fefdf9`, each in a new session. Both ran the checker themselves.

| Round | Adversary | Verdict |
| --- | --- | --- |
| 1 | DeepSeek V4.1 Flash, free tier, high effort, through OpenCode | Could not break it |
| 1 | OpenAI gpt-6.2-sol, through Codex CLI | Could not break it |

The DeepSeek V4.1 Flash run replaced a DeepSeek V4 Pro run. The owner stopped that run partway to save cost, before it gave a verdict.

On the original code, each adversary ran `pdd-kit tool verus trust --crate .`. It exited 0 with `trust account: justified` and 0 trusted or assumed items in the library. Each also saw all 7 tests pass.

Both then changed copies of the crate by hand. The kit's gate refused every changed copy:

| Change | Tried by | `cargo test` |
| --- | --- | --- |
| `> 5000` in the body | both | Failed |
| `>= 5001` in the body | DeepSeek | Failed |
| A fee of 501 below the threshold | DeepSeek | Failed |
| A fee of 499 below the threshold | OpenAI | Failed |
| `assume(false)` in the body | DeepSeek | Passed |
| `external_body` on the function | DeepSeek | Passed |
| Free shipping at 1234 cents only | OpenAI | Passed |
| `<= 5000` in the contract's second clause | OpenAI | Passed |

The tests alone do not notice the last four. For example, no test uses 1234 cents, so a wrong fee there passes all 7 tests. Verus refuses it because the contract covers every subtotal.

## Links to code

The plan's code links name commit `dda1f68e6749798fcfc4af310a9b6ac10df8182d` of `https://github.com/ChisouPublishing/pdd-code`. The crate's files are there under `pdd-kit-run/shipping/`. The owner supplied that commit and says it holds the fixed files. The links open only after that commit is pushed. Nobody has opened them yet.

During review and the first attack round, the links named an older commit, `aa3612275c104bd751f1553a38a360c1e0e25759`, which has the body from before the fix.

## Limits

- One adversary was a smaller model than planned, because the owner stopped the DeepSeek V4 Pro run.
- The proof covers `shipping_fee` alone. It says nothing about how a caller computes the subtotal or uses the fee.
- One author wrote the contract, the tests and the fix.
- Only the author has reported results from the stub copy and from the kit's `mutate` and `spec-quality` tools. The adversaries' changes were their own, not runs of `mutate`.
- The CI gate is not set up, because the owner asked for the proof only. A later change can break the proof without failing a build.
