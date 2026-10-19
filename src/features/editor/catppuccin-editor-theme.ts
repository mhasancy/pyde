import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import type { Extension } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { tags as t } from "@lezer/highlight";
import { accentHex, colorHex, isDark, readableHex, type Theme } from "@/features/theme/themes";

/**
 * CodeMirror theme following the Catppuccin style guide
 * (https://github.com/catppuccin/catppuccin/blob/main/docs/style-guide.md).
 * The selected accent is used for the active line number and matching brackets.
 */
export function catppuccinEditorTheme({ flavor, accent }: Theme): Extension {
  const c = (name: Parameters<typeof colorHex>[1]) => colorHex(flavor, name);
  const ink = (name: Parameters<typeof colorHex>[1]) => readableHex(flavor, c(name));
  const a = readableHex(flavor, accentHex(flavor, accent));
  const dark = isDark(flavor);

  const view = EditorView.theme(
    {
      "&": { color: c("text"), backgroundColor: c("base"), height: "100%" },
      ".cm-content": { caretColor: c("rosewater") },
      ".cm-cursor, .cm-dropCursor": { borderLeftColor: c("rosewater") },
      "&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground, .cm-content ::selection":
        { backgroundColor: `${c("overlay2")}40` },
      ".cm-activeLine": { backgroundColor: `${c("surface0")}80` },
      ".cm-gutters": { backgroundColor: c("base"), color: ink("overlay1"), border: "none" },
      ".cm-activeLineGutter": { backgroundColor: `${c("surface0")}80`, color: a },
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
        backgroundColor: `${c("yellow")}33`,
        outline: `1px solid ${c("yellow")}80`,
      },
      ".cm-searchMatch.cm-searchMatch-selected": { backgroundColor: `${c("peach")}4d` },
      ".cm-selectionMatch": { backgroundColor: `${c("surface2")}80` },
      ".cm-tooltip": {
        backgroundColor: c("mantle"),
        color: c("text"),
        border: `1px solid ${c("surface0")}`,
      },
      ".cm-tooltip-autocomplete > ul > li[aria-selected]": {
        backgroundColor: c("surface1"),
        color: c("text"),
      },
      ".cm-panels": { backgroundColor: c("mantle"), color: c("text") },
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
    { tag: [t.number, t.bool, t.null, t.atom], color: ink("peach") },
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
    { tag: [t.propertyName, t.attributeName], color: ink("lavender") },
    {
      tag: [t.operator, t.derefOperator, t.compareOperator, t.arithmeticOperator],
      color: ink("sky"),
    },
    { tag: [t.meta, t.annotation], color: ink("peach") },
    {
      tag: [t.punctuation, t.separator, t.bracket, t.paren, t.squareBracket, t.brace],
      color: ink("overlay2"),
    },
    { tag: t.variableName, color: c("text") },
    { tag: t.invalid, color: c("red"), textDecoration: "underline wavy" },
  ]);

  return [view, syntaxHighlighting(highlight)];
}
