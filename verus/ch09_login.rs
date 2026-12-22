// Chapter 9 — Authorization and tokens.
// 第9章 — 認可とトークン：トークンを認証したアカウントに縛る。
//
// Trusted boundary: password hashing (bcrypt/argon2), the clock and token
// signing are outside Verus's model. Here they appear as
//  - an uninterpreted spec function `password_matches`,
//  - an `external_body` function `verify_password` (Trusted),
//  - the parameter `now` (the clock is read in the Trusted adapter).
// Each Trusted item is backed by tests in trusted/ (label: Tested).
use vstd::prelude::*;

verus! {

// region: trusted
pub uninterp spec fn password_matches(hash: Seq<u8>, password: Seq<u8>) -> bool;

// TRUSTED (book convention): Verus does not check this body.
// The real adapter is trusted/src/password.rs, covered by trusted/tests.
#[verifier::external_body]
pub fn verify_password(hash: &Vec<u8>, password: &Vec<u8>) -> (ok: bool)
    ensures
        ok == password_matches(hash@, password@),
{
    hash == password
}
// endregion: trusted

// region: types
pub struct Account {
    pub id: u64,
    pub password_hash: Vec<u8>,
    pub locked: bool,
    pub expires_at: u64,
}

pub struct Token {
    pub account_id: u64,
    pub issued_at: u64,
}
// endregion: types

// region: login
pub open spec fn may_log_in(account: &Account, password: Seq<u8>, now: u64) -> bool {
    password_matches(account.password_hash@, password)
        && !account.locked
        && now < account.expires_at
}

pub fn login(account: &Account, password: &Vec<u8>, now: u64) -> (r: Option<Token>)
    ensures
        // (1) a token only with the right password
        r is Some ==> password_matches(account.password_hash@, password@),
        // (2) the converse: the right password always gets a token
        may_log_in(account, password@, now) ==> r is Some,
        // (3) never for a locked account
        account.locked ==> r is None,
        // (4) never after expiry
        now >= account.expires_at ==> r is None,
        // (5) the token names the account whose password was checked
        r is Some ==> r == Some(Token { account_id: account.id, issued_at: now }),
{
    if account.locked {
        return None;
    }
    if now >= account.expires_at {
        return None;
    }
    if !verify_password(&account.password_hash, password) {
        return None;
    }
    Some(Token { account_id: account.id, issued_at: now })
}
// endregion: login

// region: rbac
pub enum Role {
    Admin,
    Member,
}

// "Only an admin or the owner may delete."
pub fn can_delete(role: Role, caller: u64, owner: u64) -> (ok: bool)
    ensures
        ok <==> (role == Role::Admin || caller == owner),
{
    match role {
        Role::Admin => true,
        Role::Member => caller == owner,
    }
}
// endregion: rbac

// region: use_token
// A later operation requires the token to be bound to the account it acts on.
pub fn read_profile(token: &Token, account: &Account) -> (allowed: bool)
    ensures
        allowed <==> token.account_id == account.id,
{
    token.account_id == account.id
}
// endregion: use_token

} // verus!
