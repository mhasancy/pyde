# Mac app experience

PyDE keeps its beginner-focused editor and theme choices while adopting desktop conventions.
It should feel calm, readable, and predictable. Native macOS behavior takes priority over decorative
imitations where the platform provides it.

For v0.1.0, the desktop integration and design changes are merged, along with the later tab-history,
script/Shell control and output-memory fixes. The [current verification summary](REVIEW_VERIFICATION.md)
and [release notes](releases/v0.1.0.md) track the release state. The checks below are dated evidence;
they do not replace the remaining real-Mac checks.

## Implemented

- Native macOS application menus, traffic lights, system editing actions, Settings, window close,
  Dock reopening, and a separate guarded Quit action.
- Platform shortcuts, connected menu state, arrow-key navigation, file-tab Home/End and Ctrl+Tab,
  a keyboard-accessible view rail, and preserved Shell/input drafts when switching output tabs.
- System UI fonts on macOS, SF Mono/Menlo for code there, bundled Inter/JetBrains Mono fallbacks,
  scalable interface text, and matching editor/output text size.
- Shared short motion timings, contextual sheets, pressed controls, reduced motion, opaque materials
  when requested, and readable theme colors including Run/Stop hover and pressed states.
- Remembered views and panel proportions, plus initial window fitting inside the display's work area.

## Verification

### Consistent design across platforms, October 20, 2026

The follow-up replaces the large Settings section pills with a compact sidebar and grouped rows.
Choose **Settings > Appearance > macOS appearance > Apply** to restore both neutral palettes and
the blue accent together. Existing preferences remain selected until Apply is chosen; the preset
preserves light/dark/system mode and other settings.

Icon controls, file/output tabs, view controls, inputs, menus, sheets, notifications and editor
search/completion surfaces share the same tokens. Menus scroll within the available height; scrollbars
are slim and theme-aware. Controls use 100 ms state changes, popovers 160 ms, dialogs/sheets 220 ms
and exits 100 ms. This is a shared motion vocabulary, not a measured match to macOS physics.

Windows now requests native Mica for the main and Settings windows. Its transparent webview uses
a strong chrome tint to remain readable when that effect is unavailable. macOS retains native
Liquid Glass and its older-system fallback; Linux retains opaque themed surfaces. Native file
pickers, desktop menu placement, minimize/full-screen transitions and wheel/trackpad physics remain
host-dependent. Mica and CSS blur do not reproduce Apple Liquid Glass.

File tabs and window closes share the Save / Don't save / Cancel sheet. Failed or cancelled saves
keep the work open, and edits made during a pending save are retained. Close All stops on cancellation.
Package removal uses a matching confirmation. Cancelling returns focus to the original control or editor,
and confirmation text remains stable during the exit animation.

Verified in an isolated Windows development profile:

- Neutral light/dark, Latte and Mocha; appearance preset and cross-window preference synchronization.
- Starter program Run and both input prompts, loop Stop, and division-by-zero help.
- Settings vertical arrow-key navigation; 200% scaling at normal and minimum window widths;
  all accent choices remain reachable and Done stays visible. The minimum-width capture is 413×622
  including the visible frame, from a window configured with a 420 logical-pixel minimum.
- Escape dismisses an open Settings picker without closing Settings.
- Enter cancels the save sheet; typing then resumes in the editor. Escape cancels a window close
  and keeps unsaved work open. Escape cancels package removal
  and focuses the original Uninstall button while keeping Manage packages open. No package was removed.

Final local checks passed: formatting/lint/types, production UI build, 199 frontend tests, 71 Python
tests, Rust formatting, Clippy with warnings denied and 55 Rust tests. The Python/Rust process suites
needed normal local filesystem/process access; the restricted sandbox could not run their temp-file checks.
The independent finish review scored the four reported findings resolved (Settings Escape, narrow scaling,
edits during saves, confirmation focus). Its verdict covers those fixes.

