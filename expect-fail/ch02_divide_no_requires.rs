// EXPECT: FAIL — Chapter 2 / 13 (type 1: the contract is too weak).
// Without `requires b != 0`, Verus cannot rule out division by zero.
use vstd::prelude::*;

verus! {

// region: no_requires
pub fn divide(a: u32, b: u32) -> (q: u32)
    ensures
        q == a / b,
{
    a / b
}
// endregion: no_requires

} // verus!
