import { useCallback, useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import { toast } from "sonner";
import { backend } from "@/lib/backend";
import { errorText } from "@/lib/utils";

/** The sidecar file next to the program: `<name>.pyde-notes`. */
function notesPathOf(programPath: string): string {
  return `${programPath}.pyde-notes`;
}

/** Thonny's Notes view: your own sticky notes about the program, kept beside it. */
export function NoteView({ programPath }: { programPath: string | null }) {
  const [text, setText] = useState("");
  // Everything the learner typed since the last save; null means "not saved yet".
  const [savedText, setSavedText] = useState<string | null>(null);
  const saved = savedText !== null && savedText === text;

  // A new program: read its notes (empty when the sidecar does not exist yet).
  useEffect(() => {
    if (!programPath) return;
    let live = true;
    backend
      .readTextFile(notesPathOf(programPath))
      .then((read) => {
        if (live) {
          setText(read);
          setSavedText(read);
        }
      })
      .catch(() => {
        if (live) {
          setText("");
          setSavedText("");
        }
      });
    return () => {
      live = false;
    };
  }, [programPath]);

  const save = useCallback(async () => {
    if (!programPath) return;
    const note = text;
    await backend
      .writeTextFile(notesPathOf(programPath), note)
      .then(() => setSavedText(note))
      .catch((error: unknown) => toast.error(`Could not save the note: ${errorText(error)}`));
  }, [programPath, text]);

  if (!programPath) {
    return (
      <div aria-label="Notes" className="min-h-0 flex-1 overflow-auto p-2">
        <p className="p-2 text-sm text-muted-foreground">
          Save the program, then notes save themselves in a neighbour file.
        </p>
      </div>
    );
  }

  return (
    <div aria-label="Notes" className="flex min-h-0 flex-1 flex-col gap-1.5 p-2">
      <textarea
        value={text}
        onChange={(event) => {
          setText(event.target.value);
          setSavedText(null);
        }}
        placeholder="What should future-you remember about this program?"
        aria-label="Notes for this program"
        className="min-h-0 flex-1 resize-none rounded-md border bg-background p-2 text-sm outline-none focus:ring-2 focus:ring-ring"
      />
      <div className="flex items-center justify-between text-xs text-muted-foreground">
        <span className="font-mono">{programPath.split(/[\\/]/).pop()!}.pyde-notes</span>
        <span>{saved ? "Saved" : "Not saved yet"}</span>
        <Button size="sm" variant="outline" onClick={() => void save()} disabled={saved}>
          Save note
        </Button>
      </div>
    </div>
  );
}
