// EXPECT: FAIL — Chapter 2: the caller drops `requires items > 0`.
// `divide` requires `b != 0`; without its own precondition the caller
// cannot prove that for `items`, so Verus rejects the call.
use vstd::prelude::*;

verus! {

pub fn divide(a: u32, b: u32) -> (q: u32)
    requires
        b != 0,
    ensures
        q == a / b,
{
    a / b
}

// region: caller_no_requires
pub fn price_per_item(total_cents: u32, items: u32) -> (p: u32)
    ensures
        p == total_cents / items,
{
    divide(total_cents, items)
}
// endregion: caller_no_requires

} // verus!
