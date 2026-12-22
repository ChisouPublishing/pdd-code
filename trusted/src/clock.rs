//! TRUSTED: the system clock. The Verus kernel (`ch09_login.rs`) receives
//! `now` as a parameter and never reads the clock itself.
//! Assumption: the clock returns seconds since the Unix epoch and does not
//! go backwards between two reads in one request. If that breaks, the
//! "never after expiry" guarantee (clause 4) no longer holds.

use std::time::{SystemTime, UNIX_EPOCH};

/// A clock the login use case can be tested with.
pub trait Clock {
    fn now_secs(&self) -> u64;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now_secs(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }
}

/// A fixed clock for tests.
pub struct FixedClock(pub u64);

impl Clock for FixedClock {
    fn now_secs(&self) -> u64 {
        self.0
    }
}
