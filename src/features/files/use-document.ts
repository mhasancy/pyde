import { useCallback, useState } from "react";
import { toast } from "sonner";
import { backend } from "@/lib/backend";
import { fileName, withPyExtension } from "./paths";

export interface PyDocument {
  /** Changes whenever a different file is loaded into the editor. */
  id: number;
  path: string | null;
  name: string;
  text: string;
  savedText: string;
}

export const STARTER_CODE = `# Welcome to PyDE!
# Press F5 (or the Run button) to run this program.

name = input("What is your name? ")
print(f"Hello, {name}! 👋")

age = input("How old are you? ")
print("Next year you will be", int(age) + 1)
`;

function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** The single open document: new / open / save / save as, with unsaved-change checks. */
export function useDocument() {
  const [doc, setDoc] = useState<PyDocument>({
    id: 1,
    path: null,
    name: "untitled.py",
    text: STARTER_CODE,
    savedText: STARTER_CODE,
  });
  const dirty = doc.text !== doc.savedText;

  const setText = useCallback((text: string) => setDoc((d) => ({ ...d, text })), []);

  const confirmDiscard = useCallback(async () => {
    if (!dirty) return true;
    return backend.confirm(`"${doc.name}" has unsaved changes. Discard them?`, "Unsaved changes");
  }, [dirty, doc.name]);

  const newFile = useCallback(async () => {
    if (!(await confirmDiscard())) return;
    setDoc((d) => ({ id: d.id + 1, path: null, name: "untitled.py", text: "", savedText: "" }));
  }, [confirmDiscard]);

  const openFile = useCallback(async () => {
    try {
      if (!(await confirmDiscard())) return;
      const path = await backend.pickFileToOpen();
      if (!path) return;
      const text = await backend.readTextFile(path);
      setDoc((d) => ({ id: d.id + 1, path, name: fileName(path), text, savedText: text }));
    } catch (error) {
      toast.error("Could not open the file", { description: errorText(error) });
    }
  }, [confirmDiscard]);

  const saveAs = useCallback(async (): Promise<string | null> => {
    try {
      const picked = await backend.pickFileToSave(doc.name);
      if (!picked) return null;
      const path = withPyExtension(picked);
      const text = doc.text;
      await backend.writeTextFile(path, text);
      setDoc((d) => ({ ...d, path, name: fileName(path), savedText: text }));
      return path;
    } catch (error) {
      toast.error("Could not save the file", { description: errorText(error) });
      return null;
    }
  }, [doc.name, doc.text]);

  /** Save to the current path (or ask for one). Resolves to the saved path, or null. */
  const save = useCallback(async (): Promise<string | null> => {
    if (!doc.path) return saveAs();
    try {
      const text = doc.text;
      await backend.writeTextFile(doc.path, text);
      setDoc((d) => ({ ...d, savedText: text }));
      return doc.path;
    } catch (error) {
      toast.error("Could not save the file", { description: errorText(error) });
      return null;
    }
  }, [doc.path, doc.text, saveAs]);

  return { doc, dirty, setText, newFile, openFile, save, saveAs };
}
