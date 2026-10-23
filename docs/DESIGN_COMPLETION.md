# Design completion review

October 20, 2026

## Brief and scope

Keep PyDE a calm, beginner-friendly Python workspace. Preserve the existing Mac-style surfaces,
theme choices and code/output hierarchy. Make settings understandable, keyboard navigation
discoverable, and program status accurate. This pass refines the existing app rather than adding
features or replacing its design.

## Changes

- Settings accent choices wrap at narrow widths and large interface sizes. Keyboard focus uses a
  background around the color, distinct from the selected color's circle and check.
- Settings explains that the Python path requires **Test and save**; text size explains which
  surfaces it changes.
- Output is explicitly keyboard-focusable and named. The editor describes **Escape, then Tab**
  for moving focus out while retaining Tab indentation.
- Assistant distinguishes starting, running and failed programs from idle.
- Shell, package and end-of-input help accurately describe their current behavior.

## Review decisions

| Review    | Decision                    | Evidence and boundary                                                                                                                                           |
| --------- | --------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Visual    | Pass for the Settings fixes | Latte focus differs from selection; Latte/Mocha narrow 200% layouts wrap and keep Done visible.                                                                 |
| Copy      | Pass for reviewed flows     | Source/caller review and five rendered Assistant state tests; no new factual claims.                                                                            |
| Usability | Pass for implemented fixes  | Browser editor Tab/escape, focusable Output, scaling, and desktop Run/input. This is an expert review, not participant research or accessibility certification. |

## Runtime evidence

- Chromium: Latte Settings at 100%; Latte and Mocha Settings at 413px width and 200%.
  Accent grid width and scroll width both 193px, with two 72px columns. Done stays inside the viewport.
- Chromium: main workspace at 760px width and 200%; status controls remain inside the viewport.
- Chromium: Tab inserts four spaces; Escape followed by Tab leaves the editor. Output receives
  focus and exposes its accessible name and `tabIndex=0`.
- Windows desktop launched with `pnpm app:dev`: F5 starts a real Python program, input accepts
  `Sam`, and the program prints `Hello, Sam` and finishes.
- Mechanical design scan: no findings in the changed UI files.
- Quality gates: format/lint/types and UI build passed; 240 frontend, 71 Python and 55 Rust tests
  passed; Rust formatting and Clippy passed.

Screenshots in `screenshots/design-completion/` show the reviewed Settings states.

## Remaining acceptance checks

Computer Use was stopped with the physical Escape key. Desktop interaction stopped immediately.
The following are not signed off by this pass:

- Native Stop, error recovery and unsaved-close Cancel after these changes.
- Sustained Output focus appearance and Page Up/Home scrolling with long output.
- Screen-reader announcements and native macOS/Linux interaction.
- A complete current normal/error visual comparison across desktop themes.

The reported signoffs cover the implemented fixes. Full-app accessibility and workflow acceptance
remains incomplete until these checks are performed.
