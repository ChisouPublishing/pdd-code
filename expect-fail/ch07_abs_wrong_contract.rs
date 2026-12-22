// EXPECT: FAIL — Chapter 7: a deliberately wrong contract.
// `r > 0` is false for x == 0; Verus must reject it.
use vstd::prelude::*;

verus! {

// region: wrong_contract
pub fn abs(x: i32) -> (r: i32)
    requires
        x > i32::MIN,
    ensures
        r > 0,
{
    if x < 0 {
        -x
    } else {
        x
    }
}
// endregion: wrong_contract

} // verus!
