//! TRUSTED: the lock. `ch11_stock.rs` proves that `reserve`/`release`
//! keep `reserved <= capacity` for every input. The lock that makes those
//! calls run one at a time is `std::sync::Mutex` — its implementation
//! (futex, scheduler) is Trusted / Not applicable for the proof.
//!
//! Assumption: while the guard is held no other thread touches the value.
//! The concurrency test in `tests/trusted.rs` backs it (label: Tested).

use std::sync::{Mutex, PoisonError};

/// Plain-Rust mirror of the Verus `Stock`. The logic below must stay
/// identical to `verus/ch11_stock.rs` (checked by `scripts/check_mirror.py`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stock {
    pub reserved: u64,
    pub capacity: u64,
}

// mirror: reserve
pub fn reserve(s: &mut Stock, n: u64) -> bool {
    if n <= s.capacity - s.reserved {
        s.reserved = s.reserved + n;
        true
    } else {
        false
    }
}
// end mirror

/// A value that is only reachable while the lock is held.
pub struct Guarded<T> {
    inner: Mutex<T>,
}

impl<T> Guarded<T> {
    pub fn new(value: T) -> Self {
        Self { inner: Mutex::new(value) }
    }

    /// Run `f` with exclusive access. A poisoned lock is recovered: the
    /// Proven functions never leave the value half-updated on panic paths
    /// they control, but the caller's closure might — see the chapter.
    pub fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        f(&mut g)
    }
}
