import { ValueChip } from "@/components/value-chip";
import type { TraceLine } from "@/lib/backend";
import { Hint } from "./hint";
import type { JumpableProps } from "./stack-view";

/**
 * The Bird's eye view: every executed line of the last trace run, with the
 * values the names on that line had after it. Calm version of Python Tutor,
 * but recorded on this computer only.
 */
export function BirdseyeView({
  lines,
  source,
  skipped,
  onJump,
}: {
  lines: TraceLine[] | null;
  /** The text of the program that was traced, for showing each line. */
  source: string | null;
  skipped: boolean;
  onJump: JumpableProps["onJump"];
}) {
  if (!lines) {
    return (
      <div aria-label="Bird's eye trace" className="min-h-0 flex-1 overflow-auto p-2">
        <Hint>
          Run &ldquo;Trace values on every line&rdquo; from the Run menu, and every line shows the
          values the names on it had here.
        </Hint>
      </div>
    );
  }
  const rows = source?.split("\n") ?? [];
  return (
    <div aria-label="Bird's eye trace" className="min-h-0 flex-1 overflow-auto p-2">
      <ul className="space-y-0.5">
        {lines.map((record) => {
          const sourceLine = rows[record.line - 1] ?? "";
          return (
            <li key={record.line}>
              <button
                type="button"
                disabled={!onJump}
                onClick={() => onJump?.(record.line)}
                className="w-full rounded px-2 py-1 text-left hover:bg-accent disabled:cursor-default"
              >
                <div className="flex items-baseline gap-2">
                  <span className="w-8 shrink-0 text-right font-mono text-xs text-muted-foreground">
                    {record.line}
                  </span>
                  <span className="truncate font-mono text-sm">{sourceLine.trim()}</span>
                </div>
                {record.values.length > 0 && (
                  <div className="flex flex-wrap gap-1 pl-10 pt-0.5">
                    {record.values.map((value) => (
                      <ValueChip key={value.name} value={value} />
                    ))}
                  </div>
                )}
              </button>
            </li>
          );
        })}
      </ul>
      {skipped && (
        <p className="p-2 text-sm text-muted-foreground">
          The trace stopped recording after 500 lines; the rest of the program ran normally.
        </p>
      )}
    </div>
  );
}
