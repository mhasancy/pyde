import { describe, expect, it } from "vite-plus/test";
import { parseWorkspace } from "./workspace";

describe("workspace restoration", () => {
  it("restores selected panels and accepts an intentionally empty workspace", () => {
    expect(parseWorkspace({ outputOpen: false, openViews: [], activeView: null })).toEqual({
      outputOpen: false,
      openViews: [],
      activeView: null,
      swapped: false,
    });
    expect(parseWorkspace({ openViews: ["files", "notes"], activeView: "notes" }).activeView).toBe(
      "notes",
    );
  });
  it("removes stale views, duplicates, and an active view that is no longer open", () => {
    expect(
      parseWorkspace({ openViews: ["files", "files", "removed"], activeView: "removed" }),
    ).toMatchObject({ openViews: ["files"], activeView: "files" });
    expect(parseWorkspace({ openViews: [42, null] }).activeView).toBeNull();
    expect(parseWorkspace(null).activeView).toBe("assistant");
    expect(parseWorkspace({ outputOpen: "no", openViews: false }).outputOpen).toBe(true);
  });
});
