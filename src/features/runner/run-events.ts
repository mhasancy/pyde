import type { ErrorReport, ValueInfo } from "@/features/assistant/explain/types";
import type { DebugEvent, RunEvent, StreamName, TraceLine } from "@/lib/backend";

export type RunState = "idle" | "starting" | "running" | "finished" | "failed" | "stopped";

export interface RunOutcome {
  code: number | null;
  stopped: boolean;
  durationMs: number;
  report: ErrorReport | null;
  /** The program's top-level values when it ended; null when there are none. */
  variables: ValueInfo[] | null;
  /** Recorded per-line values from the Bird's eye trace; null without a trace run. */
  trace: TraceLine[] | null;
  /** True when the trace used its size limit and dropped older lines. */
  traceSkipped: boolean;
}

/** What one runner event means for the UI: nothing, or one concrete change. */
export type RunEventAction =
  | { kind: "ignore" }
  | { kind: "started"; runId: number }
  | { kind: "output"; stream: StreamName; text: string }
  | { kind: "pauses"; pause: DebugEvent }
  | { kind: "exited"; outcome: RunOutcome };

/**
 * `thisRun` is the generation captured when a run started, `currentRun` the generation now.
 * Events from an earlier run are ignored, so a late event can never touch the next run.
 */
export function decideRunEvent(
  thisRun: number,
  currentRun: number,
  event: RunEvent,
): RunEventAction {
  if (thisRun !== currentRun) return { kind: "ignore" };
  switch (event.event) {
    case "started":
      return { kind: "started", runId: event.data.runId };
    case "output":
      return { kind: "output", stream: event.data.stream, text: event.data.text };
    case "debug":
      return { kind: "pauses", pause: event.data };
    case "exited": {
      const { variables, trace, ...base } = event.data;
      return {
        kind: "exited",
        outcome: {
          ...base,
          variables: variables?.variables ?? null,
          trace: trace?.lines ?? null,
          traceSkipped: trace?.skipped ?? false,
        },
      };
    }
  }
}

/**
 * Whether the id returned by `backend.run` is still worth keeping: the run is the current one and
 * has not exited already (the process can finish before the invoke call resolves).
 */
export function isRunLive(thisRun: number, currentRun: number, exited: boolean): boolean {
  return thisRun === currentRun && !exited;
}

/** The state shown after the process exits; "Stopped" wins over the exit code. */
export function exitedState(outcome: Pick<RunOutcome, "code" | "stopped">): RunState {
  return outcome.stopped ? "stopped" : outcome.code === 0 ? "finished" : "failed";
}
