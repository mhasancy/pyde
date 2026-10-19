import { describe, expect, it } from "vite-plus/test";
import { appendOutput, EMPTY_OUTPUT, MAX_SEGMENT_CHARS } from "./output-buffer";

describe("appendOutput", () => {
  it("retains only the newest 2000 lines and signals hidden output until Clear", () => {
    const lines = Array.from({ length: 5000 }, (_, index) => `line ${index}\n`);
    let buffer = appendOutput(EMPTY_OUTPUT, "stdout", lines.slice(0, 2500).join(""));
    buffer = appendOutput(buffer, "stderr", lines.slice(2500).join(""));
    expect(buffer.segments.map((segment) => segment.text).join("")).toBe(
      lines.slice(-2000).join(""),
    );
    expect(buffer.total).toBe(lines.slice(-2000).join("").length);
    expect(buffer).toHaveProperty("truncated", true);
    buffer = appendOutput(buffer, "system", "Stopped.");
    expect(buffer).toHaveProperty("truncated", true);
    expect(EMPTY_OUTPUT).toHaveProperty("truncated", false);
  });

  it("counts normalized lines while retaining progress updates and a lone newline", () => {
    let buffer = appendOutput(EMPTY_OUTPUT, "stdout", "old\r\n".repeat(2000));
    buffer = appendOutput(buffer, "stdout", "10%\r50%\r\ndone\n");
    expect(buffer.segments.map((segment) => segment.text).join("")).toBe(
      "old\n".repeat(1998) + "50%\ndone\n",
    );
    expect(appendOutput(EMPTY_OUTPUT, "stdout", "\n").total).toBe(1);
  });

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

  it("lets a carriage return overwrite the current line, like a progress bar", () => {
    let buffer = appendOutput(EMPTY_OUTPUT, "stdout", "Loading\n10%");
    buffer = appendOutput(buffer, "stdout", "\r50%");
    buffer = appendOutput(buffer, "stdout", "\r100%\ndone\n");
    expect(buffer.segments).toEqual([{ kind: "stdout", text: "Loading\n100%\ndone\n" }]);
    expect(buffer.total).toBe("Loading\n100%\ndone\n".length);
  });

  it("erases across segments back to the last line break", () => {
    let buffer = appendOutput(EMPTY_OUTPUT, "stdout", "a\nb");
    buffer = appendOutput(buffer, "stderr", "c");
    buffer = appendOutput(buffer, "stdout", "\rd");
    expect(buffer.segments).toEqual([{ kind: "stdout", text: "a\nd" }]);
    expect(buffer.total).toBe(3);
  });

  it("keeps a line whose \\r\\n ending is split over two events", () => {
    let buffer = appendOutput(EMPTY_OUTPUT, "stdout", "one\r");
    expect(buffer.carriage).toBe(true);
    buffer = appendOutput(buffer, "stdout", "\ntwo\r\n");
    expect(buffer.segments).toEqual([{ kind: "stdout", text: "one\ntwo\n" }]);
    expect(buffer.carriage).toBe(false);
  });

  it("leaves carriage returns in typed input and PyDE messages alone", () => {
    let buffer = appendOutput(EMPTY_OUTPUT, "stdout", "Name? \r");
    buffer = appendOutput(buffer, "input", "Ada\n");
    expect(buffer.segments.map((s) => s.text).join("")).toBe("Name? Ada\n");
  });
});
