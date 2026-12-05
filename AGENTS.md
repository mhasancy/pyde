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

## graphify

This project has a knowledge graph at graphify-out/ with god nodes, community structure, and cross-file relationships.

When the user types `/graphify`, use the installed graphify skill or instructions before doing anything else.

Rules:
- When graphify-out/graph.json exists, run `graphify query "<question>"` before your first grep, search or source-file read for a codebase question, and put this rule in every subagent prompt that explores code. Read raw files only for lines the graph or an earlier read already located. Use `graphify path "<A>" "<B>"` for relationships and `graphify explain "<concept>"` for focused concepts. These return a scoped subgraph, usually much smaller than GRAPH_REPORT.md or raw grep output.
- Dirty graphify-out/ files are expected after hooks or incremental updates; dirty graph files are not a reason to skip graphify. Only skip graphify if the task is about stale or incorrect graph output, or the user explicitly says not to use it.
- If graphify-out/wiki/index.md exists, use it for broad navigation instead of raw source browsing.
- Read graphify-out/GRAPH_REPORT.md only for broad architecture review or when query/path/explain do not surface enough context.
- After modifying code, run `graphify update .` to keep the graph current (AST-only, no API cost).
- A committed graphify-out/graph.json is rewritten whole on every build, so a large diff to it in a pull request is expected. Do not flag it as churn or suggest skipping the graph rebuild or its hooks.
