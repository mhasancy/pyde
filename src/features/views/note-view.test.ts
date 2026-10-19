import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vite-plus/test";
import { NoteView } from "./note-view";

describe("note drafts", () => {
  it("restores each workspace draft after remounting or switching files", () => {
    const drafts = {
      "/a.py": { text: "Unsaved idea for A", savedText: "" },
      "/b.py": { text: "Saved idea for B", savedText: "Saved idea for B" },
    };
    const render = (programPath: string) =>
      renderToStaticMarkup(
        createElement(NoteView, {
          programPath,
          drafts,
          setDrafts: () => undefined,
        }),
      );
    expect(render("/a.py")).toContain("Unsaved idea for A");
    expect(render("/b.py")).not.toContain("Unsaved idea for A");
    expect(render("/a.py")).toContain("Not saved yet");
    expect(drafts["/a.py"].text).toBe("Unsaved idea for A");
  });
});
