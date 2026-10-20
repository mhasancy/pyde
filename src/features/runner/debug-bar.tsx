import { Button } from "@/components/ui/button";
import { ValueChip } from "@/components/value-chip";
import type { DebugEvent } from "@/lib/backend";
import { shortcutLabel } from "@/lib/platform";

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
      <div className="flex h-8 shrink-0 items-center border-b bg-card px-3" role="status">
        <span className="truncate text-sm text-muted-foreground">
          The Debugger did not join the program: {pause.message}
        </span>
      </div>
    );
  }
  // Name the call we stopped inside, e.g. inside double; nothing for top-level lines.
  const caller = pause.frames[1] ?? pause.frames[0];
  const inside = caller && caller.function !== "<module>" ? `, inside ${caller.function}` : "";
  const steps = pause.steps ?? [];
  return (
    <div className="shrink-0 border-b bg-card">
      <div className="flex h-8 items-center gap-2 overflow-hidden px-3">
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
      {steps.length > 1 && (
        // Thonny-style: how this line works itself out, innermost part first.
        <ol
          aria-label="How Python works out this line"
          className="flex flex-wrap items-center gap-x-1 px-3 pb-1.5 font-mono text-xs"
        >
          {steps.map((step, index) => (
            <li key={index} className="flex items-center gap-1">
              {index > 0 && <span className="text-muted-foreground">→</span>}
              <code className={index === steps.length - 1 ? "text-primary" : ""}>{step}</code>
            </li>
          ))}
        </ol>
      )}
    </div>
  );
}

const STEP_LABELS = {
  over: "Step over (F6)",
  into: "Step into (F7)",
  out: "Step out (F8)",
  resume: `Continue (${shortcutLabel("CmdOrCtrl+F12")})`,
} as const;
