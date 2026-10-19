# Review fixes and verification — October 19, 2026

All eleven code-review findings have local fixes on `agents/review-fixes`. No changes were pushed and no PR was opened, as requested.

## Fixes

- Debugger previews avoid properties and user-defined operators; trace assignments keep their own frame's variables.
- Input, EOF, and Stop use blocking workers; continuous output flushes on a deadline; pip errors retain readable text.
- Tutor requests accept loopback addresses only, disable redirects/proxies, and require an explicitly selected model.
- Closing the final tab creates a different editor identity. Save As, Save Copy, and rename reject another open tab's path.
- Stop controls target the selected Output/Shell process. Document navigation works without a crash report.
- Notes retain drafts across view/file switches. Save note is still required before closing the app.
- Generated graph artifacts are excluded from formatting/linting without modifying those artifacts.

## Automated verification

| Check                                       | Result                                       |
| ------------------------------------------- | -------------------------------------------- |
| `pnpm check`                                | Passed: formatting, lint, types; no warnings |
| `pnpm test`                                 | Passed: 152 tests in 16 files                |
| `pnpm build`                                | Passed                                       |
| Windows Python tests                        | Passed: 60 tests                             |
| Linux WSL Python 3.14.4 tests               | Passed: 60 tests                             |
| `cargo fmt --check`                         | Passed                                       |
| `cargo clippy --all-targets -- -D warnings` | Passed                                       |
| `cargo test`                                | Passed: 41 tests                             |

Windows process-termination tests require execution outside the tool sandbox; sandboxed taskkill fails. The full suite passed with that access.

## Live Windows desktop

Started the actual Tauri app with `pnpm app:dev`, retaining the existing unsaved user document and creating separate test tabs.

- Ran `name = input("Name: "); print("Hello", name)`, entered `Ada`, and observed `Hello Ada` and successful completion.
- Ran `while True: pass` in Shell, submitted a blank line, interrupted with Ctrl+F2, and observed `Stopped` plus Restart shell.
- Ran `print(1 / 0)` and observed the traceback, highlighted source line, and “Dividing by zero” explanation.
- Visually inspected Latte light and Mocha dark editor/output/controls.

These are smoke checks, not exhaustive manual coverage of every view. Document ownership, draft retention, debugger behavior, and output timing also have regression tests.

## Dependency scans

- `pnpm audit --prod --json`: no reported advisories (122 dependency entries).
- `pnpm audit --json`: one high-severity development dependency advisory, [GHSA-vfj7-8cjw-p6xm](https://github.com/advisories/GHSA-vfj7-8cjw-p6xm), affecting `braces@3.0.3` through shadcn/fast-glob. The registry reports no published patched version. This remains unresolved.
- `cargo audit --json`: 475 packages, no entries in its vulnerability list. This does not mean a clean scan: it also reports GLib `0.18.5` unsoundness [RUSTSEC-2024-0429](https://rustsec.org/advisories/RUSTSEC-2024-0429.html), plus unmaintained `proc-macro-error`, `zbus_names`, `zvariant`, and `zvariant_derive`. These transitive dependency warnings remain unresolved. No unsupported dependency overrides were introduced.

## Platform limits

Linux Python was exercised under Ubuntu WSL. That environment has neither Node nor Cargo installed, so the complete Linux build and desktop suite was not run. No local macOS environment is available. Hosted CI was not triggered because publishing the branch was declined. Windows installers, macOS/Linux desktop windows, and release packaging remain unverified.
