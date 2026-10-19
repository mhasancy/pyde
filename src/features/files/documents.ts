import type { PyDocument } from "./use-document";

const UNTITLED = "untitled.py";

/** The next free tab id. Ids only have to be unique, not consecutive. */
export function nextDocumentId(docs: readonly { id: number }[]): number {
  return docs.reduce((highest, doc) => Math.max(highest, doc.id), 0) + 1;
}

/** `untitled.py`, then `untitled-2.py`, `untitled-3.py`, … so open tabs never share a name. */
export function nextUntitledName(names: readonly string[]): string {
  if (!names.includes(UNTITLED)) return UNTITLED;
  for (let n = 2; ; n += 1) {
    const candidate = `untitled-${n}.py`;
    if (!names.includes(candidate)) return candidate;
  }
}
export function restoreSavedDocuments(
  docs: readonly PyDocument[],
  ids: readonly number[],
): PyDocument[] {
  return docs.map((doc) => (ids.includes(doc.id) ? { ...doc, text: doc.savedText } : doc));
}
