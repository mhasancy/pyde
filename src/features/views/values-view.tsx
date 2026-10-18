import type { ValueInfo } from "@/features/assistant/explain/types";
import { Hint } from "./hint";

/**
 * The Variables view (one line per name) and the Heap view (every fact the
 * runner could say about a value). Values come from the end of the last run.
 */
export function ValuesView({
  title,
  values,
  detail,
  onSelect,
}: {
  title: string;
  values: ValueInfo[] | null;
  detail?: boolean;
  onSelect?: (value: ValueInfo) => void;
}) {
  return (
    <div aria-label={title} className="min-h-0 flex-1 overflow-auto p-2">
      {values === null ? (
        <Hint>
          Run a program and its top-level names appear here when it ends.
          <br />
          Stop breaks before the values are gathered.
        </Hint>
      ) : values.length === 0 ? (
        <Hint>The program finished without leaving a top-level value.</Hint>
      ) : (
        <ul className="space-y-0.5">
          {values.map((value) => (
            <li key={value.name}>
              <button
                type="button"
                disabled={!onSelect}
                onClick={() => onSelect?.(value)}
                className="w-full rounded px-2 py-1 text-left hover:bg-accent disabled:cursor-default"
              >
                <div className="flex items-baseline justify-between gap-2">
                  <span className="shrink-0 font-mono text-sm text-primary">{value.name}</span>
                  {detail ? (
                    <span className="truncate font-mono text-xs text-muted-foreground">
                      {value.repr}
                    </span>
                  ) : (
                    <span className="truncate font-mono text-sm text-muted-foreground">
                      {value.repr}
                    </span>
                  )}
                </div>
                {detail && (
                  <div className="flex flex-wrap gap-1 pt-1">
                    <span className="rounded-sm bg-muted px-1.5 py-0.5 text-xs">{value.type}</span>
                    {value.length !== undefined && (
                      <span className="rounded-sm bg-muted px-1.5 py-0.5 text-xs">
                        length {value.length}
                      </span>
                    )}
                    {value.keys?.map((key) => (
                      <span key={key} className="rounded-sm bg-muted px-1.5 py-0.5 text-xs">
                        {key}
                      </span>
                    ))}
                  </div>
                )}
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
