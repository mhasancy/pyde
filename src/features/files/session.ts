/**
 * The open files and the code in them, kept between runs so an unexpected close
 * (crash, power cut, Task Manager) loses nothing. Stored in localStorage for now.
 */

export interface StoredDocument {
  path: string | null;
  name: string;
  text: string;
  savedText: string;
}

export interface Session {
  docs: StoredDocument[];
  /** Index of the tab that was active when the session was written. */
  activeIndex: number;
}

const STORAGE_KEY = "pyde.session";

function isStoredDocument(value: unknown): value is StoredDocument {
  if (typeof value !== "object" || value === null) return false;
  const doc = value as Record<string, unknown>;
  return (
    typeof doc.name === "string" &&
    typeof doc.text === "string" &&
    typeof doc.savedText === "string" &&
    (doc.path === null || typeof doc.path === "string")
  );
}

/** Keeps the documents that make sense; null when there is nothing worth restoring. */
export function parseSession(raw: unknown): Session | null {
  if (typeof raw !== "object" || raw === null) return null;
  const value = raw as Record<string, unknown>;
  if (!Array.isArray(value.docs)) return null;
  const docs = value.docs.filter(isStoredDocument);
  if (docs.length === 0) return null;
  const index = Number(value.activeIndex);
  return {
    docs,
    activeIndex: Number.isInteger(index) && index >= 0 && index < docs.length ? index : 0,
  };
}

export function loadSession(): Session | null {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    return raw ? parseSession(JSON.parse(raw)) : null;
  } catch {
    return null;
  }
}

export function saveSession(session: Session): void {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(session));
  } catch {
    // shortcut: a session bigger than localStorage's few MB silently stops being saved;
    // write it to a file in the app data directory when that is a real limit.
  }
}
