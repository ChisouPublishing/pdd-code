// Chapter 7 — The first proof loop: contract → Verus → fail → fix → pass.
// 第7章 — 最初の証明：関数の契約からループ不変条件へ。
use vstd::prelude::*;

verus! {

// region: abs
// A contract with no loop. `requires x > i32::MIN`: -i32::MIN overflows.
pub fn abs(x: i32) -> (r: i32)
    requires
        x > i32::MIN,
    ensures
        r >= 0,
        r == x || r == -x,
{
    if x < 0 {
        -x
    } else {
        x
    }
}
// endregion: abs

// region: shipping
// The running example (free shipping from $50.00). Amounts are integer cents.
// Tests at 4999 and 5001 pass for `>` and `>=` alike; only 5000 tells them
// apart. The two clauses together pin every input.
pub fn shipping_fee(subtotal_cents: u64) -> (fee: u64)
    ensures
        subtotal_cents >= 5000 ==> fee == 0,
        subtotal_cents < 5000 ==> fee == 500,
{
    if subtotal_cents >= 5000 {
        0
    } else {
        500
    }
}
// endregion: shipping

// region: sum_spec
// The meaning of "sum", written as a spec function (never compiled).
pub open spec fn sum_spec(s: Seq<u32>) -> int
    decreases s.len(),
{
    if s.len() == 0 {
        0
    } else {
        sum_spec(s.drop_last()) + s.last()
    }
}
// endregion: sum_spec

// region: sum
// A loop invariant holds before and after every iteration — not only at
// the end. `total == sum_spec(prefix)` is such a condition;
// `total == sum_spec(v@)` is not (see expect-fail/ch07_sum_wrong_invariant.rs).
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
            total == sum_spec(v@.subrange(0, i as int)),
            total <= i * 4294967295,
        decreases v.len() - i,
    {
        proof {
            let next = v@.subrange(0, i as int + 1);
            assert(next.drop_last() =~= v@.subrange(0, i as int));
            assert(next.last() == v@[i as int]);
        }
        total = total + v[i] as u64;
        i = i + 1;
    }
    proof {
        assert(v@.subrange(0, v.len() as int) =~= v@);
    }
    total
}
// endregion: sum

} // verus!
