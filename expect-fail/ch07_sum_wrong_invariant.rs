// EXPECT: FAIL — Chapter 7 / 13 (type 2: wrong loop invariant).
// `total == sum_spec(v@)` is what we want AFTER the loop; it is false
// before the first iteration (total == 0), so it is not an invariant.
use vstd::prelude::*;

verus! {

pub open spec fn sum_spec(s: Seq<u32>) -> int
    decreases s.len(),
{
    if s.len() == 0 {
        0
    } else {
        sum_spec(s.drop_last()) + s.last()
    }
}

// region: wrong_invariant
pub fn sum(v: &Vec<u32>) -> (total: u64)
    requires
        v.len() <= 1000,
    ensures
        total == sum_spec(v@),
{
    let mut total: u64 = 0;
    let mut i: usize = 0;
    while i < v.len()
        invariant
            i <= v.len(),
            v.len() <= 1000,
            total == sum_spec(v@),       // wrong: only true at the end
            total <= i * 4294967295,
        decreases v.len() - i,
    {
        total = total + v[i] as u64;
        i = i + 1;
    }
    total
}
// endregion: wrong_invariant

} // verus!
