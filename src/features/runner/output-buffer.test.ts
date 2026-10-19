import { describe, expect, it } from "vite-plus/test";
import { appendOutput, EMPTY_OUTPUT, MAX_SEGMENT_CHARS } from "./output-buffer";

describe("appendOutput", () => {
  it("merges text from the same stream and tracks the total", () => {
    let buffer = appendOutput(EMPTY_OUTPUT, "stdout", "Hel");
    buffer = appendOutput(buffer, "stdout", "lo\n");
    expect(buffer.segments).toEqual([{ kind: "stdout", text: "Hello\n" }]);
    expect(buffer.total).toBe(6);
  });

  it("keeps different streams apart, in order", () => {
    let buffer = appendOutput(EMPTY_OUTPUT, "stdout", "Name: ");
    buffer = appendOutput(buffer, "input", "Ada\n");
    buffer = appendOutput(buffer, "stderr", "Oops\n");
    expect(buffer.segments.map((s) => s.kind)).toEqual(["stdout", "input", "stderr"]);
  });

  it("drops the oldest text beyond the limit", () => {
    let buffer = appendOutput(EMPTY_OUTPUT, "stdout", "aaaa", 6);
    buffer = appendOutput(buffer, "stderr", "bbbb", 6);
    expect(buffer.segments).toEqual([
      { kind: "stdout", text: "aa" },
      { kind: "stderr", text: "bbbb" },
    ]);
    expect(buffer.total).toBe(6);
    buffer = appendOutput(buffer, "stderr", "cc", 6);
    expect(buffer.segments).toEqual([{ kind: "stderr", text: "bbbbcc" }]);
    expect(buffer.total).toBe(6);
  });

  it("rewrites the line on a lone carriage return, like a terminal", () => {
    let buffer = appendOutput(EMPTY_OUTPUT, "stdout", "start\n10%");
    buffer = appendOutput(buffer, "stdout", "\r50%");
    buffer = appendOutput(buffer, "stdout", "\r100%\r\ndone\n");
    expect(buffer.segments).toEqual([{ kind: "stdout", text: "start\n100%\ndone\n" }]);
    expect(buffer.total).toBe("start\n100%\ndone\n".length);
  });

  it("ignores empty text without allocating", () => {
    expect(appendOutput(EMPTY_OUTPUT, "stdout", "")).toBe(EMPTY_OUTPUT);
  });

  it("starts a new segment instead of growing one past the cap", () => {
    let buffer = appendOutput(EMPTY_OUTPUT, "stdout", "x".repeat(MAX_SEGMENT_CHARS));
    buffer = appendOutput(buffer, "stdout", "y");
    expect(buffer.segments).toHaveLength(2);
    expect(buffer.segments[0]!.text).toHaveLength(MAX_SEGMENT_CHARS);
    expect(buffer.segments[1]!.text).toBe("y");
    expect(buffer.total).toBe(MAX_SEGMENT_CHARS + 1);
  });
});
