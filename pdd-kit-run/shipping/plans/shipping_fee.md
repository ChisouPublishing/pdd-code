Status: ready to prove

# Shipping Fee Specification

| Author(s) | Tags |
| --------- | ---- |
| reader | `checkout`, `shipping`, `rust`, `verus` |

# Summary

- **What it does:** tells checkout what an order pays for shipping.
- **Entrypoints:**
  - `shipping_fee`: Checkout gets the shipping fee, in cents, for an order's subtotal.

[Plan](__plan__.md) · [Research](../research/shipping_fee.md) · [Proof strategy](../research/shipping_fee.md#proof-strategy)

```mermaid
flowchart LR
    caller["checkout"] -->|"subtotal in cents"| fee{"5000 cents or more?"}
    fee -->|yes| free["fee is 0"]
    fee -->|no| pays["fee is 500"]
```

**Caption:** The fee for every subtotal. An order of exactly 5000 cents takes the "yes" path and ships free.

The scope is the body of `shipping_fee`. The caller may pass any `u64`, so there is no precondition. The function returns a fee and changes nothing else. It has no failure case and makes no access decision, so it has no security guarantee. How checkout computes the subtotal, and what it does with the fee, are not covered.

Verus, the tool that checks Rust code against its contract, checked the function's own body for every `u64`. The function calls no outside code, so the proof assumes nothing about other application code.

## Decisions

- **What does an order of exactly $50.00 pay for shipping?** Free, as `README.md` says ("$50.00 or more"), or $5.00, as the code did when this was asked (`subtotal_cents > 5000`). The tests at that time checked only 4999 and 5001. **Answer:** Free. The README is right and the code is wrong. [chat, 26 Dec 14:12 UTC](pdd-chat:pk5846fde0?at=2026-12-26T14%3A12%3A26.411Z&claude=261b823f-8912-4aa2-bdf0-f94f2477018a)

# Entrypoints

## 1. [`shipping_fee`](https://github.com/ChisouPublishing/pdd-code/blob/dda1f68e6749798fcfc4af310a9b6ac10df8182d/pdd-kit-run/shipping/src/lib.rs#L11-L23)

- **Description:** Checkout gets the shipping fee, in cents, for an order's subtotal.

### Formal Spec

<details>
<summary>Formal spec</summary>

[`lib.rs:11-16`](https://github.com/ChisouPublishing/pdd-code/blob/dda1f68e6749798fcfc4af310a9b6ac10df8182d/pdd-kit-run/shipping/src/lib.rs#L11-L16)

```rust
pub fn shipping_fee(subtotal_cents: u64) -> (fee_cents: u64)
    ensures
        // An order of $50.00 or more ships free
        subtotal_cents >= 5000 ==> fee_cents == 0,
        // An order under $50.00 pays $5.00 for shipping
        subtotal_cents < 5000 ==> fee_cents == 500,
```

</details>

### Invariants

<details>
<summary>An order of $50.00 or more ships free</summary>

```mermaid
flowchart LR
    a["order of $50.00"] --> free["fee $0.00"]
    b["order of $50.01"] --> free
```

**Caption:** An order of exactly $50.00 ships free, the same as an order of $50.01.

**Formal spec**

[`lib.rs:11-16`](https://github.com/ChisouPublishing/pdd-code/blob/dda1f68e6749798fcfc4af310a9b6ac10df8182d/pdd-kit-run/shipping/src/lib.rs#L11-L16)

```rust
pub fn shipping_fee(subtotal_cents: u64) -> (fee_cents: u64)
    ensures
        // An order of $50.00 or more ships free
        subtotal_cents >= 5000 ==> fee_cents == 0,
        subtotal_cents < 5000 ==> fee_cents == 500,
```

**Tests**

<details>
<summary>Scenario: an order of exactly $50.00 ships free</summary>

```gherkin
@test @proved @spot_exactly_fifty_dollars_is_free
Scenario: an order of exactly $50.00 ships free
  Given a subtotal of 5000 cents
  When  checkout calls shipping_fee
  Then  the contract forces a fee of 0 cents
```

</details>

<details>
<summary>Scenario: the running code ships an order of exactly $50.00 free</summary>

```gherkin
@unit @passed @spot_exactly_fifty_dollars_is_free
Scenario: the running code ships an order of exactly $50.00 free
  Given a subtotal of 5000 cents
  When  cargo test runs shipping_fee
  Then  the fee is 0 cents
```

</details>

<details>
<summary>Scenario: an order of $50.01 ships free</summary>

```gherkin
@test @proved @spot_one_cent_over_is_free
Scenario: an order of $50.01 ships free
  Given a subtotal of 5001 cents
  When  checkout calls shipping_fee
  Then  the fee is 0 cents
```

</details>

<details>
<summary>Scenario: the largest possible subtotal ships free</summary>

```gherkin
@test @proved @spot_largest_subtotal_is_free
Scenario: the largest possible subtotal ships free
  Given a subtotal of 18446744073709551615 cents, the largest u64
  When  checkout calls shipping_fee
  Then  the fee is 0 cents
```

</details>

<details>
<summary>Scenario: an order of exactly $50.00 can't be charged for shipping</summary>

```gherkin
@test @refuted @refute_exactly_fifty_dollars_pays
Scenario: an order of exactly $50.00 can't be charged for shipping
  Given a subtotal of 5000 cents
  When  a test claims that the fee is 500 cents
  Then  Verus refuses the claim
```

</details>

</details>

<details>
<summary>An order under $50.00 pays $5.00 for shipping</summary>

```mermaid
flowchart LR
    a["order of $0.00"] --> pays["fee $5.00"]
    b["order of $49.99"] --> pays
```

**Caption:** An order of $49.99 pays the full $5.00, and so does an order of $0.00.

**Formal spec**

[`lib.rs:11-16`](https://github.com/ChisouPublishing/pdd-code/blob/dda1f68e6749798fcfc4af310a9b6ac10df8182d/pdd-kit-run/shipping/src/lib.rs#L11-L16)

```rust
pub fn shipping_fee(subtotal_cents: u64) -> (fee_cents: u64)
    ensures
        subtotal_cents >= 5000 ==> fee_cents == 0,
        // An order under $50.00 pays $5.00 for shipping
        subtotal_cents < 5000 ==> fee_cents == 500,
```

**Tests**

<details>
<summary>Scenario: an order of $49.99 pays $5.00</summary>

```gherkin
@test @proved @spot_one_cent_under_pays
Scenario: an order of $49.99 pays $5.00
  Given a subtotal of 4999 cents
  When  checkout calls shipping_fee
  Then  the fee is 500 cents
```

</details>

<details>
<summary>Scenario: an order of $0.00 pays $5.00</summary>

```gherkin
@test @proved @spot_zero_subtotal_pays
Scenario: an order of $0.00 pays $5.00
  Given a subtotal of 0 cents
  When  checkout calls shipping_fee
  Then  the fee is 500 cents
```

</details>

<details>
<summary>Scenario: an order of $49.99 can't ship free</summary>

```gherkin
@test @refuted @refute_one_cent_under_is_free
Scenario: an order of $49.99 can't ship free
  Given a subtotal of 4999 cents
  When  a test claims that the fee is 0 cents
  Then  Verus refuses the claim
```

</details>

</details>

# Glossary

<details>
<summary>Glossary</summary>

Shared vocabulary for humans and agents.

## Checkout

**Subtotal (`subtotal_cents`)**:
The order amount that decides the **shipping fee**, in whole cents. $50.00 is `5000`.
_Avoid_: total, price

**Shipping fee (`fee_cents`)**:
What the order pays for shipping, in whole cents: `0` or `500`.
_Avoid_: cost, rate

## Checking

**Invariant**:
A rule about what the code does that must hold in every case, checked by its **tests** and, where the tools allow, by a **formal spec** or **formal model**.
_Avoid_: property, guarantee, promise

**Test**:
One concrete example of an **invariant**, with real values, checked against a **formal spec**, a **formal model**, or the running app.
_Avoid_: SPOT

**Formal spec**:
The contract written on the code itself and proven against it.

**Formal model**:
A description of the code's behaviour in a modelling language, checked in place of the code.

**Verus**:
The tool that checks Rust code against its **formal spec** for every input.

**`ensures`**:
The part of a contract that says what the function promises its caller.

**`a ==> b`**:
If `a` holds, then `b` holds.

## Relationships

- A **subtotal** has exactly one **shipping fee**.

## Flagged ambiguities

- "Over $50" can include or exclude $50.00. Settled: $50.00 is included, so the plan says "$50.00 or more".

## Trusted Computing Base

</details>
