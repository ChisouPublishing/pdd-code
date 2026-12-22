// EXPECT: FAIL — Chapter 13 (type 3: is the spec satisfiable?).
// The vacuity probe: put `assert(false)` at the top of the body.
// With consistent preconditions Verus must FAIL here. If it PASSES, the
// preconditions contradict each other and every ensures holds vacuously
// (see verus/ch13_contradiction.rs).
// The body is linear on purpose, so the only expected failure is the probe.
use vstd::prelude::*;

verus! {

// region: probe_ok
pub fn discount(price: u64, off: u64) -> (r: u64)
    requires
        off <= price,
    ensures
        r == price - off,
        r <= price,
{
    proof {
        assert(false);  // probe: must fail
    }
    price - off
}
// endregion: probe_ok

} // verus!
