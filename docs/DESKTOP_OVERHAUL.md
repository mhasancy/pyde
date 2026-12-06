# Desktop overhaul

## Delivery and recovery

Work began from `gpui-rebuild` at `fe2ca3a` on a new local branch, `feat/professional-desktop-overhaul`. The tracked tree was clean. The existing agent configuration, graph and master prompt were untracked and excluded from commits. The starting commit can be opened in a separate worktree for comparison. To roll back a deployed change, build the previous revision. Learner files are independent of the checkout.

| Phase | Result |
| --- | --- |
| 0 · Protection | Dedicated branch created and original ref retained. |
| 1 · Audit | Captured 46 real Windows frames across both themes, including each dock view and eight dialogs. UI Automation identified the editor, file tabs, menus and Run. |
| 2 · Architecture | Retain Rust, GPUI Kit, platform fonts, bundled JetBrains Mono, native file dialogs and the separate Python runner. |
| 3–6 · Interface | Revised both palettes, glyphs, toolbar controls, navigation, form rows and dialogs. The gallery includes standard and compact windows. |
| 7–9 · Integration | Verified panel dragging, arrow-key resizing, window restoration, the Windows installer lifecycle and a shared analysis result for each editor check. Added a Debian package recipe. |
| 10–12 · Delivery | Reviewed the before and after galleries, ran all 238 tests, checked formatting and lint, and compared two builds on the same Windows desktop. Native macOS and Linux verification remains open. |

## Audit and design decisions

In the original Windows workspace the Assistant lightbulb appeared in a dedicated 48-pixel rail, the panel header and the empty state. Hiding the rail when Assistant is the only open view gives those 48 pixels back to the editor. The title-band Run button also appeared detached from the active file. It now sits on the file strip and changes to Stop during a run.

The kit applied its own size to icons inside buttons, giving the toolbar, file tabs and output controls different proportions. Explicit child glyph sizes now preserve the intended weight independently of the button target. The narrow settings form used to squeeze its label alongside fixed-width controls. It now stacks the controls and keeps the confirmation buttons visible as the body scrolls. The typography, palette and component dimensions are in [the design guide](DESIGN.md).

The interaction inventory includes editing and file recovery, syntax help, search and replace, run and debug, Output and Shell, fourteen optional views, interpreter and package tools, feedback, help, updates, native dialogs and settings. See [the feature inventory](PARITY.md). Existing screenshots also cover run, debug, input and menu states under both themes. Fresh baseline captures are [Light](screenshots/overhaul/before/light.png) and [Dark](screenshots/overhaul/before/dark.png).

The native renderer already draws both themes and exposes semantic buttons and tabs in its desktop test. A webview migration would replace the editor, menus and accessibility integration together. Separate native UI implementations would multiply the work of verifying each workflow. Both options would retain the same need to fix control geometry and navigation. This branch refines the existing renderer and keeps the file format and process boundary.

