import { describe, expect, it } from "vite-plus/test";
import { tabIndexForKey } from "./tab-navigation";

describe("tab keyboard navigation", () => {
  it("wraps at both edges and supports first and last tabs", () => {
    expect(tabIndexForKey("ArrowLeft", 0, 3)).toBe(2);
    expect(tabIndexForKey("ArrowRight", 2, 3)).toBe(0);
    expect(tabIndexForKey("Home", 2, 3)).toBe(0);
    expect(tabIndexForKey("End", 0, 3)).toBe(2);
    expect(tabIndexForKey("ArrowRight", 0, 1)).toBe(0);
  });
  it("ignores unrelated keys and an empty or missing selection", () => {
    expect(tabIndexForKey("Enter", 0, 3)).toBeNull();
    expect(tabIndexForKey("ArrowLeft", 0, 0)).toBeNull();
    expect(tabIndexForKey("Home", -1, 3)).toBeNull();
  });
});
