import { MinusIcon, PlusIcon } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { CursorPosition } from "@/features/editor/code-editor";
import type { RunState } from "@/features/runner/use-runner";
import { FONT_SIZES } from "@/lib/settings";
import { cn } from "@/lib/utils";

const STATE_LABEL: Record<RunState, { label: string; dot: string }> = {
  idle: { label: "Ready", dot: "bg-muted-foreground" },
  starting: { label: "Starting…", dot: "bg-ctp-yellow animate-pulse" },
  running: { label: "Running", dot: "bg-ctp-green animate-pulse" },
  finished: { label: "Finished", dot: "bg-ctp-green" },
  failed: { label: "Error", dot: "bg-ctp-red" },
  stopped: { label: "Stopped", dot: "bg-ctp-yellow" },
};

interface StatusBarProps {
  runState: RunState;
  python: string | null;
  cursor: CursorPosition;
  path: string | null;
  fontSize: number;
  onFontSize: (size: number) => void;
}

export function StatusBar({
  runState,
  python,
  cursor,
  path,
  fontSize,
  onFontSize,
}: StatusBarProps) {
  const state = STATE_LABEL[runState];
  return (
    <footer className="flex h-7 shrink-0 items-center gap-4 border-t bg-card px-3 text-xs text-muted-foreground">
      <span className="flex items-center gap-1.5" aria-live="polite">
        <span className={cn("size-2 rounded-full", state.dot)} />
        {state.label}
      </span>
      <span>{python ? `Python ${python}` : "Python not found"}</span>
      {path && (
        <span className="min-w-0 truncate" title={path}>
          {path}
        </span>
      )}
      <span className="ml-auto">
        Ln {cursor.line}, Col {cursor.column}
      </span>
      <span>Spaces: 4</span>
      <span>UTF-8</span>
      <span className="flex items-center gap-0.5">
        <Button
          variant="ghost"
          size="icon-xs"
          aria-label="Smaller text"
          disabled={fontSize <= FONT_SIZES.min}
          onClick={() => onFontSize(fontSize - 1)}
        >
          <MinusIcon />
        </Button>
        <span className="w-9 text-center tabular-nums">{fontSize}px</span>
        <Button
          variant="ghost"
          size="icon-xs"
          aria-label="Larger text"
          disabled={fontSize >= FONT_SIZES.max}
          onClick={() => onFontSize(fontSize + 1)}
        >
          <PlusIcon />
        </Button>
      </span>
    </footer>
  );
}
