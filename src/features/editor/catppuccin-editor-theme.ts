import { HighlightStyle, syntaxHighlighting, syntaxTree } from "@codemirror/language";
import { RangeSetBuilder, type Extension } from "@codemirror/state";
import { Decoration, EditorView, ViewPlugin, type DecorationSet } from "@codemirror/view";
import { tags as t } from "@lezer/highlight";
import { colorHex, contrastRatio, isDark, type Flavor, type Theme } from "@/features/theme/themes";

function hexToHsl(hex: string): [number, number, number] {
  const [r, g, b] = [1, 3, 5].map(
    (start) => Number.parseInt(hex.slice(start, start + 2), 16) / 255,
  );
  const max = Math.max(r!, g!, b!);
  const min = Math.min(r!, g!, b!);
  const l = (max + min) / 2;
  const d = max - min;
  if (d === 0) return [0, 0, l];
  const s = d / (1 - Math.abs(2 * l - 1));
  const h = max === r ? ((g! - b!) / d) % 6 : max === g ? (b! - r!) / d + 2 : (r! - g!) / d + 4;
  return [(h * 60 + 360) % 360, s, l];
}

function hslToHex(h: number, s: number, l: number): string {
  const k = (n: number) => (n + h / 30) % 12;
  const a = s * Math.min(l, 1 - l);
  const f = (n: number) => l - a * Math.max(-1, Math.min(k(n) - 3, Math.min(9 - k(n), 1)));
  return `#${[0, 8, 4]
    .map((n) =>
      Math.round(f(n) * 255)
        .toString(16)
        .padStart(2, "0"),
    )
    .join("")}`;
}

/**
 * Light pages wash colored text out toward gray, so keep hues vivid: raise saturation, then
 * lower lightness until the ink is clearly readable. Grays (comments, punctuation) stay gray.
 */
function lightInk(hex: string, surfaces: string[]): string {
  const [h, s, l] = hexToHsl(hex);
  const vivid = s < 0.15 ? s : Math.max(s, 1);
  for (let lightness = Math.min(l, 0.5); lightness >= 0.05; lightness -= 0.01) {
    const ink = hslToHex(h, vivid, lightness);
    if (surfaces.every((surface) => contrastRatio(ink, surface) >= 4.5)) return ink;
  }
  return hex;
}

