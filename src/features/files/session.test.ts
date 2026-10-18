import { describe, expect, it } from "vite-plus/test";
import { parseSession } from "./session";

const doc = { path: null, name: "untitled.py", text: "print(1)", savedText: "" };

describe("parseSession", () => {
  it("ignores anything that is not a session", () => {
    expect(parseSession(null)).toBeNull();
    expect(parseSession("nonsense")).toBeNull();
    expect(parseSession({})).toBeNull();
    expect(parseSession({ docs: [] })).toBeNull();
  });

  it("keeps the documents that make sense and drops the rest", () => {
    const session = parseSession({ docs: [doc, { name: "half a file" }, 7], activeIndex: 9 });
    expect(session?.docs).toEqual([doc]);
    // The active tab fell off the end, so open the first one.
    expect(session?.activeIndex).toBe(0);
  });

  it("keeps a saved path and the tab that was open", () => {
    const saved = {
      path: "C:\\work\\hello.py",
      name: "hello.py",
      text: "x = 1",
      savedText: "x = 1",
    };
    expect(parseSession({ docs: [doc, saved], activeIndex: 1 })).toEqual({
      docs: [doc, saved],
      activeIndex: 1,
    });
  });
});
