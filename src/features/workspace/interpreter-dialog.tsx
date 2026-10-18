import { useState } from "react";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { backend } from "@/lib/backend";

/** Pick which Python interpreter runs the programs (Run menu > Configure interpreter…). */
export function InterpreterDialog({
  open,
  onOpenChange,
  pythonPath,
  detected,
  problem,
  onSave,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  pythonPath: string;
  /** Version line shown for the currently chosen interpreter ("Python 3.12.1"). */
  detected: string | null;
  problem: string | null;
  onSave: (pythonPath: string) => void;
}) {
  // The parent remounts this dialog on each open, so the typed path resets for free.
  const [path, setPath] = useState(pythonPath);
  const [check, setCheck] = useState<string | null>(null);

  /** Try the typed path and report what it means for the programs. */
  const test = () => {
    if (path.trim() === "") {
      setCheck("Leave empty to let PyDE find a Python automatically.");
      return;
    }
    void backend.detectPython(path).then(
      (info) => setCheck(`Works: ${info.version} found at ${info.executable}.`),
      () => setCheck("This path did not work. Check the folder and file name."),
    );
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>Interpreter configuration</DialogTitle>
          <DialogDescription>
            Which Python runs the programs? Leave the box empty to let PyDE find a Python
            automatically.
          </DialogDescription>
        </DialogHeader>

        <label className="text-sm" htmlFor="python-path">
          Path to python.exe
        </label>
        <Input
          id="python-path"
          value={path}
          onChange={(event) => setPath(event.target.value)}
          placeholder="C:\Users\you\AppData\Local\Programs\Python\Python312\python.exe"
          spellCheck={false}
        />
        {check && (
          <p className="text-sm text-muted-foreground" role="status">
            {check}
          </p>
        )}
        {!check && (
          <p className="text-sm text-muted-foreground">
            {problem ?? (detected ? `Using ${detected} right now.` : null)}
          </p>
        )}

        <div className="flex justify-end gap-2">
          <Button variant="ghost" onClick={test}>
            Test path
          </Button>
          <Button onClick={() => onSave(path.trim())}>Save</Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
