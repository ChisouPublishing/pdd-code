## MODIFIED Requirements

### Requirement: Free shipping threshold
Shipping SHALL be free when the subtotal is at least 6000 cents, and 500
cents otherwise.

| PDD candidate | Formal clause |
|---|---|
| yes | `subtotal_cents >= 6000 ==> fee == 0`, `subtotal_cents < 6000 ==> fee == 500` |

#### Scenario: exactly at the threshold
- **WHEN** the subtotal is 6000 cents
- **THEN** shipping is 0
