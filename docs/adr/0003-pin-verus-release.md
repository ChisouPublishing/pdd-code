# ADR-0003: Pin one Verus release and its toolchain

- Status: accepted — 2026-12-21

## Decision
Verus 0.2026.12.20.7c69201 with Rust toolchain 1.100.1 (from the release's
version.json). Upgrade both together, rerun scripts/check_all.sh, record the
result in VALIDATION.md.

## Consequences
Proof results are reproducible. Newer Verus releases may change syntax
details; the book states the version next to every result.
