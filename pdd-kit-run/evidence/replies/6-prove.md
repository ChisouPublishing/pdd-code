An order of exactly $50.00 now ships free, and Verus has proven `shipping_fee` for every possible subtotal. The code is ready for your two adversaries at commit `7fefdf9`. I haven't recorded `proved`, because nobody has tried to break the proof yet.

```text
subtotal → 5000 cents or more? ─ yes → fee 0
                               └ no  → fee 500
```

The fix is one character: `>` became `>=` at `src/lib.rs:18`. The contract, the tests and `README.md` are unchanged.

## Readiness
All the conditions held: both reviewers approved `0ef7eac` in round 2, the plan check passes, and no question is open. The round is recorded in the research, and the plan is now `Status: ready to prove`.

## Checks on the real crate

| Check | Result |
| --- | --- |
| `trust` | Justified, with nothing in the library taken on trust. The body and 5 tests are proven, and both wrong answers are rejected. |
| `cargo test` | 7 passed, 0 failed |
| `mutate --kind code`, full run | 6 of 7 altered versions caught, none survived |
| `spec-quality --phase prove` | PASS |

The seventh altered version broke an import line and didn't compile, so the tool couldn't judge it.

## Limits
- **Scope:** the proof covers this function only, not how checkout computes the subtotal or uses the fee.
- **No CI check:** as you asked, I didn't set one up, so a later change could break the proof without failing a build.
- **Outdated public link:** the plan's heading link points to commit `aa36122`, which still has the old `>`. The contract lines it quotes are unchanged. Once a public commit holds the fixed file, send me its hash and I'll update the links.

## For the adversaries
- **Commit and tools:** give both of them `7fefdf9`, with Node 26.8.1 and the kit's `RUSTUP_HOME` and `RUSTUP_TOOLCHAIN` set.
- **Mutation run:** ask each to run `mutate --kind code` with `--input tests/shipping_spots.rs` and a `--work` folder outside the crate. So far only I have reported mutation results.

Send me both reports when they're done. If either one breaks the proof, I'll fix the cause and both will need to run again. If neither does, I'll record the verdicts, rerun the final gate and then record `proved`. Everything is committed on local `main`, and nothing was pushed.
