import { describe, expect, it } from "vite-plus/test";
import { fileName, withPyExtension } from "./paths";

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
