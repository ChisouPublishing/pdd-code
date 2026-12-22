// Chapter 8 — Money: overflow, two-way conservation, at-most-once completion.
// 第8章 — 金融計算：オーバーフロー、双方向の保存則、二重支払いの防止。
use vstd::prelude::*;

verus! {

// region: transfer
// Balances are integer cents in a ledger. `from != to` matters here:
// with one Vec, a self-transfer would alias the two entries.
pub fn transfer(balances: &mut Vec<u64>, from: usize, to: usize, amount: u64) -> (ok: bool)
    requires
        from < old(balances).len(),
        to < old(balances).len(),
        from != to,
    ensures
        final(balances).len() == old(balances).len(),
        // (1) when it succeeds — and only then
        ok <==> (amount <= old(balances)@[from as int]
            && old(balances)@[to as int] + amount <= u64::MAX),
        // (2) withdrawn
        ok ==> final(balances)@[from as int] == old(balances)@[from as int] - amount,
        // (3) deposited
        ok ==> final(balances)@[to as int] == old(balances)@[to as int] + amount,
        // (4) conservation between the two accounts
        final(balances)@[from as int] + final(balances)@[to as int]
            == old(balances)@[from as int] + old(balances)@[to as int],
        // (5) every other account is untouched
        forall|k: int|
            0 <= k < final(balances).len() && k != from && k != to
                ==> final(balances)@[k] == old(balances)@[k],
        // (6) a refused transfer changes nothing
        !ok ==> final(balances)@ == old(balances)@,
{
    let from_balance = balances[from];
    let to_balance = balances[to];
    if amount > from_balance {
        return false;
    }
    if to_balance > u64::MAX - amount {
        return false;
    }
    balances.set(from, from_balance - amount);
    balances.set(to, to_balance + amount);
    true
}
// endregion: transfer

// region: payment
// At most one completion: Pending → Completed happens once.
pub enum PaymentState {
    Pending,
    Completed,
}

pub fn complete(state: &mut PaymentState) -> (changed: bool)
    ensures
        changed <==> *old(state) == PaymentState::Pending,
        *final(state) == PaymentState::Completed,
{
    match *state {
        PaymentState::Pending => {
            *state = PaymentState::Completed;
            true
        },
        PaymentState::Completed => false,
    }
}
// endregion: payment

} // verus!
