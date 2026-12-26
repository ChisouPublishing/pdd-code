//! Tests that Verus proves from the contract of `shipping_fee` alone and `cargo test` runs on the real code.
//! The expected values come from the README: free at $50.00 or more, otherwise $5.00.

#[cfg(test)]
mod spots {
    use shipping::shipping_fee;
    use vstd::pervasive::runtime_assert;
    use vstd::prelude::*;

    verus! {

    /// pdd_spot: an order of exactly $50.00 ships free.
    #[test]
    fn spot_exactly_fifty_dollars_is_free() {
        let fee = shipping_fee(5000);
        runtime_assert(fee == 0);
    }

    /// pdd_spot: an order of $50.01 ships free.
    #[test]
    fn spot_one_cent_over_is_free() {
        let fee = shipping_fee(5001);
        runtime_assert(fee == 0);
    }

    /// pdd_spot: the largest subtotal ships free.
    #[test]
    fn spot_largest_subtotal_is_free() {
        let fee = shipping_fee(u64::MAX);
        runtime_assert(fee == 0);
    }

    /// pdd_spot: an order of $49.99 pays $5.00.
    #[test]
    fn spot_one_cent_under_pays() {
        let fee = shipping_fee(4999);
        runtime_assert(fee == 500);
    }

    /// pdd_spot: an order of $0.00 pays $5.00.
    #[test]
    fn spot_zero_subtotal_pays() {
        let fee = shipping_fee(0);
        runtime_assert(fee == 500);
    }

    /// pdd_refute: the contract doesn't allow a fee at exactly $50.00.
    #[cfg(pdd_refute = "exactly_fifty_dollars_pays")]
    #[test]
    fn refute_exactly_fifty_dollars_pays() {
        let fee = shipping_fee(5000);
        runtime_assert(fee == 500);
    }

    /// pdd_refute: the contract doesn't allow free shipping at $49.99.
    #[cfg(pdd_refute = "one_cent_under_is_free")]
    #[test]
    fn refute_one_cent_under_is_free() {
        let fee = shipping_fee(4999);
        runtime_assert(fee == 0);
    }

    } // verus!
}
