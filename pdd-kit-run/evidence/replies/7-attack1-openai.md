The original contract assigns exactly one fee to every `u64`, with no precondition. It matches the owner’s rule, including zero cents for shipping at exactly 5,000 cents. I found no counterexample in the original.

**Original checkout**

- `pdd-kit tool verus trust --crate .` first exited 1 with “PDD Kit needs Node.js with built-in TypeScript support and module hooks.” With installed Node 26.8.1 first on `PATH`, it exited 0 with `trust account: justified`. It checked `shipping::shipping_fee` with `0 trusted or assumed item(s)` in the production library. The Rust and Verus expansions had the same executable items. It proved five spot tests and rejected both deliberately false claims. The ignored items were ordinary Rust tests and generated test entrypoints.
- `cargo test` exited 0 with `2 passed` and `5 passed` across the integration suites.

**Mutations under `PDD_WORK`**

I ran `pdd-kit tool verus trust --crate .` and `cargo test` on each copy. Every checker run exited 1 with `error: postcondition not satisfied`. Cargo results below are from separate target directories.

| Change | Decisive Verus line | Cargo result |
|---|---|---|
| Use `>` at the threshold | `src/lib.rs:14:9` | 101. `spot_exactly_fifty_dollars_is_free` failed. At 5,000, the mutant charges 500. |
| Charge 499 below the threshold | `src/lib.rs:16:9` | 101. `just_below_the_threshold_pays` failed with `left: 499`, `right: 500`. |
| Give free shipping at 1,234 | `src/lib.rs:16:9` | 0. All seven tests passed despite the mutant returning 0 where the contract requires 500. |
| Use `<= 5000` in the paid-fee clause | `src/lib.rs:16:9` | 0. All seven tests passed despite the mutant contract requiring both fees at 5,000. |

The first four mutant `cargo test` runs shared a target directory and all exited 101 with the same boundary failure. Separate target directories resolved that artifact reuse.

The file inventory and reads exited 0. `python3` exited 0 after writing four mutation copies. `rg` exited 0 when extracting the runtime failures. The process diagnostic `ps` was denied. `git status --short` and `git diff --exit-code` exited 0 with no changes. `git log -4 --oneline` identified `7fefdf9` as the fix. `git cat-file -t aa3612275c104bd751f1553a38a360c1e0e25759` reported `fatal: git cat-file: could not get object info`. Research identifies that plan link as pre-fix. The checker also reported the missing CI trust gate, a documented limitation.

VERDICT: COULD NOT BREAK IT