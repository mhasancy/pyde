import { useCallback, useEffect, useRef, useState } from "react";
import { backend, type DebugEvent, type RunRequest } from "@/lib/backend";
import { appendOutput, EMPTY_OUTPUT, type OutputBuffer, type SegmentKind } from "./output-buffer";
import {
  decideRunEvent,
  exitedState,
  isRunLive,
  type RunOutcome,
  type RunState,
} from "./run-events";
import { errorText } from "@/lib/utils";

export type { RunOutcome, RunState } from "./run-events";
export type { DebugEvent } from "@/lib/backend";

function exitSummary({ code, stopped, durationMs }: Omit<RunOutcome, "report">): string {
  if (stopped) return "\n■ Stopped.\n";
  const seconds = (durationMs / 1000).toFixed(2);
  return code === 0
    ? `\n✓ Finished in ${seconds} s\n`
    : `\n✗ Exited with code ${code ?? "?"} after ${seconds} s\n`;
}

/** Runs one program at a time and collects its output. */
export function useRunner({
  onExit,
  onPause,
}: { onExit?: (outcome: RunOutcome) => void; onPause?: (pause: DebugEvent) => void } = {}) {
  const onExitRef = useRef(onExit);
  const onPauseRef = useRef(onPause);
  useEffect(() => {
    onExitRef.current = onExit;
    onPauseRef.current = onPause;
  });
  const [state, setState] = useState<RunState>("idle");
  const [buffer, setBuffer] = useState<OutputBuffer>(EMPTY_OUTPUT);
  const [outcome, setOutcome] = useState<RunOutcome | null>(null);
  const [pause, setPause] = useState<DebugEvent | null>(null);
  const runId = useRef<number | null>(null);
  // The runner reads one command per pause; one sent while it runs would skip the next pause.
  const pausedRef = useRef(false);
  // Bumped on every start so late events from an earlier run are ignored.
  const generation = useRef(0);
  // `busy` is React state and lags behind fast key repeats, so a ref blocks a second start
  // in the same tick, which would spawn a process no one can see or stop.
  const busyRef = useRef(false);
  // Output is gathered and painted once per frame: a program printing in a tight
  // loop then costs one render per frame instead of one per event.
  const pending = useRef<[SegmentKind, string][]>([]);
  const frame = useRef<number | null>(null);

  const append = useCallback((kind: SegmentKind, text: string) => {
    pending.current.push([kind, text]);
    if (frame.current !== null) return;
    frame.current = requestAnimationFrame(() => {
      frame.current = null;
      const parts = pending.current;
      pending.current = [];
      setBuffer((previous) =>
        parts.reduce((buffer, [kind, text]) => appendOutput(buffer, kind, text), previous),
      );
    });
  }, []);

  const dropPending = useCallback(() => {
    pending.current = [];
    if (frame.current !== null) cancelAnimationFrame(frame.current);
    frame.current = null;
  }, []);

  const start = useCallback(
    async (request: RunRequest) => {
      if (busyRef.current) return;
      busyRef.current = true;
      const current = ++generation.current;
      let exited = false;
      runId.current = null;
      dropPending();
      setBuffer(EMPTY_OUTPUT);
      setOutcome(null);
      setPause(null);
      pausedRef.current = false;
      setState("starting");
      try {
        const id = await backend.run(request, (event) => {
          const action = decideRunEvent(current, generation.current, event);
          switch (action.kind) {
            case "ignore":
              return;
            case "started":
              runId.current = action.runId;
              setState("running");
              return;
            case "output":
              append(action.stream, action.text);
              return;
            case "pauses":
              pausedRef.current = action.pause.kind === "paused";
              setPause(action.pause);
              onPauseRef.current?.(action.pause);
              return;
            case "exited":
              exited = true;
              runId.current = null;
              busyRef.current = false;
              pausedRef.current = false;
              setPause(null);
              append("system", exitSummary(action.outcome));
              setOutcome(action.outcome);
              setState(exitedState(action.outcome));
              onExitRef.current?.(action.outcome);
          }
        });
        if (isRunLive(current, generation.current, exited)) runId.current = id;
      } catch (error) {
        busyRef.current = false;
        if (current !== generation.current) return;
        append("system", `${errorText(error)}\n`);
        setState("failed");
      }
    },
    [append, dropPending],
  );

  const stop = useCallback(async () => {
    if (runId.current === null) return;
    await backend.stop(runId.current).catch((error) => append("system", `${errorText(error)}\n`));
  }, [append]);

  /** Tell a paused program to continue: "over", "into", "out", "resume" or "run_to". */
  const debugCommand = useCallback(async (action: string, line?: number) => {
    if (runId.current === null || !pausedRef.current) return;
    pausedRef.current = false;
    setPause(null);
    await backend.debugCommand(runId.current, action, line).catch(() => undefined);
  }, []);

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

  const clear = useCallback(() => {
    dropPending();
    setBuffer(EMPTY_OUTPUT);
  }, [dropPending]);

  const busy = state === "starting" || state === "running";
  return {
    state,
    busy,
    output: buffer.segments,
    outputTruncated: buffer.truncated,
    outcome,
    pause,
    start,
    stop,
    debugCommand,
    sendLine,
    closeInput,
    clear,
  };
}
