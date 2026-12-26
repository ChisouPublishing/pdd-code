The plan is ready for round 2. Reviewer B was right on all three corrections, and I fixed them in the research. Neither reviewer found a problem in the contract or the tests, so those are unchanged, and so is the plan, which is still `Status: draft`.

## Accepted and fixed in `research/shipping_fee.md`
- **Tests overstated (B):** the research said the tests at 5001 and the largest `u64` "show that the rule has no upper limit". They check only those two values, and the contract is what covers every subtotal. I reworded a similar sentence about the tests below $50.00.
- **Callers (B):** the research said nothing in the crate calls `shipping_fee`. It now says no production code does, and names the two test files that do.
- **Issues (B):** the claim that the repository has no issues had no evidence behind it. The research now says I didn't look at an issue tracker.

## Rejected
- **"One scenario says SPOT" (A):** none does. The word appears in the plan only in the Glossary, as a word to avoid. Reviewer A may have meant tags such as `@spot_zero_subtotal_pays`, which must match the test names.

## Not independently confirmed
- **Linked commit:** it isn't in this repository, so neither reviewer could check it, and neither can I.
- **Stub copy, mutation and `spec-quality` results:** only I have reported these. Reviewer B said the stub and mutation runs weren't verified, and Reviewer A didn't list them. If you want them confirmed, ask a round 2 reviewer to run them.

The research now records both verdicts, each finding and these limits. The plan check passes. I didn't rerun the Verus checks, because only the research page changed. The fix is committed on local `main` as `0ef7eac`, and nothing was pushed.

**For round 2:** give both reviewers commit `0ef7eac`. Reviewer B's first Verus commands failed under Node 24.0.1 and worked under Node 26.8.1, so use the newer one from the start.
