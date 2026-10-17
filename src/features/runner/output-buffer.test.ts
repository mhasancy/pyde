import { describe, expect, it } from "vite-plus/test";
import { appendOutput } from "./output-buffer";

describe("appendOutput", () => {
  it("merges text from the same stream", () => {
    let out = appendOutput([], "stdout", "Hel");
    out = appendOutput(out, "stdout", "lo\n");
    expect(out).toEqual([{ kind: "stdout", text: "Hello\n" }]);
  });

  it("keeps different streams apart, in order", () => {
    let out = appendOutput([], "stdout", "Name: ");
    out = appendOutput(out, "input", "Ada\n");
    out = appendOutput(out, "stderr", "Oops\n");
    expect(out.map((s) => s.kind)).toEqual(["stdout", "input", "stderr"]);
  });

  it("drops the oldest text beyond the limit", () => {
    let out = appendOutput([], "stdout", "aaaa", 6);
    out = appendOutput(out, "stderr", "bbbb", 6);
    expect(out).toEqual([
      { kind: "stdout", text: "aa" },
      { kind: "stderr", text: "bbbb" },
    ]);
    out = appendOutput(out, "stderr", "cc", 6);
    expect(out).toEqual([{ kind: "stderr", text: "bbbbcc" }]);
  });

  it("ignores empty text", () => {
    const out = appendOutput([], "stdout", "");
    expect(out).toEqual([]);
  });
});
