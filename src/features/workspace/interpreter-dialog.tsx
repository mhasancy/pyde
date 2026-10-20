import { Loader2Icon } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { backend } from "@/lib/backend";
import { IS_MAC } from "@/lib/platform";

/** Pick which Python interpreter runs the programs (Run menu > Configure interpreter…). */
function InterpreterContent({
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
  // Radix keeps the form mounted through its exit, then resets it on the next open.
  const [path, setPath] = useState(pythonPath);
  const [check, setCheck] = useState<{ ok: boolean; text: string } | null>(null);
  const [testing, setTesting] = useState(false);

  const edit = (value: string) => {
    setPath(value);
    setCheck(null);
  };

  const browse = () =>
    void backend.pickExecutable().then(
      (picked) => picked && edit(picked),
      () => undefined,
    );

  /** Try the typed path and report what it means for the programs. */
  const test = () => {
    if (path.trim() === "") {
      setCheck({
        ok: true,
        text: "Empty: PyDE will find a Python automatically.",
      });
      return;
    }
    setTesting(true);
    void backend
      .detectPython(path)
      .then(
        (info) =>
          setCheck({
            ok: true,
            text: `Works: ${info.version} found at ${info.executable}.`,
          }),
        () =>
          setCheck({
            ok: false,
            text: "This path did not work. Check the folder and file name.",
          }),
      )
      .finally(() => setTesting(false));
  };

  return (
    <>
      <DialogHeader>
        <DialogTitle>Choose Python</DialogTitle>
        <DialogDescription>Which Python runs the programs?</DialogDescription>
      </DialogHeader>

      <div className="space-y-2">
        <label className="block text-sm font-medium" htmlFor="python-path">
          Path to Python
        </label>
        <div className="flex gap-2">
          <Input
            id="python-path"
            value={path}
            onChange={(event) => edit(event.target.value)}
            placeholder={IS_MAC ? "/usr/bin/python3" : "C:\\Python312\\python.exe"}
            spellCheck={false}
            aria-invalid={check?.ok === false}
            aria-describedby="python-path-status"
          />
          <Button variant="outline" onClick={browse}>
            Browse…
          </Button>
        </div>
        <div className="flex items-start justify-between gap-3">
          <p id="python-path-status" role="status" className="min-w-0 text-sm">
            {check ? (
              <span className={check.ok ? "text-ctp-green" : "text-destructive"}>{check.text}</span>
            ) : (
              <span className="text-muted-foreground">
                {problem ??
                  (detected
                    ? `Using ${detected}${pythonPath ? "" : " (found automatically)"}.`
                    : null)}
              </span>
            )}
          </p>
          {path !== "" && (
            <button
              type="button"
              className="shrink-0 text-sm text-muted-foreground underline hover:text-foreground"
              onClick={() => edit("")}
            >
              Use automatic
            </button>
          )}
        </div>
      </div>

      <DialogFooter>
        <Button variant="outline" onClick={test} disabled={testing}>
          {testing && <Loader2Icon className="animate-spin" />}
          Test path
        </Button>
        <Button onClick={() => onSave(path.trim())} disabled={path.trim() === pythonPath.trim()}>
          Save
        </Button>
      </DialogFooter>
    </>
  );
}

export function InterpreterDialog(props: Parameters<typeof InterpreterContent>[0]) {
  return (
    <Dialog open={props.open} onOpenChange={props.onOpenChange}>
      <DialogContent className="sm:max-w-md">
        <InterpreterContent {...props} />
      </DialogContent>
    </Dialog>
  );
}
