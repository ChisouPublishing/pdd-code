//! Tests that back the Trusted assumptions (label: Tested).
use pdd_trusted::clock::{Clock, FixedClock, SystemClock};
use pdd_trusted::fs_guard::{resolve_under, GuardError};
use pdd_trusted::guarded::{reserve, Guarded, Stock};
use pdd_trusted::password::Credential;
use pdd_trusted::shipping::{shipping_fee, shipping_fee_buggy};
use pdd_trusted::typestate::Order;
use std::path::Path;
use std::sync::Arc;

// --- Chapter 1 / 3.6: example tests do not see the boundary -------------

// region: shipping_tests
#[test]
fn example_tests_pass_for_both_versions() {
    for f in [shipping_fee, shipping_fee_buggy] {
        assert_eq!(f(4999), 500);
        assert_eq!(f(5001), 0);
    }
}

#[test]
fn only_the_boundary_separates_them() {
    assert_eq!(shipping_fee(5000), 0);
    assert_eq!(shipping_fee_buggy(5000), 500);
}
// endregion: shipping_tests

// --- Chapter 9: clock and password ---------------------------------------

#[test]
fn system_clock_is_after_2026() {
    assert!(SystemClock.now_secs() > 1_767_225_600); // 2026-01-01T00:00:00Z
}

#[test]
fn system_clock_does_not_go_backwards_within_a_request() {
    let a = SystemClock.now_secs();
    let b = SystemClock.now_secs();
    assert!(b >= a);
}

#[test]
fn fixed_clock_returns_its_value() {
    assert_eq!(FixedClock(42).now_secs(), 42);
}

#[test]
fn password_matches_only_the_right_password() {
    let c = Credential::new([7; 16], b"correct horse");
    assert!(c.verify(b"correct horse"));
    assert!(!c.verify(b"correct hors"));
    assert!(!c.verify(b""));
    assert!(!c.verify(b"correct horse "));
}

#[test]
fn same_password_different_salt_still_verifies() {
    let a = Credential::new([1; 16], b"pw");
    let b = Credential::new([2; 16], b"pw");
    assert!(a.verify(b"pw") && b.verify(b"pw"));
}

// --- Chapter 11: the lock ---------------------------------------------

#[test]
fn concurrent_reservations_never_exceed_capacity() {
    let shared = Arc::new(Guarded::new(Stock { reserved: 0, capacity: 1000 }));
    let mut handles = Vec::new();
    for _ in 0..8 {
        let s = Arc::clone(&shared);
        handles.push(std::thread::spawn(move || {
            let mut ok = 0u64;
            for _ in 0..500 {
                if s.with(|st| reserve(st, 1)) {
                    ok += 1;
                }
            }
            ok
        }));
    }
    let granted: u64 = handles.into_iter().map(|h| h.join().unwrap()).sum();
    let end = shared.with(|st| *st);
    assert_eq!(granted, 1000);
    assert_eq!(end.reserved, 1000);
    assert!(end.reserved <= end.capacity);
}

// --- Chapter 12: the file system ------------------------------------------

fn temp_root(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("pdd-guard-{}-{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("work/sub")).unwrap();
    std::fs::write(d.join("work/sub/a.txt"), "a").unwrap();
    std::fs::write(d.join("secret.txt"), "s").unwrap();
    d
}

#[test]
fn inside_paths_are_accepted() {
    let d = temp_root("in");
    let root = d.join("work");
    assert!(resolve_under(&root, Path::new("sub/a.txt")).is_ok());
    assert!(resolve_under(&root, Path::new("sub/../sub/./a.txt")).is_ok());
}

#[test]
fn dotdot_escape_is_refused() {
    let d = temp_root("dotdot");
    let root = d.join("work");
    assert_eq!(resolve_under(&root, Path::new("../secret.txt")), Err(GuardError::Outside));
}

#[test]
fn absolute_path_escape_is_refused() {
    let d = temp_root("abs");
    let root = d.join("work");
    let target = d.join("secret.txt");
    assert_eq!(resolve_under(&root, &target), Err(GuardError::Outside));
}

#[cfg(unix)]
#[test]
fn symlink_escape_is_refused() {
    let d = temp_root("link");
    let root = d.join("work");
    std::os::unix::fs::symlink(d.join("secret.txt"), root.join("link.txt")).unwrap();
    assert_eq!(resolve_under(&root, Path::new("link.txt")), Err(GuardError::Outside));
}

#[test]
fn missing_paths_are_refused_not_guessed() {
    let d = temp_root("missing");
    let root = d.join("work");
    assert!(matches!(resolve_under(&root, Path::new("nope.txt")), Err(GuardError::Io(_))));
}

// --- Chapter 10.1: Typestate -----------------------------------------------

#[test]
fn typestate_cannot_stop_two_copies_of_one_order() {
    // Two values with the same id — both can be paid and shipped.
    let a = Order::new(7).pay().ship();
    let b = Order::new(7).pay().ship();
    assert_eq!(a.id, b.id); // the type system did not object
}
