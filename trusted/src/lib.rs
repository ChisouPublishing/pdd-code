//! Trusted adapters for the Verus kernels in `../verus/`.
//!
//! Verus proves the logic in `verus/*.rs` for every input its spec covers.
//! The pieces here sit outside Verus's model (OS, clock, hashing, locks),
//! so each one is **Trusted**: its assumption is written next to it and
//! backed by tests (**Tested**). See `LABELS.md` for the full ledger.
//!
//! Verus 検証済みの核（`verus/`）の外側にある信頼境界のアダプター。
//! 各前提をコメントに書き、テストで裏付ける。

pub mod clock;
pub mod fs_guard;
pub mod guarded;
pub mod password;
pub mod shipping;
pub mod typestate;
