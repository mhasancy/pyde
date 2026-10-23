import { describe, expect, it } from "vite-plus/test";
import { EditorState } from "@codemirror/state";
import { highlightingFor, syntaxTree } from "@codemirror/language";
import { EditorView } from "@codemirror/view";
import { highlightTree, tags as t, type Tag } from "@lezer/highlight";
import { FLAVORS, colorHex, contrastRatio } from "@/features/theme/themes";
import { catppuccinEditorTheme, editorInk, softInk } from "./catppuccin-editor-theme";
import { editorPython } from "./python-language";

describe("Catppuccin editor guide", () => {
  for (const flavor of FLAVORS) {
    const state = EditorState.create({
      extensions: [editorPython, catppuccinEditorTheme({ flavor, accent: "green" })],
    });
    const css = state
      .facet(EditorView.styleModule)
      .map((module) => module.getRules())
      .join("\n");

    it(`uses the guide's syntax colors in ${flavor}`, () => {
      const cases: [Tag, Parameters<typeof colorHex>[1]][] = [
        [t.keyword, "mauve"],
        [t.string, "green"],
        [t.escape, "pink"],
        [t.number, "peach"],
        [t.atom, "red"],
        [t.comment, "overlay2"],
        [t.function(t.variableName), "blue"],
        [t.propertyName, "blue"],
        [t.attributeName, "yellow"],
        [t.annotation, "yellow"],
        [t.meta, "yellow"],
        [t.local(t.variableName), "maroon"],
        [t.standard(t.variableName), "red"],
        [t.className, "yellow"],
        [t.operator, "sky"],
        [t.bracket, "overlay2"],
      ];
      for (const [tag, color] of cases) {
        const name = highlightingFor(state, [tag]);
        const rule = css.split("\n").find((line) => line.startsWith(`.${name} `));
        const base = colorHex(flavor, "base");
        const readable = editorInk(flavor, colorHex(flavor, color));
        // Comments are deliberately a little fainter than other code.
        const faded = tag === t.comment;
        const ink = faded ? softInk(readable, base) : readable;
        expect(rule).toContain(`color: ${ink}`);
        expect(contrastRatio(ink, base)).toBeGreaterThanOrEqual(faded ? 2.4 : 4.5);
      }
    });

    it(`preserves syntax colors when code is selected in ${flavor}`, () => {
      const selectionRules = css.split("\n").filter((rule) => rule.includes("::selection"));
      expect(selectionRules.some((rule) => rule.includes(".cm-content::selection"))).toBe(true);
      expect(selectionRules.some((rule) => rule.includes(".cm-content ::selection"))).toBe(true);
      // No `color` on ::selection: it would be inherited by every token and flatten syntax colors.
      expect(selectionRules.some((rule) => /(^|[^-])color:/.test(rule))).toBe(false);
    });

    it(`uses guide line and search decorations in ${flavor}`, () => {
      expect(css).toContain(".cm-gutters {background-color: var(--chrome)");
      expect(css).toContain("border-inline-end: 1px solid var(--border)");
      expect(css).toContain(`background-color: ${colorHex(flavor, "text")}1a`);
      expect(css).toContain(`color: ${editorInk(flavor, colorHex(flavor, "lavender"))}`);
      expect(css).toContain(`background-color: ${colorHex(flavor, "teal")}33`);
      expect(css).toContain(`background-color: ${colorHex(flavor, "red")}33`);
    });
  }

  it("preserves green's hue in Latte and unchanged readable Mocha colors", () => {
    const green = editorInk("latte", colorHex("latte", "green"));
    expect(Number.parseInt(green.slice(3, 5), 16)).toBeGreaterThan(
      Number.parseInt(green.slice(5, 7), 16) * 3,
    );
    expect(editorInk("mocha", colorHex("mocha", "green"))).toBe(colorHex("mocha", "green"));
  });

  it("tags real Python parameters, annotations, methods, and properties", () => {
    const doc =
      "@decorator\ndef greet(name: str, count=2):\n    return person.title + person.say(name)\n";
    const state = EditorState.create({ doc, extensions: [editorPython] });
    const tokens: Record<string, string> = {};
    highlightTree(
      syntaxTree(state),
      {
        style(tags) {
          if (tags.includes(t.local(t.variableName))) return "parameter";
          if (tags.includes(t.typeName)) return "type";
          if (tags.includes(t.annotation)) return "annotation";
          if (tags.includes(t.function(t.propertyName))) return "method";
          if (tags.includes(t.propertyName)) return "property";
          return null;
        },
      },
      (from, to, style) => {
        tokens[doc.slice(from, to)] = style;
      },
    );
    expect(tokens).toMatchObject({
      decorator: "annotation",
      name: "parameter",
      count: "parameter",
      str: "type",
      title: "property",
      say: "method",
    });
  });
});
