import { describe, expect, it } from "vite-plus/test";
import type { RunEvent } from "@/lib/backend";
import { decideRunEvent, exitedState, isRunLive } from "./run-events";

const started: RunEvent = { event: "started", data: { runId: 7, python: "python", cwd: "/tmp" } };
const output: RunEvent = { event: "output", data: { stream: "stdout", text: "hi\n" } };
const exited: RunEvent = {
  event: "exited",
  data: { code: 0, stopped: false, durationMs: 12, report: null, variables: null, trace: null },
};

describe("decideRunEvent", () => {
  it("ignores every kind of event from an earlier run", () => {
    for (const event of [started, output, exited]) {
      expect(decideRunEvent(1, 2, event)).toEqual({ kind: "ignore" });
    }
  });

  it("reports the run id once the process starts", () => {
    expect(decideRunEvent(2, 2, started)).toEqual({ kind: "started", runId: 7 });
  });

  it("passes output through with its stream", () => {
    expect(decideRunEvent(2, 2, output)).toEqual({
      kind: "output",
      stream: "stdout",
      text: "hi\n",
    });
  });

  it("passes the debugger payload directly to the paused UI", () => {
    const pause = {
      kind: "paused" as const,
      line: 1,
      frames: [],
      locals: [],
      values: [],
    };
    expect(decideRunEvent(2, 2, { event: "debug", data: pause })).toEqual({
      kind: "pauses",
      pause,
    });
  });

  it("carries the outcome when the process exits", () => {
    expect(decideRunEvent(2, 2, exited)).toEqual({
      kind: "exited",
      outcome: {
        code: 0,
        stopped: false,
        durationMs: 12,
        report: null,
        variables: null,
        trace: null,
        traceSkipped: false,
      },
    });
  });

  it("unwraps the runner's variables list for the outcome", () => {
    const event: RunEvent = {
      ...exited,
      data: { ...exited.data, variables: { variables: [{ name: "x", type: "int", repr: "1" }] } },
    };
    expect(decideRunEvent(2, 2, event)).toEqual({
      kind: "exited",
      outcome: {
        code: 0,
        stopped: false,
        durationMs: 12,
        report: null,
        variables: [{ name: "x", type: "int", repr: "1" }],
        trace: null,
        traceSkipped: false,
      },
    });
  });
});

describe("isRunLive", () => {
  it("keeps the id only while this run is current and has not exited", () => {
    expect(isRunLive(2, 2, false)).toBe(true);
    expect(isRunLive(2, 2, true)).toBe(false); // exited before the invoke call resolved
    expect(isRunLive(1, 2, false)).toBe(false); // stale run, a newer one started
    expect(isRunLive(1, 2, true)).toBe(false);
  });
});

describe("exitedState", () => {
  it("maps the exit facts to the state the learner sees", () => {
    expect(exitedState({ code: 0, stopped: false })).toBe("finished");
    expect(exitedState({ code: 1, stopped: false })).toBe("failed");
    expect(exitedState({ code: null, stopped: false })).toBe("failed");
    expect(exitedState({ code: 0, stopped: true })).toBe("stopped");
    expect(exitedState({ code: 1, stopped: true })).toBe("stopped");
  });
});
