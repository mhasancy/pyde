# PyDE verification

## Current release checks — October 20, 2026

The review, desktop design and speed/workflow fixes are merged through
[PR #10](https://github.com/mhasancy/pyde/pull/10). All ten hosted checks passed there: frontend checks,
Python 3.10/3.13 on Windows/macOS/Linux, and Rust formatting, Clippy and tests on all three systems.

[PR #11](https://github.com/mhasancy/pyde/pull/11) repeated all ten checks successfully for the release
preparation. [PyDE v0.1.0](https://github.com/mhasancy/pyde/releases/tag/v0.1.0) was published on
October 20, 2026 from `bc8d52fa5b6abb9ac404fcae7e9e4df88345d695`, with the same source tree tested
by that PR. The [Release run](https://github.com/mhasancy/pyde/actions/runs/39334308303) passed all
four platform builds and the checksum job.

All nine release downloads matched `SHA256SUMS.txt`: Windows NSIS/MSI, both Mac DMGs and app
archives, and Linux AppImage/DEB/RPM. Mac app archives contain CPython 3.13 with the expected arm64
or x86_64 executable and its license. The Debian package contains an x86_64 Python executable.
A read-only Windows MSI database check found 3,312 packaged files, including `python.exe`,
`python313.dll`, `_ssl.pyd` and `LICENSE.txt`. This was payload inspection, not an installed-app test.

Release preparation repeated the local Windows gates: formatting/lint/types, 189 frontend tests,
production UI build, 71 Python tests, Rust formatting, Clippy with warnings denied, and 54 Rust tests.
The production JavaScript is approximately 370 KB gzipped. Release packaging and its final evidence
are tracked in [the release guide](RELEASING.md) and [v0.1.0 notes](releases/v0.1.0.md).

A local Windows NSIS installer with standalone CPython 3.13 built successfully (18.03 MiB).
The isolated development window accepted `Ada` and `12`, printed the expected next-year result,
and showed a highlighted ValueError and Assistant help for the sample answer `twelve`.
The top Stop control also ended a live `while True: pass` loop and reported Stopped.
Current Latte/Mocha captures are catalogued in [the screenshot guide](screenshots/README.md).

Release workflow self-checks accepted a new release and a draft retry, and rejected branch runs,
wrong tags, API failures and published releases. Checksum commands were exercised against sample
installer files and verified without including source artwork. A follow-up review found no remaining
release blockers. The completed hosted packaging and download checks are recorded above.

The latest workflow fixes preserve each file's undo/selection/scroll state, keep script controls
independent of Shell, reveal Assistant after debug errors, bound preview work, disable exhausted
tracing, and limit retained output lines. Windows desktop checks and process-family measurements
are recorded in [the speed review](SPEED_REVIEW.md), with raw samples alongside it.

Real macOS/Linux desktop interactions, installed file associations on those systems, screen readers,
and beginner trials remain unverified. Automated builds do not establish those behaviors.

Dependency scans were repeated during release preparation. `pnpm audit --prod` reported no advisories
in 122 production dependency entries. The full pnpm scan still reports the unpatched, development-only
`braces@3.0.3` advisory listed below. `cargo audit` found no entries in its vulnerability list across
475 packages, but still reports GLib unsoundness and the four unmaintained crates below. These warnings
remain open; no dependency overrides were introduced for the release.

## Historical review — October 19, 2026

All twenty main-branch review findings have fixes on `agents/review-fixes`, including the eleven fixes already present before the main review. Three additional findings from the follow-up review were also fixed: cloud-model forwarding, metaclass preview side effects, and discarded warm-process reaping.

## Fixes

- Debugger previews avoid properties and user-defined operators; trace assignments keep their own frame's variables.
- Input, EOF, and Stop use blocking workers; continuous output flushes on a deadline; pip errors retain readable text.
- Tutor requests accept loopback addresses only, disable redirects/proxies, and require an explicitly selected model.
- Closing the final tab creates a different editor identity. Save As, Save Copy, and rename reject another open tab's path.
- Stop controls target the selected Output/Shell process. Document navigation works without a crash report.
- Notes retain drafts across view/file switches. Save note is still required before closing the app.
- Generated graph artifacts are excluded from formatting/linting without modifying those artifacts.
- Debugger events and folder entries now match their TypeScript serialization contracts. Fallback error reports retain every required field.
- Saves use exclusive temporary files and preserve permissions. Instance folders have random names and owner-only Unix permissions.
- Linux Python spawning uses a thread that stays alive with the app. Discarded warm processes are reaped. Missing Python now fails process tests.
- The macOS Debug shortcut honors Command. Package confirmation goes through the backend interface.
- Tutor generation checks the installed model's metadata again and refuses cloud-backed aliases before sending a prompt.

## Automated verification

| Check                                       | Result                                                |
| ------------------------------------------- | ----------------------------------------------------- |
| `pnpm check`                                | Passed: formatting, lint, types; no warnings          |
| `pnpm test`                                 | Passed: 153 tests in 16 files                         |
| `pnpm build`                                | Passed                                                |
| Windows Python tests                        | Passed: 63 tests                                      |
| Linux WSL Python 3.14.4 tests               | Passed: 63 tests                                      |
| `cargo fmt --check`                         | Passed                                                |
| `cargo clippy --all-targets -- -D warnings` | Passed                                                |
| `cargo test`                                | Passed: 48 tests on Windows                           |
| Hosted desktop CI                           | Passed: Linux/macOS 51 Rust tests each; Windows 48    |
| Hosted Python CI                            | Passed: Python 3.10 and 3.13 on Linux, Windows, macOS |

Windows process-termination tests require execution outside the tool sandbox; sandboxed taskkill fails. The full suite passed with that access.

## Live Windows desktop

The earlier eleven-fix verification exercised the actual Tauri app with `pnpm app:dev`, retaining the existing unsaved user document and creating separate test tabs:

- Ran `name = input("Name: "); print("Hello", name)`, entered `Ada`, and observed `Hello Ada` and successful completion.
- Ran `while True: pass` in Shell, submitted a blank line, interrupted with Ctrl+F2, and observed `Stopped` plus Restart shell.
- Ran `print(1 / 0)` and observed the traceback, highlighted source line, and “Dividing by zero” explanation.
- Visually inspected Latte light and Mocha dark editor/output/controls.

This pass started the updated app with an isolated identifier and confirmed the starter program accepted `Ada` and printed `Hello, Ada!` before asking for age. Further desktop input was blocked by the Windows helper reporting a minimized window and detected input, including after refreshing and retrying. Stop, debugger rendering, error rendering, Latte, and Mocha were not rechecked in this pass. Document ownership, draft retention, debugger behavior, and output timing also have regression tests.

## Historical dependency scans

- `pnpm audit --prod --json`: no reported advisories (122 dependency entries).
- `pnpm audit --json`: one high-severity development dependency advisory, [GHSA-vfj7-8cjw-p6xm](https://github.com/advisories/GHSA-vfj7-8cjw-p6xm), affecting `braces@3.0.3` through shadcn/fast-glob. The registry reports no published patched version. This remains unresolved.
- `cargo audit --json`: 475 packages, no entries in its vulnerability list. This does not mean a clean scan: it also reports GLib `0.18.5` unsoundness [RUSTSEC-2024-0429](https://rustsec.org/advisories/RUSTSEC-2024-0429.html), plus unmaintained `proc-macro-error`, `zbus_names`, `zvariant`, and `zvariant_derive`. These transitive dependency warnings remain unresolved. No unsupported dependency overrides were introduced.

## Platform limits at the October 19 review

Linux Python was exercised under Ubuntu WSL. That environment has neither Node nor Cargo installed, so the complete Linux build and desktop suite was not run locally. No local macOS environment is available. Hosted desktop checks passed on Linux, Windows, and macOS, including formatting, Clippy, and Rust tests. The pull request's hosted checks also provide the Python 3.10/3.13 matrix. Windows installers, macOS/Linux desktop windows, and release packaging remain unverified.
