/** Program arguments from the View menu, kept between sessions. */

const KEY = "pyde.args";

/**
 * "hello.txt --fast" → ["hello.txt", "--fast"]. Plain whitespace split, except
 * "two words" or '…' stay one argument. Enough for beginners; a missing closing
 * quote simply keeps the rest as one argument.
 */
export function splitArgs(line: string): string[] {
  const words: string[] = [];
  let current = "";
  let quote: string | null = null;
  for (const ch of line) {
    if (quote) {
      if (ch === quote) quote = null;
      else current += ch;
    } else if (ch === '"' || ch === "'") {
      quote = ch;
    } else if (/\s/.test(ch)) {
      if (current) words.push(current);
      current = "";
    } else {
      current += ch;
    }
  }
  if (current) words.push(current);
  return words;
}

export function loadArgs(): string {
  try {
    return localStorage.getItem(KEY) ?? "";
  } catch {
    return "";
  }
}

export function saveArgs(line: string): void {
  try {
    if (line) localStorage.setItem(KEY, line);
    else localStorage.removeItem(KEY);
  } catch {
    return; // storage may be unavailable; the field still works for this session
  }
}
