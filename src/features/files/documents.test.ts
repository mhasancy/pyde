import { describe, expect, it } from "vite-plus/test";
import { nextDocumentId, nextUntitledName } from "./documents";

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
