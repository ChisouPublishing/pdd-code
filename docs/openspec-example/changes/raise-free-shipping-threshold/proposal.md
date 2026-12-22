# Proposal: raise the free-shipping threshold to $60

<!-- Hand-written in OpenSpec's change layout (proposal.md + specs/ delta).
     Example for Chapter 3.7 and 15.6, not a change to this repository. -->

## Why
Margins on small orders fell; marketing asks for $60.

## What changes
- Shipping requirement MODIFIED: threshold 5000 → 6000 cents.
- PDD candidate: yes (exact rule, boundary). The `ensures` of
  `shipping_fee` changes with this delta; `pdd-plan` (or the author)
  re-approves the plan before the code changes.
