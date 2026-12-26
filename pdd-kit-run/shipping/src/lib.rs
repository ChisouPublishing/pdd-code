//! Checkout shipping. Amounts are integer cents.

#[cfg(verus_only)]
mod verus_specs;

use vstd::prelude::*;

verus! {

/// Shipping fee for an order.
pub fn shipping_fee(subtotal_cents: u64) -> (fee_cents: u64)
    ensures
        // An order of $50.00 or more ships free
        subtotal_cents >= 5000 ==> fee_cents == 0,
        // An order under $50.00 pays $5.00 for shipping
        subtotal_cents < 5000 ==> fee_cents == 500,
{
    if subtotal_cents >= 5000 {
        0
    } else {
        500
    }
}

} // verus!
