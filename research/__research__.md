# Research: proof strategy

<!-- Hand-written, in the spirit of PDD Kit's research/__research__.md. -->

- `sum`: invariant on the prefix `v@.subrange(0, i)`; the final assert
  `v@.subrange(0, len) =~= v@` closes the gap.
- `transfer`: check funding and overflow before writing; Vec updates via `set`.
- `resolve`: copy the root first, then keep `out[0..root.len()] == root` as
  the invariant; `..` at the root returns `None` instead of popping.
- Probe every function with `assert(false)` (vacuity) — see scripts/mutants.py.
