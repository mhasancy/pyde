import { Button } from "@/components/ui/button";
import { ValueChip } from "@/components/value-chip";
import type { DebugEvent } from "@/lib/backend";

/** The little bar above the editor while the debugger has the program paused. */
export function DebugBar({
  pause,
  onStep,
}: {
  pause: DebugEvent;
  onStep: (action: string) => void;
}) {
  if (pause.kind === "error") {
    return (
      <div className="flex h-9 shrink-0 items-center border-b bg-card px-3" role="status">
        <span className="truncate text-sm text-muted-foreground">
          The Debugger did not join the program: {pause.message}
        </span>
      </div>
    );
  }
  // Name the call we stopped inside, e.g. inside double; nothing for top-level lines.
  const caller = pause.frames[1] ?? pause.frames[0];
  const inside = caller && caller.function !== "<module>" ? `, inside ${caller.function}` : "";
  return (
    <div className="flex h-9 shrink-0 items-center gap-2 overflow-hidden border-b bg-card px-2">
      <span className="shrink-0 text-sm" role="status">
        Waiting at line {pause.line}
        <span className="text-muted-foreground">{inside}</span>
      </span>
      <div className="flex min-w-0 flex-1 gap-1 overflow-x-auto">
        {pause.values.map((value) => (
          <ValueChip key={value.name} value={value} />
        ))}
      </div>
      {(["over", "into", "out", "resume"] as const).map((action) => (
        <Button
          key={action}
          size="sm"
          variant="ghost"
          className="h-6 px-2 text-xs"
          onClick={() => onStep(action)}
        >
          {STEP_LABELS[action]}
        </Button>
      ))}
    </div>
  );
}

const STEP_LABELS = {
  over: "Step over (F6)",
  into: "Step into (F7)",
  out: "Step out (F8)",
  resume: "Continue (Ctrl+F12)",
} as const;
