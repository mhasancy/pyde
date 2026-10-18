import { describe, expect, it } from "vite-plus/test";
import { planClose, resolveClose } from "./close-guard";
import type { PyDocument } from "./use-document";

function doc(id: number): PyDocument {
  return { id, path: null, name: `file${id}.py`, text: "x", savedText: "" };
}

describe("planClose", () => {
  it("allows closing when nothing is unsaved", () => {
    expect(planClose([], false)).toEqual({ action: "allow" });
    expect(planClose([], true)).toEqual({ action: "allow" });
  });

  it("asks about the files with unsaved changes", () => {
    const dirty = [doc(1), doc(2)];
    expect(planClose(dirty, false)).toEqual({ action: "ask", docs: dirty });
  });

  it("blocks a second close request while the prompt is up", () => {
    expect(planClose([doc(1)], true)).toEqual({ action: "block" });
  });
});

describe("resolveClose", () => {
  it("closes on discard, whatever the save results say", () => {
    expect(resolveClose("discard", [])).toBe(true);
    expect(resolveClose("discard", [null])).toBe(true);
  });

  it("stays open on cancel", () => {
    expect(resolveClose("cancel", ["/a.py"])).toBe(false);
    expect(resolveClose("cancel", [])).toBe(false);
  });

  it("closes after saving when every file was saved", () => {
    expect(resolveClose("save", ["/a.py", "/b.py"])).toBe(true);
  });

  it("stays open when a save was cancelled or failed", () => {
    expect(resolveClose("save", [null])).toBe(false);
    expect(resolveClose("save", ["/a.py", null])).toBe(false);
  });
});
