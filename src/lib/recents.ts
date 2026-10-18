/**
 * Recently opened `.py` files for the File menu, like Thonny's list. Stored in
 * localStorage; paths only, so a moved or deleted file just fails to reload.
 */
const KEY = "pyde.recents";
const MAX = 8;

export function loadRecents(): string[] {
  try {
    const raw = localStorage.getItem(KEY);
    const list: unknown = raw ? JSON.parse(raw) : null;
    return Array.isArray(list)
      ? list.filter((path): path is string => typeof path === "string")
      : [];
  } catch {
    return [];
  }
}

/** Put `path` first without duplicates, trim to 8. */
export function nextRecents(existing: readonly string[], path: string): string[] {
  return [path, ...existing.filter((seen) => seen !== path)].slice(0, MAX);
}

/** Put `path` first without duplicates, trim to 8, save, and return the new list. */
export function addRecent(path: string): string[] {
  const next = nextRecents(loadRecents(), path);
  try {
    localStorage.setItem(KEY, JSON.stringify(next));
  } catch {
    // Not fatal: the list just stays this session.
  }
  return next;
}
