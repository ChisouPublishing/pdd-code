// EXPECT: FAIL — Chapter 1 / 7: `>` instead of `>=` at exactly 5000 cents.
// Tests at 4999 and 5001 pass; the proof covers 5000 too and fails.
use vstd::prelude::*;

verus! {

// region: off_by_one
pub fn shipping_fee(subtotal_cents: u64) -> (fee: u64)
    ensures
        subtotal_cents >= 5000 ==> fee == 0,
        subtotal_cents < 5000 ==> fee == 500,
{
    if subtotal_cents > 5000 {
        0
    } else {
        500
    }
}
// endregion: off_by_one

} // verus!
