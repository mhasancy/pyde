# Mac appearance reassessment — October 20, 2026

Target: `src/App.tsx` and the complete desktop interface.

**Status:** the assessment below records the app before the subsequent implementation. The authorized
follow-up now includes shared control/material refinements, grouped Settings, the complete appearance
preset, Windows Mica configuration, shared save/package confirmations and verified keyboard fixes.
See [the implementation and verification record](MAC_EXPERIENCE.md#consistent-design-across-platforms-october-20-2026)
and [the design system](../DESIGN.md). Exact macOS fidelity on all platforms remains unverified;
the original checklist is retained as the reference and remaining device-test plan.

Method: independent visual and implementation assessments, current source, five saved Windows screenshots, and Apple's macOS 27 update notes. The screenshots cover neutral dark, light Settings, a save sheet, Latte and Mocha. Earlier design captures do not establish later workflow behavior.

Verdict: coherent Mac-inspired styling and substantial native integration; the complete native macOS 27.0.1 experience is not established.

## Clarified cross-platform target

The user requires the Mac design and experience on Windows and Linux too, including menus, sheets, scrolling, window transitions and glass. This is stricter than adopting platform conventions. Against this target, the current app does not yet pass.

Confirmed gaps: native Liquid Glass is configured only for Mac; other platforms have opaque window backgrounds. Fonts differ by platform. Mac uses native system menus while other platforms use an in-window menu. Scrolling uses browser/Radix behavior, with no demonstrated match to Mac trackpad physics. Window minimize/full-screen actions delegate to the host window manager. Sheets and popovers use custom CSS presentation on all platforms.

A shared visual implementation can bring app-owned surfaces and transitions closer together. Host window animations, desktop-wide menu placement and compositor materials cannot be guaranteed identical across operating systems by app CSS. Tauri documents Liquid Glass as macOS-specific, and Apple instructs developers not to bundle its system fonts. These constraints must be reflected in acceptance criteria rather than hidden by a claim of 100% fidelity.

Installed taskbar apps could supply reference interactions but were not accessible: the available desktop inventory exposed no native apps. No UI changes were made in this assessment.

References: [Tauri effects configuration](https://v2.tauri.app/reference/config/), [Apple system-font guidance](https://developer.apple.com/documentation/technologyoverviews/fonts).

## Installed-app inspection

The Windows Computer Use connection succeeded on the follow-up inspection. The earlier unavailable-access statement applied to the browser connection, not this separate Windows connection.

Observed directly:

| App            | Inspected                                                  | Useful evidence                                                                                                                                                                                                                                                                                 |
| -------------- | ---------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Installed PyDE | Workspace, File menu, Look and Editor sections of Settings | Current preferences use Mocha and a cyan accent. Large capsule section navigation and repeated pill groups give navigation and preference choices similar visual weight. File menu has custom rounded presentation and aligned shortcuts. Window and content surfaces are predominantly opaque. |
| Agency Agents  | Workspace, Settings, list scrolling                        | Section navigation is distinct from preference controls. Scrollable list content moves while its surrounding navigation remains fixed. The Windows title/menu bars and custom web content show why cross-platform consistency needs deliberate treatment.                                       |
| Antigravity    | Main window                                                | Compact sidebar and restrained neutral surfaces separate navigation, content and actions. No detailed interaction test: the app subsequently entered its updater.                                                                                                                               |
| Notepad        | Empty editor window and surrounding chrome                 | Tabs, toolbar and status information form distinct bands. This is a Windows reference for hierarchy, not a Mac design reference. Settings interaction could not be completed reliably.                                                                                                          |

No app preferences or document contents were edited. Focused-window actions became unreliable while user input was detected; Notepad also reported unavailable input geometry/minimized-window state. No installer actions were taken. Screenshots expose endpoint states, not reliable animation duration, frame pacing or trackpad physics. These observations cannot certify Mac equivalence.

## Prioritized implementation checklist

This is proposed work, not completed implementation.

1. **Capture the real Mac reference.** Record macOS 27.0.1 light/dark examples for an editor, Settings, menus, sheets, inactive windows and scrolling. Record interactions as well as stills. Use native Mac references to resolve exact proportions and behavior; installed Windows apps only inform desktop consistency.
2. **Make the intended appearance reproducible.** Keep neutral macOS light/dark and a restrained blue accent as the main preset. Provide a deliberate way for existing users to return to that whole preset without silently replacing saved preferences. Optional palettes remain explicit departures from the reference.
3. **Unify window chrome and layout.** Align title bars, toolbar grouping, traffic-light placement, active/inactive states, file tabs, splitters and status bars. Cover both main and Settings windows, full screen, narrow widths and display scaling. Preserve working keyboard and window controls.
4. **Define materials across platforms.** Give title bars, sidebars, popovers and sheets a shared tint, opacity, edge treatment and depth. Use host effects only where supported. Build and verify the Windows/Linux fallback rather than assuming CSS blur can sample the desktop. Keep code/output readable and honor reduced transparency and increased contrast.
5. **Tune typography and icons.** Measure text size, weight, baseline, line height, truncation and icon optical size across OSes. Use Apple system fonts where available and an appropriately licensed alternative elsewhere. Unify icon treatment across primary and secondary views without bundling restricted Apple assets.
6. **Rework Settings hierarchy.** Separate section navigation from form controls, using a compact toolbar or sidebar grounded in the Mac reference. Replace the repeated large pill treatment with aligned preference rows and grouped controls. Preserve scale support, keyboard selection and immediate cross-window synchronization.
7. **Finish shared controls.** Tune buttons, checkboxes, select menus, text fields, segmented controls, tabs, tooltips and notifications as one system. Verify hover, pressed, disabled, checked, focus and inactive-window states; capsule shapes should match the reference role rather than every control.
8. **Complete menus and sheets.** Match menu insets, selection, shortcut columns, submenu placement and dismissal. Match sheet attachment, scrim, button ordering, focus restoration and open/close motion. Retain save protection. Enumerate file pickers, print and other system-owned dialogs as platform-dependent surfaces before choosing any replacement.
9. **Unify app-owned motion.** Cover menus, sheets, dialogs, tabs, panel reveal, Settings and notifications, including interruptions and reduced motion. Review on real hardware with recordings. Host minimize/restore/full-screen animations require separate platform validation; CSS timing tokens cannot replace the window manager.
10. **Polish scrolling and resizing.** Match scrollbar size, hover/auto-hide, horizontal tab overflow, stable headers and panel boundaries. Test mouse wheels and trackpads at multiple display scales. Preserve native momentum and keyboard navigation; do not add wheel interception merely to simulate a Mac.
11. **Carry the system through the whole app.** Inspect editor completion/search, Run/Stop/input, Shell, Assistant, every view, errors, unsaved changes, empty/loading states, About and Settings. Cover content extremes and long names as well as the initial screen.
12. **Use a cross-platform finish gate.** Compare the same fixture workspace on Mac, Windows and representative Linux environments in light/dark, scaled UI, active/inactive windows and accessibility modes. Run the repository checks and desktop workflows. Have Mac users try the Windows/Linux builds; record mismatches instead of assigning an unsupported fidelity percentage.

The implementation order is reference and acceptance criteria, shared tokens/materials/chrome, controls and Settings, interaction/motion/scrolling, then whole-app verification. The requested outcome remains a Mac experience everywhere; host-controlled rendering and behavior are explicit constraints to verify, not completed work.

## Apple open-source distribution check

The [macos-265 release manifest](https://github.com/apple-oss-distributions/distribution-macOS/blob/macos-265/release.json), read through the public GitHub API/raw endpoint on October 20, identifies the release as macOS 26.5 and lists 171 component projects. The distribution pins those components, including xnu, system libraries, WebKit, Objective-C runtime and Chess. It is not the complete macOS UI source. AppKit, SwiftUI, QuartzCore/Core Animation, WindowServer/SkyLight and Liquid Glass are not supplied as implementation projects in this manifest.

The published [Chess board view](https://github.com/apple-oss-distributions/Chess/blob/6b3de1f4f307f265b09720f0aa53689248c67a29/Sources/MBCBoardView.h) subclasses NSOpenGLView: it is an example of code using native Mac UI classes, not a portable implementation of those classes. WebKit is useful browser-engine source but does not provide the complete macOS desktop controls and window effects.

Opinion: do not make porting this distribution a prerequisite for the PyDE design work. Use Apple's [AppKit design walkthrough](https://developer.apple.com/videos/play/wwdc2025/310/) and [macOS 27 design updates](https://developer.apple.com/videos/play/wwdc2026/289/) as behavioral references, keep supported native integration on Mac, and implement the app-owned appearance consistently on other platforms. The 26.5 source release does not replace the original macOS 27 target; Apple documents further sidebar, interaction and concentric-corner changes in 27.

Scope: checked release metadata, all published project names and representative Chess UI declarations. Did not clone or build the distribution or audit every component/license. No Apple source was copied into PyDE.

## Findings

- Typography uses Apple system fonts on Mac and Inter/JetBrains Mono elsewhere. This is appropriate platform handling, but Windows typography is not an exact Mac match.
- Native menus, traffic lights, Settings window and Liquid Glass configuration are present. Their actual rendering and interactions need a Mac device check.
- Settings repeats large capsule navigation and smaller segmented controls, giving navigation and preferences similar visual weight. This remains recognizably custom styling.
- Dialogs, sheets, fields and popovers use shared custom web components. Their shape and CSS transitions support the aesthetic but do not by themselves establish system-equivalent behavior.
- Motion uses shared 100–220 ms timings, scale/translate/fade animations and reduced-motion handling. No live animation fidelity verdict is possible from still screenshots.
- Neutral macOS palettes best support the target. Catppuccin and PyLabs intentionally retain another visual identity.

The next decisive check is the full app on macOS 27.0.1: neutral light/dark, active/inactive windows, glass appearance settings, menu and sheet transitions, Settings, completion/search, scrolling, full screen, Dock reopening, keyboard navigation and VoiceOver. Compare representative controls with native apps and observe a short session with Mac users.

## Evidence and limits

- Source: `src/index.css`, `src/components/ui/dialog.tsx`, `src/features/workspace/preferences-dialog.tsx`, `src/features/files/unsaved-dialog.tsx`, `src-tauri/tauri.macos.conf.json`, and `docs/MAC_EXPERIENCE.md`.
- Visual assessment and detector/source assessment ran independently. Detector returned zero findings; that is not a native-fidelity test.
- No critique ignore file was present. Browser inspection of localhost:1420 failed with ERR_CONNECTION_TIMED_OUT; no overlay was injected. The temporary preview server was stopped. No temporary image files were created.
- No UI implementation was changed and no regression suite was rerun. Actual Mac materials, motion and accessibility remain unverified. No numerical fidelity score is assigned.
- Follow-up questions skipped: the user requested a verdict, not implementation choices.

Apple references: [macOS 27 updates](https://support.apple.com/en-us/127257), [materials](https://developer.apple.com/design/human-interface-guidelines/materials), [typography](https://developer.apple.com/design/human-interface-guidelines/typography).
