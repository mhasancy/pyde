---
name: PyDE
description: A calm Mac-style Python workspace for beginners, carried across desktop platforms.
colors:
  primary-light: "#0361c7"
  primary-dark: "#6db2fe"
  content-light: "#ffffff"
  content-dark: "#1e1e1e"
  chrome-light: "#f5f5f7"
  chrome-dark: "#2b2b2b"
  text-light: "#1d1d1f"
  text-dark: "#f5f5f7"
  border-light: "#e5e5ea"
  border-dark: "#353535"
typography:
  body:
    fontFamily: '-apple-system, BlinkMacSystemFont, "Inter Variable", system-ui, sans-serif'
    fontSize: "0.8125rem"
    fontWeight: 400
    lineHeight: "1.125rem"
  title:
    fontFamily: '-apple-system, BlinkMacSystemFont, "Inter Variable", system-ui, sans-serif'
    fontSize: "1rem"
    fontWeight: 600
  label:
    fontFamily: '-apple-system, BlinkMacSystemFont, "Inter Variable", system-ui, sans-serif'
    fontSize: "0.75rem"
    fontWeight: 400
  code-fallback:
    fontFamily: '"JetBrains Mono Variable", ui-monospace, Consolas, monospace'
    fontSize: "15px"
rounded:
  small: "0.5rem"
  control: "0.625rem"
  group: "0.875rem"
  popover: "1rem"
  dialog: "1.5rem"
  capsule: "9999px"
spacing:
  small: "0.5rem"
  row: "0.75rem"
  section: "1.25rem"
  dialog: "1.5rem"
components:
  button-primary:
    backgroundColor: "{colors.primary-light}"
    textColor: "{colors.content-light}"
    rounded: "{rounded.capsule}"
    height: "2rem"
    padding: "0 0.625rem"
  button-secondary:
    backgroundColor: "{colors.content-light}"
    textColor: "{colors.text-light}"
    rounded: "{rounded.capsule}"
    height: "2rem"
    padding: "0 0.625rem"
  input:
    backgroundColor: "{colors.content-light}"
    textColor: "{colors.text-light}"
    rounded: "{rounded.control}"
    height: "2rem"
    padding: "0.25rem 0.625rem"
  settings-group:
    backgroundColor: "{colors.content-light}"
    textColor: "{colors.text-light}"
    rounded: "{rounded.group}"
---

# Design System: PyDE

## Overview

**Creative North Star: "A Mac-style learning workspace"**

Keep the code and its result easy to read. Compact controls, quiet neutral surfaces and a clear blue
selection carry the Mac character through the editor, menus, Settings and confirmations on every desktop.
Preserve beginner-friendly wording, visible keyboard focus and saved preferences.

**Key Characteristics:**

- Opaque code and output, layered chrome and floating controls.
- Compact navigation, grouped preferences and restrained motion.
- A complete neutral appearance preset with optional palette choices.

This records the implemented system, not a claim of exact macOS replication. The source of runtime
values is `src/features/theme/themes.ts`; shape and motion live in `src/index.css`. The frontmatter
shows the neutral light/dark preset after contrast adjustment. Component examples describe light mode;
the sidecar binds their colors to the live theme variables.

## Colors

Blue identifies the primary action, selected navigation and focus. Neutral content, chrome, borders
and text establish hierarchy. Settings groups use the content surface in light mode and the chrome
surface in dark mode. The editor and output keep an opaque content background.

**The Readable Content Rule.** Use semantic theme tokens in components. Preserve the tested 4.5:1
text contrast across all 120 palette/accent combinations; do not copy raw swatch colors into labels.

Catppuccin and PyLabs are supported user choices. The macOS appearance preset resets both palettes and
the accent while retaining mode, interface scale and other settings.

## Typography

The UI uses the Apple system face when supplied by macOS and bundled Inter elsewhere. Code uses
the platform monospace face on Mac and bundled JetBrains Mono elsewhere. Apple fonts are not bundled.
Use the compact body role for controls and fields, label role for secondary information, and title role
for section/dialog headings. Interface size scales from 100–200%; editor/output text size is separate.
Lucide icons share a 1.75 stroke weight.

## Layout

The title/menu/Run band sits above file tabs, editor and output, with a separate view rail and status bar.
Panels scroll within the window; the page itself does not scroll. Preserve splitters and tab state.

Settings keeps its section sidebar and Done footer fixed while the preference pane scrolls. Its sidebar
is 10.5rem wide, shrinking to a labelled-for-accessibility icon rail at a 38rem container width.
Below 28rem, preference labels and controls stack. Accent choices auto-fit into rows; never clip a
choice or the close action at large interface scales.

## Elevation & Depth

Controls have a shallow rim/shadow, menus a soft floating shadow, and dialogs a wider shadow above a
dimmed workspace. Popovers use a tinted 24px blur; sheets share the dialog material and attach below
the title bar. Exact shadow and motion tokens are recorded in `.impeccable/design.json`.

macOS requests native Liquid Glass with an older-system fallback. Windows requests Mica and uses a
strong chrome tint; Linux uses opaque window surfaces. These are platform implementations, not equal
materials. CSS blur samples app content rather than supplying a portable desktop compositor.

**The Content First Rule.** Reduced transparency makes surfaces opaque; increased contrast strengthens
field borders. Reduced motion removes movement and uses brief fades. Host window transitions stay native.

## Shapes

Primary text actions are capsules. Icon buttons, navigation and fields use smaller rounded rectangles;
grouped Settings rows share one enclosing rounded surface. Menus and dialogs use their larger radii.
The save sheet has square attached top corners and rounded lower corners.

## Components

- **Buttons:** a blue primary, lightly raised secondary, quiet ghost and distinct destructive variant.
  Keep disabled states, visible background focus and the small pressed response. Cancel starts focused in confirmations.
- **Inputs and selects:** compact text, a subtle border and visible background focus. Select lists scroll
  within available space. Escape dismisses a picker before its containing window.
- **Navigation:** file/output tabs and the view rail use restrained rounded selections. Settings uses
  a blue selected row. Arrow keys follow the actual horizontal or vertical orientation.
- **Menus:** align labels and shortcuts, bound long lists and preserve submenu/keyboard dismissal.
- **Confirmations:** share app surfaces across platforms. Save failures/cancellation keep work open;
  a slow save cannot discard newer edits. Restore editor/control focus and keep text stable during exit.

## Do's and Don'ts

- **Do** use existing shared components and semantic tokens throughout secondary views.
- **Do** verify neutral light/dark and Latte/Mocha, keyboard access and 200% scaling.
- **Do** keep controls and text legible when native material effects are unavailable.
- **Don't** silently replace saved appearance choices.
- **Don't** bundle Apple fonts or claim Windows Mica is Apple Liquid Glass.
- **Don't** claim exact native motion, accessibility or scrolling fidelity from screenshots alone.