Taste-skill informs the common edges, type hierarchy, quiet interaction feedback and removal of redundant ornament. The real editor and output supply the visual material. Reference criteria include readable 12-pixel secondary text, 14-pixel body text, visible keyboard focus and prioritising commands when width is limited. [Windows type guidance](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography) · [Apple toolbar guidance](https://developer.apple.com/design/human-interface-guidelines/toolbars) · [Slack keyboard navigation](https://slack.com/help/articles/201374536-Slack-keyboard-shortcuts)

## Windows gallery and interaction checks

| Workflow | Original | Updated |
| --- | --- | --- |
| Workspace | [Light](screenshots/overhaul/before/light.png) · [Dark](screenshots/overhaul/before/dark.png) | [Light](screenshots/overhaul/after/light.png) · [Dark](screenshots/overhaul/after/dark.png) |
| Options | [Light](screenshots/overhaul/before/light-settings.png) · [Dark](screenshots/overhaul/before/dark-settings.png) | [Light](screenshots/overhaul/after/light-settings.png) · [Dark](screenshots/overhaul/after/dark-settings.png) · [Compact at 200%](screenshots/overhaul/after/compact-settings.png) |
| Programs | [Earlier workflow screenshots](screenshots/) | [Explained error](screenshots/overhaul/after/light-error.png) · [Paused debugger](screenshots/overhaul/after/dark-debug.png) · [Shell result](screenshots/overhaul/after/light-shell.png) |
| Small window | Fixed splits | [Code](screenshots/overhaul/after/compact-200.png) · [Waiting for input](screenshots/overhaul/after/compact-input.png) · [Views](screenshots/overhaul/after/compact-views.png) |

The baseline contains 46 native frames. The updated gallery contains 72, covering both themes, all 14 dock views, the theme menu, nine dialogs and real Python workflows. At 720 × 460 the window switches between Code, Console and Views. At each of the five interface scales from 100% to 200%, the gallery checked that Run and the active tab stayed in view. At 200% a program requested input, accepted a typed answer, requested another and stopped from the console. A separate check cancelled a run during launch.

The window test moved both dividers by dragging and using arrow keys. It closed a resized 920 × 600 window, reopened it through the production entry point and asserted its window and divider geometry. Windows UI Automation found the editor and button roles, file tab, Run action and both named separators. Contrast tests cover syntax, supporting text, selected controls and the focus ring. The gallery uses the app's reduced-motion setting for reproducible captures.

## Performance

The debug harness calls the production window entry point with a fresh in-memory session. The initial audit measured a 351 ms median from Rust main to the first workspace frame. It set investigation thresholds of 425 ms for that median and 15 MiB of additional working set. The table gives the subsequent side-by-side comparison on Windows x64, build 26300. Five launches of each build alternated on the same machine.

| Measure | Original | Updated |
| --- | ---: | ---: |
| First workspace frame, median of five | 352 ms | 355 ms |
| First workspace frame, five samples in order (ms) | 341, 352, 353, 352, 346 | 356, 355, 355, 353, 350 |
| Process working set | 100.91 MiB | 102.50 MiB |
| Private process memory | 70.27 MiB | 70.94 MiB |
| Process CPU during five idle seconds | 140.625 ms | 109.375 ms |
| Resize until the Run button moved in UI Automation, median of 12 | 9.7 ms | 9.3 ms |
| Slowest of the 12 resize observations | 18.5 ms | 12.9 ms |
| Process CPU during the 12 resizes | 140.6 ms | 125.0 ms |
| Stripped release executable | 14,213,632 bytes | 14,249,472 bytes |

Both builds met the launch threshold. An earlier independent set of five alternating starts produced a 358 ms median for each build. In the final run, working set grew by 1.59 MiB and the release executable grew by 35,840 bytes. For the resize check, the script alternated the window width by 120 pixels and polled the toolbar button's accessible position. Those times include polling overhead. The idle CPU figures are single observations. Cold-boot startup, GPU utilization, display frame pacing, keystroke latency and long-running memory use remain unmeasured.

The editor previously did extra analysis to populate the code views. One completed live check now supplies the diagnostics, outline, TODO items and program tree. A regression test checks that all four come from that result. The launch benchmark measures a different path and cannot quantify the editing speedup.

## Verification and release status

| Environment | Evidence and outstanding checks |
| --- | --- |
| Windows x64 | Formatting and Clippy passed with warnings treated as errors. All 238 tests passed, including 99 app tests, 133 core unit tests and six core integration tests. The native gallery passed. The 6,147,151-byte installer installed in a fresh directory, launched a visible workspace and uninstalled after the window closed. The installed executable matched the release binary by SHA-256. The existing profile files were held read-only for the installer check and retained their original hashes. |
| macOS | The workflows define a native desktop check on `macos-latest` and disk-image builds for Apple silicon and Intel. A native run of this branch is still needed to verify Finder open, menus, Retina rendering and the disk images. |
| Linux | The Debian recipe validates the desktop entry, derives shared-library dependencies and extracts the resulting package for inspection. The X11 workflow runs under Xvfb with software Vulkan. GPUI frame readback is unavailable there. This Windows host has no Linux runtime. Package installation, Wayland, X11 and desktop scaling remain unverified for this revision. |

The Windows scale matrix changes PyDE's interface size. Physical mixed-DPI displays, monitor removal, system display-scale changes, a screen-reader walkthrough and an end-to-end signed update still need separate checks. A unit test exercises placement with an absent display. Publishing an update for existing 0.3.x users also requires a migration decision. [Release notes and packaging instructions](RELEASING.md)

Python execution stays in a child process. Editor checks use static analysis. This branch retains the previous session format and reads layouts that predate saved panel and window dimensions. Tests cover old or damaged layouts, session round trips, failed file writes, stopping a child process and rejection of invalid update signatures. The Windows installer test used a fresh destination. In-place upgrade from a previous release remains a separate release check.

## Branch and implementation

| Commit | Change and relevant files |
| --- | --- |
| `88469a1` | Recorded the baseline and initial design decision. |
| `0fe4dbd` | Preserved native paint assertions on Linux where GPUI cannot read back pixels. See [the desktop harness](../crates/pyde-app/examples/check_desktop.rs). |
| `6e4d05b` | Applied the revised palettes and shared control geometry. See [components](../crates/pyde-app/src/components.rs), [interface tokens](../crates/pyde-app/themes/pyde.json) and [contrast tests](../crates/pyde-core/src/theme.rs). |
| `fb5d6e7` | Added the [Debian package](../packaging/linux/make_deb.sh) and [installer lifecycle checks](../.github/workflows/package.yml). |
| `c437100` | Shared one live analysis between the [document](../crates/pyde-app/src/document.rs) and code views. |
| `2288ee4` | Added [panel resizing](../crates/pyde-app/src/workspace/split.rs), [window placement](../crates/pyde-app/src/platform/mod.rs), compact navigation, the gallery and restoration checks. |
| `7ac444c` | Recorded the paired Windows galleries and added the repeatable startup, memory, UI Automation and resize measurements. |

## Reproduce the Windows checks

Run these commands in PowerShell at the repository root with Rust, the Visual Studio C++ tools and a supported Python interpreter installed. The screenshot harness starts a fresh in-memory workspace and runs the example programs.

```powershell
.\tools\build.ps1 -Args @('fmt', '--all', '--', '--check')
.\tools\build.ps1 -Args @('clippy', '--workspace', '--all-targets', '--', '-D', 'warnings')
.\tools\build.ps1 -Args @('test', '--workspace')
.\tools\build.ps1 -Args @('build', '-p', 'pyde-app', '--example', 'check_desktop')
New-Item -ItemType Directory -Force target/desktop-gallery | Out-Null
& .\target\debug\examples\check_desktop.exe target/desktop-gallery --gallery
.\tools\build.ps1 -Args @('build', '--release', '-p', 'pyde-app')
```

To reproduce the comparison, build the debug `check_desktop` example in a separate worktree at `0fe4dbd`. That revision pairs the original interface with the timer and inspection mode. In the updated worktree, run `.\tools\measure-desktop.ps1 -Baseline <path-to-baseline-exe>` after building the updated example. [Measurement script](../tools/measure-desktop.ps1)

To package the release, run `ISCC.exe /DVersion=0.4.0 packaging\windows\pyde.iss` with Inno Setup 6. The installer appears under `target/package`.
