//! TRUSTED: password checking. In `ch09_login.rs` this is the
//! `#[verifier::external_body] fn verify_password`, specified only through
//! the uninterpreted `password_matches`.
//!
//! Assumption: `verify` returns true exactly when the password matches the
//! stored secret. In production this is a password hash (argon2/bcrypt
//! crate); this demo keeps a salted digest built from std only so the
//! tests run offline. It is NOT a production password hash.

/// A stored credential: salt + digest.
#[derive(Clone, Debug)]
pub struct Credential {
    salt: [u8; 16],
    digest: u64,
}

fn digest(salt: &[u8; 16], password: &[u8]) -> u64 {
    // FNV-1a over salt || password. Demo only.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in salt.iter().chain(password.iter()) {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

impl Credential {
    pub fn new(salt: [u8; 16], password: &[u8]) -> Self {
        Self { salt, digest: digest(&salt, password) }
    }

    /// Compare without returning early on the first differing byte.
    pub fn verify(&self, password: &[u8]) -> bool {
        let a = digest(&self.salt, password).to_le_bytes();
        let b = self.digest.to_le_bytes();
        a.iter().zip(b.iter()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
    }
}
