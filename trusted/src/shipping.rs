//! Chapter 1 / 3.6: the example-pinned approach. These are the kind of
//! tests an ADR might list (inputs and outputs). They pass for both the
//! correct `>=` and the buggy `>`; only the proof covers 5000 exactly.

/// The buggy version (charges shipping at exactly $50.00).
pub fn shipping_fee_buggy(subtotal_cents: u64) -> u64 {
    if subtotal_cents > 5000 { 0 } else { 500 }
}

/// The correct version (same logic as `verus/ch07_first_proof.rs`).
pub fn shipping_fee(subtotal_cents: u64) -> u64 {
    if subtotal_cents >= 5000 { 0 } else { 500 }
}
