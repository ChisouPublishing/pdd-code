# Plan: checkout core

<!-- Hand-written in the spirit of PDD Kit's plan file (plans/__plan__.md,
     "Status: ready to prove"). PDD Kit's real file is produced by the
     pdd-plan skill; its exact format is not reproduced here. This file is the
     book's intent artifact: what the developer approved. -->

Status: approved by the author, 2026-12-21

## Guarantees (what was approved)

| Operation | Guarantee | Label |
|---|---|---|
| shipping_fee | free iff subtotal ≥ 5000 cents; otherwise 500 | Proven |
| transfer | (1) succeeds iff funded and no overflow; (2) withdrawn; (3) deposited; (4) two-account conservation; (5) others untouched; (6) refusal changes nothing | Proven |
| login | (1) token ⇒ password matches; (2) password matches ∧ unlocked ∧ unexpired ⇒ token; (3) locked ⇒ none; (4) expired ⇒ none; (5) token names the checked account | Proven |
| order | four legal transitions; shipped at most once | Proven |
| stock | reserved ≤ capacity | Proven (logic), Trusted (Mutex) |
| sandbox | resolved path under root; allow-list; no switch to uid 0 | Proven (logic), Trusted (OS paths) |

## Decisions (questions asked, answers given)

- Exactly $50.00 is free (≥, not >).
- Amounts are integer cents; negative amounts are impossible by type (u64).
- A transfer to the same account is rejected by precondition (`from != to`).
- Cancelling a shipped order is not allowed (returns are a separate flow).

## Assumptions (Trusted — each one accepted by the developer)

| Assumption | If it breaks, we lose | Backed by |
|---|---|---|
| password check returns true iff the password matches | login (1), (2) | trusted/tests: 2 tests |
| clock does not go backwards within a request | login (4) | trusted/tests: 3 tests |
| Mutex gives mutual exclusion | stock invariant across threads | concurrency test |
| canonicalize removes `.`, `..` and symlinks | sandbox on the real file system | 5 tests |
