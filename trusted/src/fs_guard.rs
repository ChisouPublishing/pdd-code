//! TRUSTED: turning a real path into components. `ch12_sandbox.rs` proves
//! that the *component logic* never leaves the root. This adapter is the
//! part Verus cannot see: the OS, symbolic links and the file system.
//!
//! Assumption: after `std::fs::canonicalize`, the path has no `.`/`..`
//! and no symbolic links, so a prefix check on components is enough.
//! Paths that do not exist yet cannot be canonicalized; they are refused.

use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
pub enum GuardError {
    Outside,
    Io(io::ErrorKind),
}

impl From<io::Error> for GuardError {
    fn from(e: io::Error) -> Self {
        GuardError::Io(e.kind())
    }
}

/// Resolve `input` (relative to `root`) and accept it only if it stays
/// under `root` after following symbolic links.
pub fn resolve_under(root: &Path, input: &Path) -> Result<PathBuf, GuardError> {
    let root = root.canonicalize()?;
    let candidate = root.join(input).canonicalize()?;
    if candidate.starts_with(&root) {
        Ok(candidate)
    } else {
        Err(GuardError::Outside)
    }
}
