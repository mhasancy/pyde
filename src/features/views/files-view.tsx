import { useEffect, useState } from "react";
import { ArrowUpIcon, FileCodeIcon, FolderIcon } from "lucide-react";
import { toast } from "sonner";
import { backend, type FileEntry } from "@/lib/backend";
import { errorText } from "@/lib/utils";
import { Button } from "@/components/ui/button";

const PYTHON = [".py", ".pyw"];

/** Rows shown before the list stops: huge folders (System32, node_modules)
 * would otherwise build thousands of DOM rows in one render.
 * shortcut: hard 500-row cap, deep browsing stops there — add a search box when
 * learners report needing files deeper in a huge folder. */
const MAX_SHOWN = 500;

/** One path segment above this path ("" when already at a root). */
function parentOf(path: string): string {
  return path
    .split(/[\\/]/)
    .slice(0, -1)
    .join(path.includes("\\") ? "\\" : "/");
}

function joinPath(dir: string, name: string): string {
  const edge = dir.includes("\\") ? "\\" : "/";
  return `${dir.replace(/[\\/]+$/, "")}${edge}${name}`;
}

/** Thonny's Files view: walk the folders around the program, open a file by clicking it. */
export function FilesView({
  startDir,
  onOpen,
}: {
  startDir: string | null;
  onOpen: (path: string) => void;
}) {
  const [dir, setDir] = useState(startDir);
  const [entries, setEntries] = useState<FileEntry[] | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const up = dir ? parentOf(dir) : "";

  useEffect(() => {
    if (!dir) return;
    let live = true;
    backend
      .listFiles(dir)
      .then((found) => {
        if (live) {
          setEntries(found);
          setProblem(null);
        }
      })
      .catch((error: unknown) => {
        if (live) setProblem(errorText(error));
      });
    return () => {
      live = false;
    };
  }, [dir]);

  return (
    <div aria-label="Files" className="flex min-h-0 flex-1 flex-col">
      <div className="flex h-8 shrink-0 items-center gap-1.5 border-b px-2">
        <Button
          variant="ghost"
          size="icon-xs"
          aria-label="Up one folder"
          disabled={!up}
          onClick={() => setDir(up)}
        >
          <ArrowUpIcon aria-hidden="true" className="size-3.5" />
        </Button>
        <span className="truncate text-xs text-muted-foreground" title={dir ?? ""}>
          {dir
            ? `… ${dir
                .split(/[\\/]/)
                .slice(-2)
                .join(dir.includes("\\") ? "\\" : "/")}`
            : "File's folder"}
        </span>
      </div>
      <div className="min-h-0 flex-1 overflow-auto p-2">
        <p className="sr-only">Open a file from the folder of the current program.</p>
        {!dir && (
          <p className="p-2 text-sm text-muted-foreground">
            Save the file and the Files view shows its folder.
          </p>
        )}
        {problem && <p className="p-2 text-sm text-destructive">{problem}</p>}
        <ul className="space-y-0.5">
          {entries?.slice(0, MAX_SHOWN).map((entry) => (
            <li key={entry.name}>
              <button
                type="button"
                className="flex w-full items-center gap-2 rounded px-2 py-1 text-left text-sm hover:bg-accent outline-none focus-visible:bg-accent focus-visible:text-accent-foreground"
                onClick={() => {
                  const path = joinPath(dir!, entry.name);
                  if (entry.isDir) setDir(path);
                  else if (PYTHON.some((ext) => path.toLowerCase().endsWith(ext))) onOpen(path);
                  else toast(`${entry.name} is not a Python file.`);
                }}
              >
                {entry.isDir ? (
                  <FolderIcon
                    aria-hidden="true"
                    className="size-4 shrink-0 text-muted-foreground"
                  />
                ) : (
                  <FileCodeIcon
                    aria-hidden="true"
                    className="size-4 shrink-0 text-muted-foreground"
                  />
                )}{" "}
                <span className="truncate">{entry.name}</span>
              </button>
            </li>
          ))}
        </ul>
        {entries !== null && entries.length > MAX_SHOWN && (
          <p className="p-2 text-sm text-muted-foreground">
            … and {entries.length - MAX_SHOWN} more not shown. Open a folder inside it to keep
            browsing.
          </p>
        )}
        {entries && entries.length === 0 && (
          <p className="p-2 text-sm text-muted-foreground">The folder is empty.</p>
        )}
      </div>
    </div>
  );
}
