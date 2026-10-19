import { describe, expect, it } from "vite-plus/test";
import { fileName, sameFilePath, withPyExtension } from "./paths";

describe("sameFilePath", () => {
  it("recognizes Windows paths with different case and separators", () => {
    expect(sameFilePath("C:\\Work\\B.py", "c:/work/b.py")).toBe(true);
    expect(sameFilePath("\\\\Server\\Share\\B.py", "\\\\server\\share\\b.py")).toBe(true);
  });

  it("keeps distinct files and case-sensitive Unix paths separate", () => {
    expect(sameFilePath("/tmp/B.py", "/tmp/b.py")).toBe(false);
    expect(sameFilePath("C:\\Work\\A.py", "C:\\Work\\B.py")).toBe(false);
  });
});

describe("fileName", () => {
  it("handles Unix and Windows paths", () => {
    expect(fileName("/home/ada/hello.py")).toBe("hello.py");
    expect(fileName("C:\\Users\\Ada\\hello.py")).toBe("hello.py");
    expect(fileName("hello.py")).toBe("hello.py");
  });
});

describe("withPyExtension", () => {
  it("adds .py only when missing", () => {
    expect(withPyExtension("/tmp/game")).toBe("/tmp/game.py");
    expect(withPyExtension("/tmp/game.py")).toBe("/tmp/game.py");
    expect(withPyExtension("C:\\gui.PYW")).toBe("C:\\gui.PYW");
  });
});
