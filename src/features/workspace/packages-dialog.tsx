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
import { Separator } from "@/components/ui/separator";
import { backend, type PackageInfo } from "@/lib/backend";
import { errorText } from "@/lib/utils";

/**
 * Tools menu > Manage packages…. The list comes from `pip list` on this
 * computer; installing and uninstalling opens pip in its own terminal window,
 * so the learner sees exactly what pip does — same shape as Run in terminal.
 */
function PackagesContent({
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
    // The form mounts once per open, after the previous exit animation finishes.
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

  const install = () => {
    if (!wantedOk) return;
    unloadBackToWork();
    void backend
      .pipChange("install", wanted.trim(), pythonPath || null)
      .then(() => undefined, failed);
  };

  const needle = search.trim().toLowerCase();
  const shown = (packages ?? []).filter((pkg) => pkg.name.toLowerCase().includes(needle));

  return (
    <>
      <DialogHeader>
        <DialogTitle>Manage packages</DialogTitle>
        <DialogDescription>
          Packages are extra libraries your programs can use. The list shows packages installed for
          the Python selected in Settings.
        </DialogDescription>
      </DialogHeader>

      <div className="space-y-1">
        <label className="block text-xs text-muted-foreground" htmlFor="package-search">
          Find in the list
          {packages ? ` (${shown.length} of ${packages.length})` : ""}
        </label>
        <Input
          id="package-search"
          value={search}
          onChange={(event) => setSearch(event.target.value)}
          placeholder="start typing to narrow the list down…"
        />
      </div>

      <div className="h-60 overflow-y-auto rounded border p-1" role="list">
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
                <code className="min-w-0 flex-1 truncate text-sm" title={pkg.name}>
                  {pkg.name}
                </code>
                <span className="w-16 shrink-0 text-right text-xs tabular-nums text-muted-foreground">
                  {pkg.version}
                </span>
                <Button
                  size="sm"
                  variant="ghost"
                  className="h-6 px-2 text-xs text-muted-foreground hover:text-destructive"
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

      <div className="space-y-2">
        <div className="flex items-end gap-2">
          <div className="min-w-0 flex-1 space-y-1">
            <label className="block text-xs text-muted-foreground" htmlFor="package-name">
              Install a new package
            </label>
            <Input
              id="package-name"
              value={wanted}
              onChange={(event) => setWanted(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === "Enter") install();
              }}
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
            onClick={install}
          >
            Install
          </Button>
        </div>
        {note && (
          <p className="text-sm text-muted-foreground" role="status">
            {note}
          </p>
        )}
      </div>

      <Separator />

      <div className="flex justify-between">
        <Button variant="ghost" onClick={reload}>
          Reload list
        </Button>
        <Button variant="secondary" onClick={() => onOpenChange(false)}>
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
    </>
  );
}

export function PackagesDialog(props: Parameters<typeof PackagesContent>[0]) {
  return (
    <Dialog open={props.open} onOpenChange={props.onOpenChange}>
      <DialogContent className="sm:max-w-md">
        <PackagesContent {...props} />
      </DialogContent>
    </Dialog>
  );
}