All ten hosted CI jobs passed for implementation commit `62527f0` on
[PR #13](https://github.com/mhasancy/pyde/pull/13): UI checks/tests/build, the Python 3.10/3.13 runner
matrix and desktop checks on Windows, macOS and Linux. See the [completed run](https://github.com/mhasancy/pyde/actions/runs/39375035957).

See [the capture guide](screenshots/README.md#consistent-design-implementation) for dated Windows evidence
and [DESIGN.md](../DESIGN.md) for the implemented system. Mac/Linux runtime, OS accessibility settings,
screen readers, trackpads and exact motion/material fidelity still need device checks. No percentage
of native fidelity is claimed.

### Golden Gate design implementation, October 20, 2026

The shared controls now use compact capsule buttons and tabs, consistent field borders, rounded material
popovers, and separate dialog/sheet motion. Settings has an icon toolbar and grouped choices. The save
sheet puts the app mark above the question and initially focuses Cancel. Editor completions, search
controls, Notes, program arguments, notifications and assistant headings follow the same design.

New installations start with neutral macOS light/dark surfaces and a blue accent. Existing saved palettes
stay selected; at this earlier stage, **Settings > Look > macOS** under each color mode selected the defaults.
Contrast tests cover all 120 palette/accent combinations, including neutral controls and menu selections.

The installed Tauri runtime provides native regular Liquid Glass on macOS 26+, interactive behavior on
macOS 27+, and a sidebar material fallback on earlier Macs. The main and Settings windows share that
configuration. The webview reveals it only in window chrome; code and output keep solid backgrounds.
Windows and Linux retain themed fallbacks. See [Tauri's window-effect configuration](https://v2.tauri.app/reference/config/#windoweffectsconfig).

The Windows development window was checked with a separate app identifier and fresh storage. Run and both
starter-program input prompts, loop Stop, a division-by-zero explanation, neutral light/dark Settings,
Latte and Mocha, 200% Settings scaling, keyboard tab navigation, text-field focus, menus, About, the save
sheet and Cancel via Enter all passed. CodeMirror completion and search controls were also inspected.
Local checks passed: 181 frontend tests, 63 Python tests, 52 Rust tests, formatting, lint/types, UI build and
Clippy. All 10 hosted CI jobs passed on pull request #8, including macOS, Windows and Linux desktop builds.
Restricted-environment filesystem/socket failures were resolved by rerunning the process tests
with normal local access. Reduced motion/transparency and increased contrast were reviewed in source;
OS accessibility toggles and native macOS materials still need the device checks below.

Windows screenshots from the Golden Gate design verification (before the later workflow fixes):

| Neutral dark                                                | Settings in neutral light                                     |
| ----------------------------------------------------------- | ------------------------------------------------------------- |
| ![Neutral dark workspace](screenshots/golden-gate-dark.jpg) | ![Light Settings](screenshots/golden-gate-settings-light.jpg) |

| Mocha error explanation                                       | Save sheet                                                        |
| ------------------------------------------------------------- | ----------------------------------------------------------------- |
| ![Mocha error explanation](screenshots/golden-gate-mocha.jpg) | ![Save sheet with Cancel](screenshots/golden-gate-save-sheet.jpg) |

The [screenshot guide](screenshots/README.md) links the current v0.1.0 captures and explains their scope.

### Earlier desktop integration checks

The Windows development window was tested with an isolated WebView profile, separate from the learner's
normal session. Run, interactive input, loop interruption, a division-by-zero explanation, full screen,
and cancelling the unsaved-changes sheet were exercised. Desktop Settings exposed a missing cross-window
theme update; explicit preference events now synchronize theme, interface size, and editor/output size,
and initialize newly opened Settings. A running Shell retains its unfinished expression across repeated
keyboard tab changes without taking focus away from the tab strip.

An isolated Edge browser check exercised Latte and Mocha at 100% and 200% interface size, the Settings
dialog, menu and tab arrow keys, file-tab Home/End and Ctrl+Tab, the view rail, panel-size restoration,
and reduced motion. Both themes completed without runtime errors. At that point, contrast tests covered all 90 themes.
Automatic appearance was checked through light/dark media changes; native chrome releases its forced
theme when Same as my computer is selected.
Native-menu and lifecycle tests cover routing, focused Settings, disabled/checked commands, editor-only
accelerators, queued menu failures, Cancel, save failures, repeated close requests, and listener cleanup.
Inverting the close guard made five safety tests fail; restoring it made them pass.
All required local checks passed: formatting, lint/types, UI build, 180 frontend tests, 63 Python tests,
Rust formatting, Clippy with warnings denied, and 51 Rust tests.
All 10 hosted CI jobs also passed, covering desktop checks on Windows/macOS/Linux and runner tests
with Python 3.10 and 3.13 on those platforms.

## Remaining device checks

The system menu, native traffic lights, Dock reopening, and macOS window transitions still require a real
Mac. Hosted macOS builds check compilation and tests, but cannot establish how those interactions feel.
VoiceOver, screen-reader announcements during output, display scaling across monitors, and trackpad
behavior also need device testing. A short session with Mac users is needed before claiming the app
feels native in every respect.

The implementation follows Apple's guidance on
[menus](https://developer.apple.com/design/human-interface-guidelines/menus),
[settings](https://developer.apple.com/design/human-interface-guidelines/settings),
[motion](https://developer.apple.com/design/human-interface-guidelines/motion), and
[accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility).
