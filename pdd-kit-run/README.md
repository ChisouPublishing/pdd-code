# PDD Kit run (Chapter 17)

A real run of [PDD Kit](https://github.com/githubnext/pdd-kit) 0.0.18 on 2026-12-26, from a buggy function to `proved`.
Unlike `plans/` and `research/` at the top of this repository, which are hand-written, everything in `shipping/plans/`
and `shipping/research/` was written by the agent during the run.

| Path | What it is |
|---|---|
| `shipping/` | The crate at the end of the run, with its plan and research |
| `evidence/prompts/` | Every prompt we typed, in full |
| `evidence/replies/` | The final reply of every session, unedited except that local paths are replaced (`<work>`, `~`) |
| `evidence/checks/` | Tool output before and after the fix, taken again after the run; output of `mutate` and `spec-quality` from the run (`3-`); and a rerun on 2026-12-27 (`4-`, where altering the contract could not be reproduced) |
| `evidence/timeline.json` | Start and end times, the author model, and the cost the CLI reported (cumulative) |

Who did what: the author was Claude (`claude-opus-5-6`) in Claude Code 2.1.358 with the PDD Kit plugin. The reviewers were
OpenAI `gpt-6.2-sol` in Codex CLI 0.174.0 (the configured model; the review logs don't name it) and DeepSeek V4 Pro in
OpenCode 2.4.2. In the attack round, DeepSeek V4.1 Flash (free tier, high effort) replaced V4 Pro to save cost; the V4 Pro
run was stopped before it gave a verdict. Another Claude Code session, working for the book's author, typed the prompts,
answered the agent's question with the rule from Chapter 1, and asked for the proof.

Not done: the ship stage (`pdd-ship`), so CI does not check this proof.

Repeat the checks: install PDD Kit, run `pdd-kit tool verus install`, and in `shipping/` run
`pdd-kit tool verus trust --crate .` and `cargo test`. In our session `trust` failed until `RUSTUP_HOME` and
`RUSTUP_TOOLCHAIN` pointed at the kit's own Rust; see Chapter 17.

Without `pdd-kit`: `cargo test` runs on stable Rust, and `cargo verus verify` from Verus 0.2026.11.29.f823b28 (toolchain
1.100.0) checks the proof of the body (1 verified, 0 errors, 2026-12-27). Verus 0.2026.12.20.7c69201, which the rest of this
repository uses, fails here because it can't compile the `vstd` version this crate depends on.
