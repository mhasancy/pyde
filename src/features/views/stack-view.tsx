import type { FrameInfo } from "@/features/assistant/explain/types";

export interface JumpableProps {
  /**
   * Jump the caret to a line, when the reported lines belong to the file shown
   * in the editor right now. Null means "no jump from here".
   */
  onJump: ((line: number) => void) | null;
}

/** Shortest name of a report frame: just the file's tail, no full path. */
function where(frame: FrameInfo): string {
  const segment = frame.file.replace(/\\/g, "/").split("/").pop() ?? frame.file;
  return `${segment}:${frame.line}`;
}

/** The call stack of the crash: learner rows first, jumpable like everything else. */
export function StackView({
  frames,
  onJump,
}: {
  frames: FrameInfo[] | null;
  onJump: JumpableProps["onJump"];
}) {
  if (!frames) {
    return (
      <div aria-label="Stack" className="min-h-0 flex-1 overflow-auto p-2">
        <p className="p-2 text-sm text-muted-foreground">
          When a program crashes, this shows the calls it was inside.
        </p>
      </div>
    );
  }
  return (
    <div aria-label="Stack" className="min-h-0 flex-1 overflow-auto p-2">
      <ul className="space-y-0.5">
        {frames.map((frame, index) => (
          <li key={index} className={frame.isUser ? "" : "opacity-60"}>
            <FrameRow frame={frame} onJump={frame.isUser ? onJump : null} />
          </li>
        ))}
      </ul>
      {frames.some((frame) => !frame.isUser) && (
        <p className="p-2 text-sm text-muted-foreground">
          Faded rows are inside Python itself, not your file.
        </p>
      )}
    </div>
  );
}

/** What a Thonny Stack view row shows: file:line, the call name, and its code. */
export function FrameRow({ frame, onJump }: { frame: FrameInfo; onJump: JumpableProps["onJump"] }) {
  return (
    <button
      type="button"
      disabled={!onJump}
      onClick={() => onJump?.(frame.line)}
      className="w-full rounded px-2 py-1 text-left hover:bg-accent disabled:cursor-default"
    >
      <div className="flex items-baseline justify-between gap-2">
        <span className="font-mono text-xs text-muted-foreground">{where(frame)}</span>
        <span className="shrink-0 font-mono text-xs">{frame.function}</span>
      </div>
      {frame.code != null && <div className="truncate font-mono text-sm">{frame.code}</div>}
    </button>
  );
}
