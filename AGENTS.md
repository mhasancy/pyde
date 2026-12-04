# Contributing to PyDE

## The rules that matter

1. **Every learner-facing string is plain English.** Short, kind, and without
   jargon. The learner should never see an exception name in the middle of a
   sentence.
2. **The Python agent reports facts; Rust explains them.** Wording belongs in
   `crates/pyde-core/src/explain/`. If a rule needs a new fact, add it to the
   agent and to `ErrorDetails`.
3. **The learner's code is never evaluated in the app's own process.** It runs
   as a child process, like the original.
4. **Never call the learner's code while inspecting it.** Only exact built-in
   types may be looked inside.
5. **Every change comes with a test.** `cargo test --workspace` must pass.

## The layout

- `crates/pyde-core` has no interface code, so it can be tested on its own.
- `crates/pyde-app` is the window. It may not talk to Python directly; it goes
  through `pyde-core`.
- `crates/pyde-core/python/pyde_agent.py` is the only Python. It is embedded in
  the binary with `include_str!`.

## Style

- Rust: `cargo fmt` and `cargo clippy` are the reference.
- Python: the agent follows PEP 8 and keeps to the standard library only.
- Comments explain **why**, not **what**.

## Before you send a change

```sh
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

On Windows, use `tools/build.ps1`, which loads the Visual Studio build tools
first.

## The learner is the audience

Every screen is written for someone who is learning. That means:

- Plain words, short sentences, no exclamation marks.
- The error explanation says what to do next, not just what went wrong.
- Nothing is hidden behind a setting that is not obvious.
- The keyboard works, and the focus is always visible.
