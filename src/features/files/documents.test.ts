import { describe, expect, it } from "vite-plus/test";
import { nextDocumentId, nextUntitledName, restoreSavedDocuments } from "./documents";

describe("nextUntitledName", () => {
  it("uses untitled.py while that name is free", () => {
    expect(nextUntitledName([])).toBe("untitled.py");
    expect(nextUntitledName(["main.py"])).toBe("untitled.py");
  });

  it("adds the next free number", () => {
    expect(nextUntitledName(["untitled.py"])).toBe("untitled-2.py");
    expect(nextUntitledName(["untitled.py", "untitled-2.py", "main.py"])).toBe("untitled-3.py");
  });

  it("fills gaps instead of climbing", () => {
    expect(nextUntitledName(["untitled.py", "untitled-3.py"])).toBe("untitled-2.py");
  });
});

describe("nextDocumentId", () => {
  it("starts at 1 and always moves past the highest id", () => {
    expect(nextDocumentId([])).toBe(1);
    expect(nextDocumentId([{ id: 1 }, { id: 4 }, { id: 2 }])).toBe(5);
  });
});

it("discards only approved edits and keeps the saved version in the recovery session", () => {
  const docs = [
    { id: 1, path: "/hello.py", name: "hello.py", text: "changed", savedText: "saved" },
    { id: 2, path: null, name: "untitled.py", text: "draft", savedText: "" },
    { id: 3, path: null, name: "keep.py", text: "keep this draft", savedText: "" },
  ];
  const restored = restoreSavedDocuments(docs, [1, 2]);
  expect(restored.map((doc) => doc.text)).toEqual(["saved", "", "keep this draft"]);
  expect(restored[0]!.savedText).toBe("saved");
  expect(restored[2]).toBe(docs[2]);
  expect(docs[0]!.text).toBe("changed");
});
