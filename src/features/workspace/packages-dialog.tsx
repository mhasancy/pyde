import { useEffect, useRef, useState } from "react";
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
import { backend, type PackageInfo } from "@/lib/backend";
import { errorText } from "@/lib/utils";

/**
 * Tools menu > Manage packages…. The list comes from `pip list` on this
 * computer; installing and uninstalling opens pip in its own terminal window,
 * so the learner sees exactly what pip does — same shape as Run in terminal.
 */
export function PackagesDialog({
  open,
  onOpenChange,
  pythonPath,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  pythonPath: string;
}) {
  const [packages, setPackages] = useState<PackageInfo[] | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [search, setSearch] = useState("");
  const [wanted, setWanted] = useState("");
  const [note, setNote] = useState<string | null>(null);
  const [removing, setRemoving] = useState<PackageInfo | null>(null);
  const [removeOpen, setRemoveOpen] = useState(false);
  const removeButton = useRef<HTMLButtonElement | null>(null);

  /** Ask pip what is installed; used on open and by the Reload button. */
  const load = () => {
    setPackages(null);
    setProblem(null);
    void backend.pipList(pythonPath || null).then(
      (list) => setPackages(list),
      (error) => setProblem(errorText(error)),
    );
  };

  useEffect(() => {
    // Runs once per open: the App remounts this dialog with a key.
    load();
    // eslint-disable-next-line react-hooks/exhaustive-deps -- one fetch per remount
  }, []);

  /** A name pip can take: no flags, no spaces, no slashes. */
  const wantedOk = /^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(wanted.trim());

  const unloadBackToWork = () => {
    setNote(
      "pip is working in the console window that opened. Read what it says there, then press Reload to refresh this list.",
    );
    setWanted("");
  };
  const failed = (error: unknown) => {
    setNote(errorText(error));
  };

  /** Remove a package, but only after the learner says so. */
  const uninstall = (pkg: PackageInfo) => {
    setRemoveOpen(false);
    unloadBackToWork();
    void backend.pipChange("uninstall", pkg.name, pythonPath || null).then(() => undefined, failed);
  };

  const reload = load;

  const needle = search.trim().toLowerCase();
  const shown = (packages ?? []).filter((pkg) => pkg.name.toLowerCase().includes(needle));

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>Manage packages</DialogTitle>
          <DialogDescription>
            Packages are extra libraries your programs can use. The list shows what is installed on
            this computer.
          </DialogDescription>
        </DialogHeader>

        <label className="text-xs text-muted-foreground" htmlFor="package-search">
          Find in the list
        </label>
        <Input
          id="package-search"
          value={search}
          onChange={(event) => setSearch(event.target.value)}
          placeholder="start typing to narrow the list down…"
        />

        <div className="max-h-60 min-h-32 overflow-y-auto rounded border p-1" role="list">
          {problem === null && packages === null ? (
            <p className="p-2 text-sm text-muted-foreground">
              Asking pip which packages are here… This can take a few seconds.
            </p>
          ) : problem !== null ? (
            <p className="p-2 text-sm text-destructive">{problem}</p>
          ) : shown.length === 0 ? (
            <p className="p-2 text-sm text-muted-foreground">
              {packages?.length === 0
                ? "Nothing is installed yet. Type the name of a package below to install one."
                : "No package name matches the search."}
            </p>
          ) : (
            <ul className="space-y-0.5">
              {shown.map((pkg) => (
                <li
                  key={pkg.name}
                  role="listitem"
                  className="flex items-center justify-between gap-2 rounded px-2 py-1 hover:bg-accent"
                >
                  <code className="text-sm">{pkg.name}</code>
                  <span className="text-xs text-muted-foreground">{pkg.version}</span>
                  <Button
                    size="sm"
                    variant="ghost"
                    className="h-6 px-2 text-xs"
                    onClick={(event) => {
                      removeButton.current = event.currentTarget;
                      setRemoving(pkg);
                      setRemoveOpen(true);
                    }}
                  >
                    Uninstall
                  </Button>
                </li>
              ))}
            </ul>
          )}
        </div>

        <div className="flex items-end gap-2">
          <div className="min-w-0 flex-1 space-y-1">
            <label className="text-xs text-muted-foreground" htmlFor="package-name">
              Install a new package
            </label>
            <Input
              id="package-name"
              value={wanted}
              onChange={(event) => setWanted(event.target.value)}
              placeholder="e.g. pygame"
              spellCheck={false}
            />
          </div>
          <Button
            disabled={!wantedOk}
            title={
              wanted.trim() === "" || wantedOk
                ? undefined
                : "Use letters, numbers, dots, dashes or underscores only."
            }
            onClick={() => {
              unloadBackToWork();
              void backend
                .pipChange("install", wanted.trim(), pythonPath || null)
                .then(() => undefined, failed);
            }}
          >
            Install
          </Button>
        </div>

        {note && (
          <p className="text-sm text-muted-foreground" role="status">
            {note}
          </p>
        )}

        <div className="flex justify-between">
          <Button variant="ghost" onClick={reload}>
            Reload list
          </Button>
          <Button variant="ghost" onClick={() => onOpenChange(false)}>
            Done
          </Button>
        </div>
        <Dialog open={removeOpen} onOpenChange={setRemoveOpen}>
          <DialogContent
            showCloseButton={false}
            onCloseAutoFocus={(event) => {
              event.preventDefault();
              removeButton.current?.focus();
            }}
          >
            <DialogHeader>
              <DialogTitle>Remove {removing?.name}?</DialogTitle>
              <DialogDescription>
                Programs that use this package will stop working. You can install it again later.
              </DialogDescription>
            </DialogHeader>
            <DialogFooter>
              <Button variant="secondary" autoFocus onClick={() => setRemoveOpen(false)}>
                Cancel
              </Button>
              <Button variant="destructive" onClick={() => removing && uninstall(removing)}>
                Uninstall
              </Button>
            </DialogFooter>
          </DialogContent>
        </Dialog>
      </DialogContent>
    </Dialog>
  );
}