const quoteMark = Decoration.mark({ class: "cm-pyde-quote" });
const OPENING_QUOTE = /^[A-Za-z]*(?<quote>"""|'''|"|')/;

/** Bold only the quote marks of a string, so the text inside stays regular weight. */
const quoteMarks = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    constructor(view: EditorView) {
      this.decorations = this.build(view);
    }
    update(update: { docChanged: boolean; viewportChanged: boolean; view: EditorView }) {
      if (update.docChanged || update.viewportChanged) this.decorations = this.build(update.view);
    }
    build(view: EditorView): DecorationSet {
      const builder = new RangeSetBuilder<Decoration>();
      let last = -1;
      for (const { from, to } of view.visibleRanges) {
        syntaxTree(view.state).iterate({
          from,
          to,
          enter: (node) => {
            if ((node.name !== "String" && node.name !== "FormatString") || node.from < last)
              return;
            const text = view.state.doc.sliceString(node.from, node.to);
            const open = OPENING_QUOTE.exec(text);
            const quote = open?.groups?.quote;
            if (!open || !quote) return;
            const openEnd = node.from + open[0].length;
            builder.add(openEnd - quote.length, openEnd, quoteMark);
            last = openEnd;
            if (text.length >= open[0].length + quote.length && text.endsWith(quote)) {
              builder.add(node.to - quote.length, node.to, quoteMark);
              last = node.to;
            }
          },
        });
      }
      return builder.finish();
    }
  },
  { decorations: (plugin) => plugin.decorations },
);

/** Comments are secondary: fade the ink about a third of the way toward the page color. */
export function softInk(ink: string, base: string): string {
  return `#${[1, 3, 5]
    .map((start) =>
      Math.round(
        Number.parseInt(ink.slice(start, start + 2), 16) * 0.62 +
          Number.parseInt(base.slice(start, start + 2), 16) * 0.38,
      )
        .toString(16)
        .padStart(2, "0"),
    )
    .join("")}`;
}

/** Calls such as print, literal values and operators stand out from plain names. */
const BOLD = "700";
const SEMIBOLD = "600";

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
  if (!dark) return lightInk(hex, [base, activeLine]);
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
      // isolate: CodeMirror panels/tooltips use z-index 300+ and must not paint over app menus (z-50).
      "&": { color: c("text"), backgroundColor: c("base"), height: "100%", isolation: "isolate" },
      ".cm-pyde-quote": { fontWeight: BOLD },
      ".cm-content": { caretColor: c("rosewater") },
      ".cm-cursor, .cm-dropCursor": { borderLeftColor: c("rosewater") },
      "&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground":
        { backgroundColor: `${c("overlay2")}40` },
      ".cm-content::selection, .cm-content ::selection": {
        backgroundColor: `${c("overlay2")}40`,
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
      // Checkbox options: same size as the buttons, themed tick, roomy click target.
      ".cm-search label": {
        fontSize: "var(--text-sm)",
        display: "inline-flex",
        alignItems: "center",
        gap: "0.3rem",
        margin: "0 0.35rem",
        cursor: "pointer",
      },
      // Fully custom box: the native one repaints in Chromium's default blue before the accent.
      ".cm-search input[type=checkbox]": {
        appearance: "none",
        margin: 0,
        width: "0.95rem",
        height: "0.95rem",
        flexShrink: 0,
        border: "1px solid var(--control-border)",
        borderRadius: "0.25rem",
        backgroundColor: "var(--background)",
        backgroundRepeat: "no-repeat",
        backgroundPosition: "center",
        backgroundSize: "100%",
        cursor: "pointer",
      },
      ".cm-search input[type=checkbox]:checked": {
        backgroundColor: "var(--primary)",
        borderColor: "var(--primary)",
        backgroundImage:
          "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16' fill='none' stroke='white' stroke-width='2.2' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpath d='M4 8.5l2.5 2.5L12 5.5'/%3E%3C/svg%3E\")",
      },
      ".cm-search input[type=checkbox]:focus-visible": {
        outline: "2px solid var(--primary)",
        outlineOffset: "1px",
      },
      ".cm-search .cm-textfield": { margin: "0.15rem 0.35rem 0.15rem 0" },
      ".cm-search .cm-button": { margin: "0.15rem 0.2rem" },
      ".cm-search .cm-textfield:focus": { borderColor: "var(--primary)" },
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
      // CodeMirror's find-panel "×" is a bare glyph; give it a real hit area.
      ".cm-panel.cm-search [name=close]": {
        top: "0.4rem",
        right: "0.5rem",
        width: "1.75rem",
        height: "1.75rem",
        padding: 0,
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        fontSize: "1.1rem",
        lineHeight: 1,
        borderRadius: "var(--radius-md)",
        color: "var(--muted-foreground)",
        cursor: "pointer",
      },
      ".cm-panel.cm-search [name=close]:hover": {
        backgroundColor: "var(--accent)",
        color: "var(--accent-foreground)",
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
      fontWeight: BOLD,
    },
    { tag: [t.string, t.special(t.string), t.docString], color: ink("green") },
    { tag: [t.escape, t.regexp], color: ink("pink") },
    {
      tag: [t.number, t.bool, t.null, t.constant(t.variableName)],
      color: ink("peach"),
      fontWeight: BOLD,
    },
    { tag: t.atom, color: ink("red") },
    {
      tag: [t.comment, t.lineComment, t.blockComment],
      color: softInk(ink("overlay2"), c("base")),
      fontStyle: "italic",
    },
    {
      tag: [
        t.function(t.variableName),
        t.function(t.propertyName),
        t.function(t.definition(t.variableName)),
      ],
      color: ink("blue"),
      fontWeight: BOLD,
    },
    { tag: [t.className, t.typeName, t.definition(t.className)], color: ink("yellow") },
    { tag: [t.self, t.special(t.variableName)], color: ink("red") },
    { tag: t.propertyName, color: ink("blue") },
    { tag: [t.attributeName, t.meta, t.annotation], color: ink("yellow") },
    { tag: t.local(t.variableName), color: ink("maroon"), fontWeight: SEMIBOLD },
    { tag: t.standard(t.variableName), color: ink("red") },
    {
      tag: [
        t.operator,
        t.derefOperator,
        t.compareOperator,
        t.arithmeticOperator,
        t.logicOperator,
        t.bitwiseOperator,
        t.definitionOperator,
        t.updateOperator,
      ],
      color: ink("sky"),
      fontWeight: BOLD,
    },
    {
      tag: [t.punctuation, t.separator, t.bracket, t.paren, t.squareBracket, t.brace],
      color: ink("overlay2"),
    },
    { tag: t.variableName, color: c("text"), fontWeight: SEMIBOLD },
    { tag: t.invalid, color: c("red"), textDecoration: "underline wavy" },
  ]);

  return [view, syntaxHighlighting(highlight), quoteMarks];
}
