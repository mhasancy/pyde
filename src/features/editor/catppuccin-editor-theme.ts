import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import type { Extension } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { tags as t } from "@lezer/highlight";
import { colorHex, contrastRatio, isDark, type Flavor, type Theme } from "@/features/theme/themes";

/** Preserve syntax hues instead of blending them toward the interface's gray text. */
export function editorInk(flavor: Flavor, hex: string): string {
  const base = colorHex(flavor, "base");
  const text = colorHex(flavor, "text");
  const activeLine = `#${[1, 3, 5]
    .map((start) =>
      Math.round(
        Number.parseInt(base.slice(start, start + 2), 16) * 0.9 +
          Number.parseInt(text.slice(start, start + 2), 16) * 0.1,
      )
        .toString(16)
        .padStart(2, "0"),
    )
    .join("")}`;
  const dark = isDark(flavor);
  for (let step = 0; step <= 20; step++) {
    const mixed = `#${[1, 3, 5]
      .map((start) => {
        const channel = Number.parseInt(hex.slice(start, start + 2), 16);
        return Math.round(channel + (((dark ? 255 : 0) - channel) * step) / 20)
          .toString(16)
          .padStart(2, "0");
      })
      .join("")}`;
    if ([base, activeLine].every((surface) => contrastRatio(mixed, surface) >= 4.5)) return mixed;
  }
  return hex;
}

/**
 * CodeMirror theme following the Catppuccin style guide
 * (https://github.com/catppuccin/catppuccin/blob/main/docs/style-guide.md).
 * Palette hues retain the app's readability adjustments in light and dark modes.
 */
