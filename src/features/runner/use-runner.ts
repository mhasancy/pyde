import { useCallback, useRef, useState } from "react";
import type { ErrorReport } from "@/features/assistant/explain";
import { backend, type RunRequest } from "@/lib/backend";
import { appendOutput, type OutputSegment, type SegmentKind } from "./output-buffer";

export type RunState = "idle" | "starting" | "running" | "finished" | "failed" | "stopped";

export interface RunOutcome {
  code: number | null;
  stopped: boolean;
  durationMs: number;
  report: ErrorReport | null;
}

function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function exitSummary({ code, stopped, durationMs }: Omit<RunOutcome, "report">): string {
  if (stopped) return "\n■ Stopped.\n";
  const seconds = (durationMs / 1000).toFixed(2);
  return code === 0
    ? `\n✓ Finished in ${seconds} s\n`
    : `\n✗ Exited with code ${code ?? "?"} after ${seconds} s\n`;
}

/** Runs one program at a time and collects its output. */
export function useRunner() {
  const [state, setState] = useState<RunState>("idle");
  const [output, setOutput] = useState<OutputSegment[]>([]);
  const [outcome, setOutcome] = useState<RunOutcome | null>(null);
  const runId = useRef<number | null>(null);
  // Bumped on every start so late events from an earlier run are ignored.
  const generation = useRef(0);

  const append = useCallback((kind: SegmentKind, text: string) => {
    setOutput((previous) => appendOutput(previous, kind, text));
  }, []);

  const start = useCallback(
    async (request: RunRequest) => {
      if (runId.current !== null) await backend.stop(runId.current).catch(() => undefined);
      const current = ++generation.current;
      let exited = false;
      runId.current = null;
      setOutput([]);
      setOutcome(null);
      setState("starting");
      try {
        const id = await backend.run(request, (event) => {
          if (current !== generation.current) return;
          switch (event.event) {
            case "started":
              runId.current = event.data.runId;
              setState("running");
              break;
            case "output":
              append(event.data.stream, event.data.text);
              break;
            case "exited":
              exited = true;
              runId.current = null;
              append("system", exitSummary(event.data));
              setOutcome(event.data);
              setState(
                event.data.stopped ? "stopped" : event.data.code === 0 ? "finished" : "failed",
              );
              break;
          }
        });
        if (current === generation.current && !exited) runId.current = id;
      } catch (error) {
        if (current !== generation.current) return;
        append("system", `${errorText(error)}\n`);
        setState("failed");
      }
    },
    [append],
  );

  const stop = useCallback(async () => {
    if (runId.current === null) return;
    await backend.stop(runId.current).catch((error) => append("system", `${errorText(error)}\n`));
  }, [append]);

  /** Send one line typed by the learner; it is echoed into the output. */
  const sendLine = useCallback(
    async (line: string) => {
      if (runId.current === null) return;
      append("input", `${line}\n`);
      await backend
        .sendInput(runId.current, `${line}\n`)
        .catch((error) => append("system", `${errorText(error)}\n`));
    },
    [append],
  );

  /** End-of-file for `input()` / `sys.stdin.read()`, like Ctrl+D in a terminal. */
  const closeInput = useCallback(async () => {
    if (runId.current === null) return;
    await backend.closeInput(runId.current).catch(() => undefined);
  }, []);

  const clear = useCallback(() => setOutput([]), []);

  const busy = state === "starting" || state === "running";
  return { state, busy, output, outcome, start, stop, sendLine, closeInput, clear };
}
