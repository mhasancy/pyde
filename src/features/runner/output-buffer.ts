import type { StreamName } from "@/lib/backend";

/** Where a piece of terminal text came from. `input` is what the learner typed (echoed). */
export type SegmentKind = StreamName | "input";

export interface OutputSegment {
  kind: SegmentKind;
  text: string;
}

/** The visible output plus its character count, so appending never re-counts every segment. */
export interface OutputBuffer {
  segments: OutputSegment[];
  total: number;
  truncated: boolean;
  /**
   * The last program text ended with `\r`. Held until the next text shows whether it was half
   * of a `\r\n` line end or a progress bar going back to the start of its line.
   */
  carriage: boolean;
}

/** Keep roughly this many characters on screen; older output is dropped. */
export const MAX_OUTPUT_CHARS = 400_000;
const MAX_OUTPUT_LINES = 2000;

/** Longest text one segment carries; appending then copies at most this much per event. */
export const MAX_SEGMENT_CHARS = 16_000;

export const EMPTY_OUTPUT: OutputBuffer = {
  segments: [],
  total: 0,
  carriage: false,
  truncated: false,
};

/**
 * Append text, merging with the previous segment when it has the same kind and still has room,
 * and drop the oldest text beyond `maxChars`. A `\r` in program output overwrites the current
 * line, like a terminal, so progress bars update in place. Returns a new buffer.
 */
export function appendOutput(
  buffer: OutputBuffer,
  kind: SegmentKind,
  text: string,
  maxChars = MAX_OUTPUT_CHARS,
): OutputBuffer {
  if (!text) return buffer;
  const segments = buffer.segments.slice();
  let total = buffer.total;
  let carriage = false;
  const fromProgram = kind === "stdout" || kind === "stderr";
  if (fromProgram) {
    if (buffer.carriage && !text.startsWith("\n")) total = eraseLine(segments, total);
    text = text.replaceAll("\r\n", "\n");
    if (text.endsWith("\r")) {
      carriage = true;
      text = text.slice(0, -1);
    }
  }
  const parts = fromProgram ? text.split("\r") : [text];
  parts.forEach((part, index) => {
    if (index > 0) total = eraseLine(segments, total);
    if (part) total = push(segments, total, kind, part);
  });
  // Short lines can overwhelm layout and accessibility long before the character limit.
  let breaks = 0;
  let kept = 0;
  lines: for (let index = segments.length - 1; index >= 0; index--) {
    const value = segments[index]!.text;
    let at = value.length;
    while (at > 0) {
      at = value.lastIndexOf("\n", at - 1);
      if (at < 0) break;
      if (++breaks > MAX_OUTPUT_LINES) {
        maxChars = Math.min(maxChars, kept + value.length - at - 1);
        break lines;
      }
    }
    kept += value.length;
  }
  const truncated = buffer.truncated || total > maxChars;
  let first = 0;
  while (total > maxChars && first < segments.length) {
    const head = segments[first]!;
    const excess = total - maxChars;
    if (head.text.length <= excess) {
      first += 1;
      total -= head.text.length;
    } else {
      segments[first] = { kind: head.kind, text: head.text.slice(excess) };
      total -= excess;
    }
  }
  return { segments: first ? segments.slice(first) : segments, total, carriage, truncated };
}

/** Adds `text` at the end of `segments` (in place) and returns the new total. */
function push(segments: OutputSegment[], total: number, kind: SegmentKind, text: string): number {
  const last = segments.at(-1);
  if (last && last.kind === kind && last.text.length + text.length <= MAX_SEGMENT_CHARS) {
    segments[segments.length - 1] = { kind, text: last.text + text };
  } else {
    segments.push({ kind, text });
  }
  return total + text.length;
}

/** Removes everything after the last line break (in place) and returns the new total. */
function eraseLine(segments: OutputSegment[], total: number): number {
  while (segments.length > 0) {
    const last = segments.at(-1)!;
    const lineStart = last.text.lastIndexOf("\n") + 1;
    total -= last.text.length - lineStart;
    if (lineStart > 0) {
      segments[segments.length - 1] = { kind: last.kind, text: last.text.slice(0, lineStart) };
      break;
    }
    segments.pop();
  }
  return total;
}
