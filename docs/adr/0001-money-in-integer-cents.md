# ADR-0001: Money is integer cents (u64)

- Status: accepted — 2026-12-21

## Context
Floating point cannot represent 0.10 exactly; proofs about rounding need
real-number reasoning that is costly in Verus.

## Decision
All amounts are `u64` cents. Free-shipping threshold = 5000, fee = 500.

## Example cases (inputs → outputs)
| subtotal | fee |
|---|---|
| 4999 | 500 |
| 5000 | 0 |
| 5001 | 0 |

These cases are kept as tests (trusted/src/shipping.rs). The rule itself is
the `ensures` of `shipping_fee` (Chapter 3.6: from cases to a formula).

## Consequences
Currency conversion and display formatting are outside the proof (Not applicable).