export function catppuccinEditorTheme({ flavor }: Theme): Extension {
  const c = (name: Parameters<typeof colorHex>[1]) => colorHex(flavor, name);
  const ink = (name: Parameters<typeof colorHex>[1]) => editorInk(flavor, c(name));
  const a = ink("lavender");
  const dark = isDark(flavor);

  const view = EditorView.theme(
    {
      "&": { color: c("text"), backgroundColor: c("base"), height: "100%" },
      ".cm-content": { caretColor: c("rosewater") },
      ".cm-cursor, .cm-dropCursor": { borderLeftColor: c("rosewater") },
      "&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground":
        { backgroundColor: `${c("overlay2")}40` },
      ".cm-content::selection, .cm-content ::selection": {
        backgroundColor: `${c("overlay2")}40`,
        color: "inherit",
      },
      ".cm-activeLine": { backgroundColor: `${c("text")}1a` },
      ".cm-gutters": {
        backgroundColor: "var(--chrome)",
        color: ink("overlay1"),
        border: "none",
        borderInlineEnd: "1px solid var(--border)",
      },
      ".cm-activeLineGutter": { backgroundColor: `${c("text")}1a`, color: a },
      ".cm-foldPlaceholder": {
        backgroundColor: c("surface0"),
        border: "none",
        color: c("overlay2"),
      },
      "&.cm-focused .cm-matchingBracket": {
        backgroundColor: `${a}33`,
        outline: `1px solid ${a}80`,
      },
      "&.cm-focused .cm-nonmatchingBracket": { backgroundColor: `${c("red")}33` },
      ".cm-searchMatch": {
        color: c("text"),
        backgroundColor: `${c("teal")}33`,
        outline: `1px solid ${c("teal")}80`,
      },
      ".cm-searchMatch.cm-searchMatch-selected": {
        backgroundColor: `${c("red")}33`,
        outlineColor: `${c("red")}80`,
      },
      ".cm-searchMatch span": { color: "inherit" },
      ".cm-selectionMatch": { backgroundColor: `${c("surface2")}80` },
      ".cm-diagnostic-error": { borderLeftColor: c("red") },
      ".cm-diagnostic-warning": { borderLeftColor: c("yellow") },
      ".cm-diagnostic-info": { borderLeftColor: c("teal") },
      ".cm-lintRange-error": {
        backgroundImage: "none",
        textDecoration: `underline wavy ${c("red")}`,
      },
      ".cm-lintRange-warning": {
        backgroundImage: "none",
        textDecoration: `underline wavy ${c("yellow")}`,
      },
      ".cm-lintRange-info": {
        backgroundImage: "none",
        textDecoration: `underline wavy ${c("teal")}`,
      },
      ".cm-tooltip, .cm-tooltip.cm-tooltip-autocomplete": {
        backgroundColor: "color-mix(in srgb, var(--popover) var(--popover-opacity), transparent)",
        color: "var(--popover-foreground)",
        border: "none",
        borderRadius: "var(--radius-popover)",
        boxShadow: "var(--shadow-popover)",
        fontFamily: "var(--font-sans)",
        fontSize: "var(--text-sm)",
        padding: "0.375rem",
      },
      ".cm-tooltip-autocomplete > ul": {
        fontFamily: "var(--font-mono)",
        fontSize: "var(--text-sm)",
      },
      ".cm-tooltip-autocomplete > ul > li": {
        padding: "0.2rem 0.5rem",
        borderRadius: "0.375rem",
      },
      ".cm-tooltip-autocomplete > ul > li[aria-selected]": {
        backgroundColor: "var(--primary)",
        color: "var(--primary-foreground)",
      },
      ".cm-panels": {
        backgroundColor: "var(--chrome)",
        color: "var(--foreground)",
        fontFamily: "var(--font-sans)",
        fontSize: "var(--text-sm)",
      },
      ".cm-search": { fontSize: "var(--text-sm)", padding: "0.5rem" },
      ".cm-button": {
        backgroundImage: "none",
        backgroundColor: "var(--control)",
        color: "var(--foreground)",
        border: "1px solid var(--control-border)",
        borderRadius: "var(--radius-md)",
        boxShadow: "var(--shadow-control)",
        padding: "0.15rem 0.75rem",
        fontFamily: "inherit",
        fontSize: "var(--text-sm)",
      },
      ".cm-textfield": {
        backgroundColor: "var(--background)",
        color: "var(--foreground)",
        border: "1px solid var(--control-border)",
        borderRadius: "0.5rem",
        padding: "0.25rem 0.5rem",
        fontSize: "var(--text-sm)",
      },
      ".cm-button:focus-visible, .cm-textfield:focus-visible": {
        outline: "none",
        backgroundColor: "var(--accent)",
        color: "var(--accent-foreground)",
      },
      ".cm-panels.cm-panels-top": { borderBottom: `1px solid ${c("surface0")}` },
      ".cm-panels.cm-panels-bottom": { borderTop: `1px solid ${c("surface0")}` },
      ".cm-pyde-error-line": {
        backgroundColor: `${c("red")}26`,
        boxShadow: `inset 3px 0 0 ${c("red")}`,
      },
      ".cm-pyde-debug-line": {
        backgroundColor: `${c("blue")}26`,
        boxShadow: `inset 3px 0 0 ${c("blue")}`,
      },
    },
    { dark },
  );

  const highlight = HighlightStyle.define([
    {
      tag: [t.keyword, t.controlKeyword, t.moduleKeyword, t.operatorKeyword, t.definitionKeyword],
      color: ink("mauve"),
    },
    { tag: [t.string, t.special(t.string), t.docString], color: ink("green") },
    { tag: [t.escape, t.regexp], color: ink("pink") },
    { tag: [t.number, t.bool, t.null, t.constant(t.variableName)], color: ink("peach") },
    { tag: t.atom, color: ink("red") },
    {
      tag: [t.comment, t.lineComment, t.blockComment],
      color: ink("overlay2"),
      fontStyle: "italic",
    },
    {
      tag: [
        t.function(t.variableName),
        t.function(t.propertyName),
        t.function(t.definition(t.variableName)),
      ],
      color: ink("blue"),
    },
    { tag: [t.className, t.typeName, t.definition(t.className)], color: ink("yellow") },
    { tag: [t.self, t.special(t.variableName)], color: ink("red") },
    { tag: t.propertyName, color: ink("blue") },
    { tag: [t.attributeName, t.meta, t.annotation], color: ink("yellow") },
    { tag: t.local(t.variableName), color: ink("maroon") },
    { tag: t.standard(t.variableName), color: ink("red") },
    {
      tag: [t.operator, t.derefOperator, t.compareOperator, t.arithmeticOperator],
      color: ink("sky"),
    },
    {
      tag: [t.punctuation, t.separator, t.bracket, t.paren, t.squareBracket, t.brace],
      color: ink("overlay2"),
    },
    { tag: t.variableName, color: c("text") },
    { tag: t.invalid, color: c("red"), textDecoration: "underline wavy" },
  ]);

  return [view, syntaxHighlighting(highlight)];
}
