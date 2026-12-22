// EXPECT: PASS — weak specifications (Chapter 6 / 14).
// Every function here verifies, and every one is wrong in a way the spec
// does not rule out. scripts/mutants.py shows which mutants SURVIVE.
use vstd::prelude::*;

verus! {

pub uninterp spec fn password_matches(hash: Seq<u8>, password: Seq<u8>) -> bool;

pub struct Token {
    pub account_id: u64,
}

// region: ensures_true
// `ensures true` always holds: no wrong implementation is excluded.
pub fn shipping_fee_weak(subtotal_cents: u64) -> (fee: u64)
    ensures
        true,
{
    if subtotal_cents > 5000 {
        0
    } else {
        500
    }
}
// endregion: ensures_true

// region: one_direction
// Only direction (1) of the login spec: "a token only with the right
// password". Refusing everyone satisfies it.
pub fn login_deny_all(hash: &Vec<u8>, password: &Vec<u8>, id: u64) -> (r: Option<Token>)
    ensures
        r is Some ==> password_matches(hash@, password@),
{
    None
}
// endregion: one_direction

// region: one_way_conservation
// Only "withdrawn" is specified; the deposit may be anything, so money can
// be created or destroyed.
pub fn transfer_weak(from_balance: u64, to_balance: u64, amount: u64) -> (r: (u64, u64))
    requires
        amount <= from_balance,
    ensures
        r.0 == from_balance - amount,
{
    (from_balance - amount, to_balance)
}
// endregion: one_way_conservation

} // verus!
