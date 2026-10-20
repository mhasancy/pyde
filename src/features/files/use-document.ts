import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { backend } from "@/lib/backend";
import { addRecent, loadRecents } from "@/lib/recents";
import { errorText } from "@/lib/utils";
import { nextUntitledName, restoreSavedDocuments } from "./documents";
import { fileName, sameFilePath, withPyExtension } from "./paths";
import { loadSession, saveSession, type StoredDocument } from "./session";
import { useCloseGuard } from "./use-close-guard";

export interface PyDocument extends StoredDocument {
  /** Changes whenever the file is loaded into the editor; each open tab has its own id. */
  id: number;
}

interface DocumentsState {
  docs: PyDocument[];
  activeId: number;
  nextId: number;
}

export const STARTER_CODE = `# Welcome to PyDE!
# Press F5 (or the Run button) to run this program.

name = input("What is your name? ")
print(f"Hello, {name}! 👋")

age = input("How old are you? ")
print("Next year you will be", int(age) + 1)
`;

function blankDocument(docs: readonly PyDocument[], id: number): PyDocument {
  return {
    id,
    path: null,
    name: nextUntitledName(docs.map((doc) => doc.name)),
    text: "",
    savedText: "",
  };
}

/** Stands in for the open file while no tab is open; never shown or saved. */
const NO_DOCUMENT: PyDocument = {
  id: 0,
  path: null,
  name: "",
  text: "",
  savedText: "",
};

/** The tabs to open on start: the last session when there is one, otherwise a welcome file. */
function initialDocuments(): DocumentsState {
  const session = loadSession();
  if (session) {
    // shortcut: the text comes back exactly as it was, so a file changed on disk by another
    // program is not re-read; read clean files again on start when that limit matters.
    const docs: PyDocument[] = session.docs.map((doc, index) => ({
      ...doc,
      id: index + 1,
    }));
    return {
      docs,
      activeId: docs[session.activeIndex]!.id,
      nextId: docs.length + 1,
    };
  }
  const starter: PyDocument = {
    id: 1,
    path: null,
    name: "untitled.py",
    text: STARTER_CODE,
    savedText: STARTER_CODE,
  };
  return { docs: [starter], activeId: starter.id, nextId: 2 };
}

/**
 * Open files, one tab each: new / open / save / save as / switch / close, with unsaved-change
 * checks. Every change goes through one updater, so two New clicks in the same batch still get
 * different names.
 */
