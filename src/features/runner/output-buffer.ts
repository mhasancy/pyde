import type { StreamName } from "@/lib/backend";

/** Where a piece of terminal text came from. `input` is what the learner typed (echoed). */
export type SegmentKind = StreamName | "input";

export interface OutputSegment {
  kind: SegmentKind;
  text: string;
}

/** Keep roughly this many characters on screen; older output is dropped. */
export const MAX_OUTPUT_CHARS = 400_000;

/**
 * Append text, merging with the previous segment when it has the same kind,
 * and drop the oldest text beyond `maxChars`. Returns a new array.
 */
export function appendOutput(
  segments: readonly OutputSegment[],
  kind: SegmentKind,
  text: string,
  maxChars = MAX_OUTPUT_CHARS,
): OutputSegment[] {
  if (!text) return segments as OutputSegment[];
  const next = segments.slice();
  const last = next.at(-1);
  if (last && last.kind === kind) {
    next[next.length - 1] = { kind, text: last.text + text };
  } else {
    next.push({ kind, text });
  }
  let total = next.reduce((sum, segment) => sum + segment.text.length, 0);
  while (total > maxChars && next.length > 0) {
    const first = next[0]!;
    const excess = total - maxChars;
    if (first.text.length <= excess) {
      next.shift();
      total -= first.text.length;
    } else {
      next[0] = { kind: first.kind, text: first.text.slice(excess) };
      total -= excess;
    }
  }
  return next;
}
