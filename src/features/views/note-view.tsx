import { useCallback, useEffect, type Dispatch, type SetStateAction } from "react";
import { Button } from "@/components/ui/button";
import { toast } from "sonner";
import { backend } from "@/lib/backend";
import { errorText } from "@/lib/utils";

/** The sidecar file next to the program: `<name>.pyde-notes`. */
function notesPathOf(programPath: string): string {
  return `${programPath}.pyde-notes`;
}

export interface NoteDraft {
  text: string;
  savedText: string;
}

/** Drafts belong to the workspace so changing files or hiding Notes cannot discard them. */
export function NoteView({
  programPath,
  drafts,
  setDrafts,
}: {
  programPath: string | null;
  drafts: Record<string, NoteDraft>;
  setDrafts: Dispatch<SetStateAction<Record<string, NoteDraft>>>;
}) {
  const draft = programPath ? drafts[programPath] : undefined;
  const text = draft?.text ?? "";
  const saved = draft !== undefined && draft.savedText === text;

  // A new program: read its notes (empty when the sidecar does not exist yet).
  useEffect(() => {
    if (!programPath || draft) return;
    let live = true;
    backend
      .readTextFile(notesPathOf(programPath))
      .then((read) => {
        if (live) {
          setDrafts((current) => ({
            ...current,
            [programPath]: current[programPath] ?? { text: read, savedText: read },
          }));
        }
      })
      .catch(() => {
        if (live) {
          setDrafts((current) => ({
            ...current,
            [programPath]: current[programPath] ?? { text: "", savedText: "" },
          }));
        }
      });
    return () => {
      live = false;
    };
  }, [draft, programPath, setDrafts]);

  const save = useCallback(async () => {
    if (!programPath || !draft) return;
    const note = text;
    await backend
      .writeTextFile(notesPathOf(programPath), note)
      .then(() =>
        setDrafts((current) => ({
          ...current,
          [programPath]: { ...current[programPath]!, savedText: note },
        })),
      )
      .catch((error: unknown) => toast.error(`Could not save the note: ${errorText(error)}`));
  }, [draft, programPath, setDrafts, text]);

  if (!programPath) {
    return (
      <div aria-label="Notes" className="min-h-0 flex-1 overflow-auto p-2">
        <p className="p-2 text-sm text-muted-foreground">
          Save the program first. Then write your notes and choose Save note.
        </p>
      </div>
    );
  }

  return (
    <div aria-label="Notes" className="flex min-h-0 flex-1 flex-col gap-1.5 p-2">
      <textarea
        value={text}
        disabled={!draft}
        onChange={(event) => {
          const text = event.target.value;
          setDrafts((current) => ({
            ...current,
            [programPath]: { ...current[programPath]!, text },
          }));
        }}
        placeholder="What should future-you remember about this program?"
        aria-label="Notes for this program"
        className="min-h-0 flex-1 resize-none rounded-md border bg-background p-2 text-sm outline-none focus:ring-2 focus:ring-ring"
      />
      <div className="flex items-center justify-between text-xs text-muted-foreground">
        <span className="font-mono">{programPath.split(/[\\/]/).pop()!}.pyde-notes</span>
        <span>{saved ? "Saved" : "Not saved yet"}</span>
        <Button size="sm" variant="outline" onClick={() => void save()} disabled={!draft || saved}>
          Save note
        </Button>
      </div>
    </div>
  );
}
