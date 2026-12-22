# ADR-0004: Mutation testing with a small script of our own

- Status: accepted — 2026-12-21

## Context
PDD Kit's prove stage plants bugs per clause, and news coverage mentions a
`verus mutate` command, which we could not confirm in primary sources.

## Decision
`scripts/mutants.py`: manifest mutants (one bug per ensures clause, expected
"killed" or "survives") plus a vacuity probe (`assert(false)`) for every
function. Runs on temporary copies only.

## Consequences
Readers can run the same check without PDD Kit. If an official mutation
command is confirmed later, the manifests can feed it.
