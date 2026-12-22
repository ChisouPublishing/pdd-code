# ADR-0002: Trust enters only through `#[verifier::external_body]`

- Status: accepted — 2026-12-21

## Context
Verus lets code assume facts (`assume`, `admit`, `external_body`). An
`assume` hidden in a proof makes "Proven" mean less than it says.

## Decision
- No `assume`/`admit` in `verus/`.
- Everything Verus cannot see (hashing, clock, OS paths, locks) is either an
  `external_body` function with a spec, or a parameter supplied by an adapter
  in `trusted/`. Each is listed in LABELS.md as Trusted and has tests.

## Consequences
The trust surface is greppable: `grep -n external_body verus/`.
