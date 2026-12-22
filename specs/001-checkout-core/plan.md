# Implementation Plan: Checkout core

<!-- Spec Kit plan.md layout, hand-written. -->

## Technical Context

- Language: Rust (edition 2021). Verifier: Verus 0.2026.12.20.7c69201 (toolchain 1.100.1).
- Core logic in `verus/` (Proven). OS, clock, hashing, lock in `trusted/` (Trusted + Tested).
- Money in integer cents (`u64`); no floating point (ADR-0001).

## Structure

```
verus/        Proven kernels, one file per chapter
expect-fail/  files Verus must reject (lessons)
mutants/      one bug per ensures clause
trusted/      adapters + tests that back Trusted assumptions
```

## Constitution check

- No `assume`/`admit` in `verus/`; trust only through `#[verifier::external_body]` (ADR-0002).
- Every PDD candidate has a mutant (FR table in spec.md).
