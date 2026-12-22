// Chapter 2 — What Rust's types exclude, what a Verus contract excludes,
// and what neither can exclude.
// 第2章 — 型が排除するもの、Verus の契約が排除するもの、どちらも排除できないもの。
//
// Run: scripts/verify.py verus/ch02_divide.rs
use vstd::prelude::*;

verus! {

// region: divide
// Type: u32 rules out negative numbers. It does NOT rule out b == 0
// (plain Rust panics at run time).
// Contract: `requires b != 0` moves that check to every call site, at
// verification time.
pub fn divide(a: u32, b: u32) -> (q: u32)
    requires
        b != 0,
    ensures
        q == a / b,
{
    a / b
}
// endregion: divide

// region: caller
// The caller must prove `items > 0` before calling `divide`.
// Remove `requires items > 0` and Verus rejects the call
// (see expect-fail/ch02_caller_no_requires.rs).
pub fn price_per_item(total_cents: u32, items: u32) -> (p: u32)
    requires
        items > 0,
    ensures
        p == total_cents / items,
{
    divide(total_cents, items)
}
// endregion: caller

// region: neither
// Neither the type nor the contract can tell that the caller passed yen
// where cents were meant. Units are a modelling decision: wrap them in
// distinct types (Cents, Yen) or name them in the spec.
pub struct Cents {
    pub value: u32,
}

pub fn per_item(total: Cents, items: u32) -> (p: Cents)
    requires
        items > 0,
    ensures
        p.value == total.value / items,
{
    Cents { value: divide(total.value, items) }
}
// endregion: neither

} // verus!
