import type { ValueInfo } from "@/features/assistant/explain/types";
import { Hint } from "./hint";

/** Thonny's Object inspector: everything now known about one selected value. */
export function InspectorView({
  value,
  onClear,
}: {
  value: ValueInfo | null;
  onClear: () => void;
}) {
  return (
    <div aria-label="Object inspector" className="min-h-0 flex-1 overflow-auto p-2">
      {!value ? (
        <Hint>Click a value in Variables or Heap to look at it here.</Hint>
      ) : (
        <div className="space-y-2">
          <header className="flex items-baseline justify-between gap-2">
            <h3 className="font-mono text-sm font-semibold text-primary">{value.name}</h3>
            <button
              type="button"
              onClick={onClear}
              className="text-xs text-muted-foreground underline hover:text-foreground"
            >
              Close
            </button>
          </header>
          <p className="font-mono text-xs text-muted-foreground">{value.type}</p>
          <pre className="wrap-anywhere rounded-md border bg-muted/40 p-2 font-mono text-sm whitespace-pre-wrap">
            {value.repr}
          </pre>
          {value.length !== undefined && (
            <p className="text-sm">
              Holds {value.length === 1 ? "1 item" : `${value.length} items`}.
            </p>
          )}
          {value.keys && (
            <div className="space-y-1">
              <p className="text-sm text-muted-foreground">
                First {value.keys.length === 1 ? "key" : `${value.keys.length} keys`}:
              </p>
              <ul className="flex flex-wrap gap-1">
                {value.keys.map((key) => (
                  <li key={key} className="rounded-sm bg-muted px-1.5 py-0.5 font-mono text-xs">
                    {key}
                  </li>
                ))}
              </ul>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
