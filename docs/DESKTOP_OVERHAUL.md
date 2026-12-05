# Desktop overhaul

## Progress and recovery

Work began from `gpui-rebuild` at `fe2ca3a` on a new local branch, `feat/professional-desktop-overhaul`. The tracked tree was clean. The existing agent configuration, graph and master prompt were untracked and excluded from commits. The starting commit can be opened in a separate worktree for comparison. To roll back a deployed change, build the previous revision. Learner files are independent of the checkout.

| Phase | Evidence and next action |
| --- | --- |
| 0 · Protection | Dedicated branch created and original ref retained. |
| 1 · Audit | Captured both themes from the real Windows renderer. Inspect interactive states and collect a repeatable timing sample. |
| 2 · Architecture | Retain Rust, GPUI Kit, platform fonts, bundled JetBrains Mono, native file dialogs and the separate Python runner. |
| 3–6 · Interface | Rework the workspace, panel navigation, shared controls, settings and constrained layouts. |
| 7–9 · Integration | Check platform packaging, keyboard access and repeated rendering work. |
| 10–12 · Delivery | Run the native gallery and the workspace checks, compare measurements and record platform gaps. |

## Audit and design decisions

The default Windows workspace shows the same lightbulb in a dedicated 48-pixel rail, the Assistant header and its empty state. The sole rail item takes space from the editor even when there is no other view to select. The file tab, toolbar, console header and status bar use different glyph proportions. The kit reapplies its own icon size inside a button. Increasing the source icon size alone cannot reliably change its painted size. The settings form puts fixed-width controls beside a shrinking label. The output and views use fixed split sizes.

The interaction inventory includes editing and file recovery, syntax help, search and replace, run and debug, Output and Shell, fourteen optional views, interpreter and package tools, feedback, help, updates, native dialogs and settings. See [the feature inventory](PARITY.md). Existing screenshots also cover run, debug, input and menu states under both themes. Fresh baseline captures are [Light](screenshots/overhaul/before/light.png) and [Dark](screenshots/overhaul/before/dark.png).

The native renderer already draws both themes and exposes semantic buttons and tabs in its desktop test. A webview migration would replace the editor, menus and accessibility integration together. Separate native UI implementations would multiply the work of verifying each workflow. Both options would retain the same need to fix control geometry and navigation. This branch refines the existing renderer and keeps the file format and process boundary.

Taste-skill informs the common edges, type hierarchy, quiet interaction feedback and removal of redundant ornament. The real editor and output supply the visual material. Reference criteria include readable 12-pixel secondary text, 14-pixel body text, visible keyboard focus and prioritising commands when width is limited. [Windows type guidance](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography) · [Apple toolbar guidance](https://developer.apple.com/design/human-interface-guidelines/toolbars) · [Slack keyboard navigation](https://slack.com/help/articles/201374536-Slack-keyboard-shortcuts)
