import type { ErrorReport } from "@/features/assistant/explain/types";
import { Hint } from "./hint";
import { FrameRow, type JumpableProps } from "./stack-view";

/** Thonny's Exception view: the crash from the last run, without the assistant's words. */
export function ExceptionView({
  report,
  onJump,
}: {
  report: ErrorReport | null;
  onJump: JumpableProps["onJump"];
}) {
  return (
    <div aria-label="Exception" className="min-h-0 flex-1 overflow-auto p-2">
      {!report ? (
        <Hint>No error yet. When a program crashes, the problem lands here.</Hint>
      ) : (
        <div className="space-y-2">
          <div className="rounded-md border p-2">
            <p className="font-mono text-sm font-semibold text-destructive">{report.type}</p>
            <p className="pt-1 text-sm">{report.message}</p>
          </div>
          {report.line != null && (
            <p className="text-sm text-muted-foreground">
              Line {report.line}
              {report.file ? ` of ${report.file.split(/[\\/]/).pop()}` : ""}
            </p>
          )}
          {report.frames.length > 0 && (
            <ul className="space-y-0.5">
              {report.frames.map((frame, index) => (
                <li key={index}>
                  <FrameRow frame={frame} onJump={frame.isUser ? onJump : null} />
                </li>
              ))}
            </ul>
          )}
        </div>
      )}
    </div>
  );
}
