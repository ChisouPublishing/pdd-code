// Chapter 11 — The sequential core under a lock: stock reservation and
// index bounds. The lock itself (std::sync::Mutex) is Trusted; see
// trusted/src/guarded.rs and its tests.
// 第11章 — ロックの中で守る逐次の核：在庫の引当と添字の境界。
use vstd::prelude::*;

verus! {

// region: stock
pub struct Stock {
    pub reserved: u64,
    pub capacity: u64,
}

// The invariant the lock protects: never reserve more than capacity.
pub open spec fn stock_inv(s: Stock) -> bool {
    s.reserved <= s.capacity
}

pub fn reserve(s: &mut Stock, n: u64) -> (ok: bool)
    requires
        stock_inv(*old(s)),
    ensures
        stock_inv(*final(s)),
        final(s).capacity == old(s).capacity,
        ok <==> old(s).reserved + n <= old(s).capacity,
        ok ==> final(s).reserved == old(s).reserved + n,
        !ok ==> final(s).reserved == old(s).reserved,
{
    if n <= s.capacity - s.reserved {
        s.reserved = s.reserved + n;
        true
    } else {
        false
    }
}

pub fn release(s: &mut Stock, n: u64) -> (ok: bool)
    requires
        stock_inv(*old(s)),
    ensures
        stock_inv(*final(s)),
        final(s).capacity == old(s).capacity,
        ok <==> n <= old(s).reserved,
        ok ==> final(s).reserved == old(s).reserved - n,
        !ok ==> final(s).reserved == old(s).reserved,
{
    if n <= s.reserved {
        s.reserved = s.reserved - n;
        true
    } else {
        false
    }
}
// endregion: stock

// region: bounds
// The caller proves the index is in range; the callee promises what it returns.
pub fn get_checked(v: &Vec<u64>, i: usize) -> (r: u64)
    requires
        i < v.len(),
    ensures
        r == v@[i as int],
{
    v[i]
}

// Ring buffer slot without `%`: stays below `cap` for every input allowed.
pub fn ring_slot(head: usize, k: usize, cap: usize) -> (slot: usize)
    requires
        0 < cap <= 1_000_000,
        head < cap,
        k < cap,
    ensures
        slot < cap,
        slot == head + k || slot == head + k - cap,
{
    let s = head + k;
    if s >= cap {
        s - cap
    } else {
        s
    }
}
// endregion: bounds

} // verus!
