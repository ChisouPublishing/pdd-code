// EXPECT: PASS — and that is the problem (Chapter 13, type 3).
// `requires x > 0, x < 0` can never hold, so Verus proves anything,
// including `assert(false)` and a nonsense ensures. A passing proof with
// contradictory preconditions guarantees nothing. scripts/mutants.py
// runs the same probe on every function (mutant kind "vacuity").
use vstd::prelude::*;

verus! {

// region: contradiction
pub fn impossible(x: i64) -> (r: i64)
    requires
        x > 0,
        x < 0,
    ensures
        r == 42 && r == 43,
{
    proof {
        assert(false);  // passes: the preconditions are contradictory
    }
    0
}
// endregion: contradiction

} // verus!