export function useDocument() {
  const [state, setState] = useState<DocumentsState>(initialDocuments);
  const [recents, setRecents] = useState<string[]>(loadRecents);
  const { docs, activeId } = state;
  const latestDocs = useRef(docs);
  useEffect(() => {
    latestDocs.current = docs;
  }, [docs]);
  const empty = docs.length === 0;
  const active = docs.find((doc) => doc.id === activeId) ?? docs[0] ?? NO_DOCUMENT;
  const dirty = active.text !== active.savedText;
  /** Every tab with changes that are not on disk yet. */
  const dirtyDocs = docs.filter((doc) => doc.text !== doc.savedText);

  const update = useCallback((id: number, patch: Partial<PyDocument>) => {
    setState((current) => ({
      ...current,
      docs: current.docs.map((doc) => (doc.id === id ? { ...doc, ...patch } : doc)),
    }));
  }, []);

  // Written after a pause in typing, not on every keystroke.
  useEffect(() => {
    const timer = setTimeout(() => {
      saveSession({
        docs: docs.map(({ path, name, text, savedText }) => ({
          path,
          name,
          text,
          savedText,
        })),
        activeIndex: docs.findIndex((doc) => doc.id === activeId),
      });
    }, 500);
    return () => clearTimeout(timer);
  }, [docs, activeId]);

  const setText = useCallback((text: string) => update(active.id, { text }), [active.id, update]);
  const discardChanges = useCallback(
    (ids: readonly number[]) => {
      const restored = restoreSavedDocuments(latestDocs.current, ids);
      setState((current) => {
        let { nextId, activeId } = current;
        const docs = restoreSavedDocuments(current.docs, ids).map((doc) => {
          if (!ids.includes(doc.id)) return doc;
          const id = nextId++;
          if (doc.id === activeId) activeId = id;
          return { ...doc, id };
        });
        return { docs, activeId, nextId };
      });
      // Quit may finish before the debounced recovery write runs.
      saveSession({
        docs: restored,
        activeIndex: restored.findIndex((doc) => doc.id === activeId),
      });
    },
    [activeId],
  );

  const remember = useCallback((path: string) => setRecents(addRecent(path)), []);

  const canWritePath = useCallback((path: string, id: number) => {
    if (
      latestDocs.current.some((doc) => doc.id !== id && doc.path && sameFilePath(doc.path, path))
    ) {
      toast.error("This file is already open", {
        description: "Close its tab or choose a different name before saving here.",
      });
      return false;
    }
    return true;
  }, []);

  /** A new empty tab; the open ones stay open. */
  const newFile = useCallback(() => {
    setState((current) => {
      const doc = blankDocument(current.docs, current.nextId);
      return {
        docs: [...current.docs, doc],
        activeId: doc.id,
        nextId: current.nextId + 1,
      };
    });
  }, []);

  /** Read one file on disk into a tab (reusing its tab when already open). */
  const openPath = useCallback(
    async (path: string) => {
      try {
        const text = await backend.readTextFile(path);
        setState((current) => {
          // Already open: show that tab and keep any unsaved edits in it.
          const open = current.docs.find((doc) => doc.path && sameFilePath(doc.path, path));
          if (open) return { ...current, activeId: open.id };
          const doc: PyDocument = {
            id: current.nextId,
            path,
            name: fileName(path),
            text,
            savedText: text,
          };
          return {
            docs: [...current.docs, doc],
            activeId: doc.id,
            nextId: current.nextId + 1,
          };
        });
        remember(path);
      } catch (error) {
        toast.error("Could not open the file", {
          description: errorText(error),
        });
      }
    },
    [remember],
  );

  const openFile = useCallback(async () => {
    const picked = await backend.pickFileToOpen();
    if (picked) await openPath(picked);
  }, [openPath]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let gone = false;
    void backend
      .onOpenFiles(async (paths) => {
        for (const path of paths) await openPath(path);
      })
      .then(
        (off) => (gone ? off() : (unlisten = off)),
        (error: unknown) =>
          toast.error("Could not open the files", {
            description: `Choose File > Open to try again. ${errorText(error)}`,
          }),
      );
    return () => {
      gone = true;
      unlisten?.();
    };
  }, [openPath]);

  /** Save one document by id. Asks for a path when it has none, or when `askPath` is set. */
  const saveDocument = useCallback(
    async (id: number, askPath = false): Promise<string | null> => {
      const doc = latestDocs.current.find((candidate) => candidate.id === id);
      if (!doc) return null;
      try {
        let path = doc.path;
        if (!path || askPath) {
          const picked = await backend.pickFileToSave(path ?? doc.name);
          if (!picked) return null;
          path = withPyExtension(picked);
        }
        if (!canWritePath(path, id)) return null;
        const text = doc.text;
        await backend.writeTextFile(path, text);
        update(id, { path, name: fileName(path), savedText: text });
        // A path asked for now ("first save" / "Save as") belongs in Recent files.
        if (!doc.path || askPath) remember(path);
        return path;
      } catch (error) {
        toast.error("Could not save the file", {
          description: errorText(error),
        });
        return null;
      }
    },
    [canWritePath, remember, update],
  );

  /** Save the open tab (or ask for a path). Resolves to the saved path, or null. */
  const save = useCallback(() => saveDocument(active.id), [active.id, saveDocument]);

  /** Save the open tab under a new name. */
  const saveAs = useCallback(() => saveDocument(active.id, true), [active.id, saveDocument]);

  /** Write the open tab to a new file without changing the tab. */
  const saveCopy = useCallback(async () => {
    try {
      const picked = await backend.pickFileToSave(active.name);
      if (!picked) return;
      const path = withPyExtension(picked);
      if (!canWritePath(path, active.id)) return;
      await backend.writeTextFile(path, active.text);
      remember(path);
    } catch (error) {
      toast.error("Could not save the copy", { description: errorText(error) });
    }
  }, [active.id, active.name, active.text, canWritePath, remember]);

  /** Move a saved file on disk to a new path, keeping this tab on the moved file. */
  const renameDocument = useCallback(async () => {
    const doc = docs.find((candidate) => candidate.id === active.id);
    if (!doc?.path) return;
    try {
      // The unsaved edits belong to the file, so a rename has to save them first.
      if (doc.text !== doc.savedText && !(await saveDocument(doc.id))) return;
      const picked = await backend.pickFileToSave(doc.name);
      if (!picked) return;
      const newPath = withPyExtension(picked);
      if (!canWritePath(newPath, doc.id)) return;
      await backend.renameFile(doc.path, newPath);
      update(doc.id, { path: newPath, name: fileName(newPath) });
      remember(newPath);
    } catch (error) {
      toast.error("Could not move the file", { description: errorText(error) });
    }
  }, [active.id, canWritePath, docs, remember, saveDocument, update]);

  const closeGuard = useCloseGuard({
    docs,
    save: saveDocument,
    discard: discardChanges,
  });
  const { ask } = closeGuard;

  /** Close one tab, asking first if it has unsaved changes. Closing the last one leaves the editor empty. */
  const closeDocument = useCallback(
    async (id: number) => {
      const doc = latestDocs.current.find((candidate) => candidate.id === id);
      if (!doc) return true;
      if (doc.text !== doc.savedText) {
        const answer = await ask([doc]);
        if (answer === "cancel") return false;
        if (answer === "save" && (await saveDocument(id)) === null) return false;
      }
      if (latestDocs.current.find((candidate) => candidate.id === id)?.text !== doc.text)
        return false;
      setState((current) => {
        const index = current.docs.findIndex((candidate) => candidate.id === id);
        // Also protect edits already queued in React when the save finished.
        if (index === -1 || current.docs[index]!.text !== doc.text) return current;
        const rest = current.docs.filter((candidate) => candidate.id !== id);
        const stillActive =
          current.activeId !== id
            ? current.activeId
            : (rest[Math.min(index, rest.length - 1)]?.id ?? 0);
        return { ...current, docs: rest, activeId: stillActive };
      });
      return true;
    },
    [ask, saveDocument],
  );

  const selectDocument = useCallback((id: number) => {
    setState((current) => ({ ...current, activeId: id }));
  }, []);

  /** Close every tab in order, asking per tab with unsaved changes. */
  const closeAllDocuments = useCallback(async () => {
    const ids = docs.map((doc) => doc.id);
    for (const id of ids) {
      if (!(await closeDocument(id))) break;
    }
  }, [closeDocument, docs]);

  /** Write every tab that has changes, one dialog per untitled tab. */
  const saveAll = useCallback(async () => {
    for (const doc of dirtyDocs) await saveDocument(doc.id);
  }, [dirtyDocs, saveDocument]);

  return {
    docs,
    empty,
    activeId,
    doc: active,
    dirty,
    dirtyDocs,
    recents,
    setText,
    discardChanges,
    newFile,
    openFile,
    openPath,
    save,
    saveAs,
    saveCopy,
    saveAll,
    saveDocument,
    renameDocument,
    closeDocument,
    closeAllDocuments,
    closeGuard,
    selectDocument,
  };
}
