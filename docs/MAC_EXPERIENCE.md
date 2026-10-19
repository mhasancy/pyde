# Mac app experience

PyDE keeps its beginner-focused editor and theme choices while adopting desktop conventions.
It should feel calm, readable, and predictable. Native macOS behavior takes priority over decorative
imitations where the platform provides it.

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

The Windows development window was tested with an isolated WebView profile, separate from the learner's
normal session. Run, interactive input, loop interruption, a division-by-zero explanation, full screen,
and cancelling the unsaved-changes sheet were exercised. Desktop Settings exposed a missing cross-window
theme update; explicit preference events now synchronize theme, interface size, and editor/output size,
and initialize newly opened Settings. A running Shell retains its unfinished expression across repeated
keyboard tab changes without taking focus away from the tab strip.

An isolated Edge browser check exercised Latte and Mocha at 100% and 200% interface size, the Settings
dialog, menu and tab arrow keys, file-tab Home/End and Ctrl+Tab, the view rail, panel-size restoration,
and reduced motion. Both themes completed without runtime errors. Contrast tests cover all 90 themes.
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
