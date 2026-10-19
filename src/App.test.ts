import { beforeEach, expect, it, vi } from "vite-plus/test";
import { isValidElement, type ReactElement, type ReactNode } from "react";
import type { RunOutcome } from "@/features/runner/use-runner";
import type { DebugEvent } from "@/lib/backend";

const mocks = vi.hoisted(() => ({
  values: [] as unknown[],
  cursor: 0,
  onExit: undefined as ((outcome: RunOutcome) => void) | undefined,
  onPause: undefined as ((pause: DebugEvent) => void) | undefined,
  program: { state: "idle", busy: false, outcome: null, pause: null, output: [], stop: vi.fn() },
  shell: { state: "running", busy: true, outcome: null, pause: null, output: [], stop: vi.fn() },
}));
vi.mock("react", async (original) => ({
  ...(await original<typeof import("react")>()),
  useState(initial: unknown) {
    const slot = mocks.cursor++;
    if (!(slot in mocks.values))
      mocks.values[slot] = typeof initial === "function" ? initial() : initial;
    return [
      mocks.values[slot],
      (update: unknown) => {
        mocks.values[slot] = typeof update === "function" ? update(mocks.values[slot]) : update;
      },
    ];
  },
  useRef: (current: unknown) => ({ current }),
  useEffect: () => {},
  useMemo: (value: () => unknown) => value(),
  useCallback: (value: unknown) => value,
}));
vi.mock("@/features/runner/use-runner", () => ({
  useRunner: (options?: { onExit: typeof mocks.onExit; onPause: typeof mocks.onPause }) => {
    if (!options) return mocks.shell;
    mocks.onExit = options.onExit;
    mocks.onPause = options.onPause;
    return mocks.program;
  },
}));
vi.mock("@/features/files/use-document", () => ({
  useDocument: () => ({
    doc: { id: 1, path: null, name: "untitled.py", text: "", savedText: "" },
    docs: [{ id: 1, name: "untitled.py", text: "", savedText: "" }],
    dirtyDocs: [],
  }),
}));
vi.mock("@/features/files/use-close-guard", () => ({ useCloseGuard: () => ({ question: null }) }));
vi.mock("@/features/theme/theme-context", () => ({
  useTheme: () => ({ theme: { flavor: "mocha", accent: "blue" } }),
}));
vi.mock("@/lib/use-settings", () => ({
  useSettings: () => ({ settings: { fontSize: 15, tabSize: 4, pythonPath: "" } }),
}));
vi.mock("react-resizable-panels", () => ({ useDefaultLayout: () => ({}) }));

import App from "./App";
import { MenuBar } from "@/features/workspace/menu-bar";
import { Toolbar } from "@/features/workspace/toolbar";
import { RunnerPanels } from "@/features/runner/runner-panels";
import { ViewsDock } from "@/features/views/views-dock";

function find<P>(tree: ReactNode, component: unknown): ReactElement<P> {
  function visit(node: ReactNode): ReactElement<P> | undefined {
    if (Array.isArray(node)) return node.map(visit).find(Boolean);
    if (!isValidElement<{ children?: ReactNode }>(node)) return;
    if (node.type === component) return node as ReactElement<P>;
    return visit(node.props.children);
  }
  const result = visit(tree);
  if (!result) throw new Error("Component not found");
  return result;
}
function render() {
  mocks.cursor = 0;
  return App();
}
type Props<T> = T extends (props: infer P) => unknown ? P : never;

beforeEach(() => {
  mocks.values = [];
  vi.clearAllMocks();
});

it("keeps script controls independent while Shell is selected", () => {
  let tree = render();
  find<Props<typeof RunnerPanels>>(tree, RunnerPanels).props.onTabChange("shell");
  tree = render();
  const menu = find<Props<typeof MenuBar>>(tree, MenuBar).props;
  const toolbar = find<Props<typeof Toolbar>>(menu.toolbar, Toolbar).props;
  expect(toolbar.runState).toBe("idle");
  expect(menu.shellSelected).toBe(true);
  toolbar.onStop();
  expect(mocks.program.stop).toHaveBeenCalledOnce();
  expect(mocks.shell.stop).not.toHaveBeenCalled();
  menu.onInterrupt();
  expect(mocks.shell.stop).toHaveBeenCalledOnce();
});

it("reveals error help after a debug pause, giving errors priority over traces", () => {
  render();
  mocks.onPause?.({ kind: "paused", line: 1, locals: [], frames: [], values: [], steps: [] });
  expect(find<Props<typeof ViewsDock>>(render(), ViewsDock).props.active).toBe("variables");
  const outcome: RunOutcome = {
    code: 1,
    stopped: false,
    durationMs: 1,
    variables: null,
    traceSkipped: false,
    report: {
      version: 1,
      kind: "runtime",
      type: "ZeroDivisionError",
      message: "division by zero",
      file: "untitled.py",
      line: 1,
      column: null,
      endLine: null,
      endColumn: null,
      sourceLine: "1/0",
      frames: [],
      values: [],
      locals: [],
      details: {},
    },
    trace: [],
  };
  mocks.onExit?.(outcome);
  expect(find<Props<typeof ViewsDock>>(render(), ViewsDock).props.active).toBe("assistant");
  mocks.onExit?.({ ...outcome, code: 0, report: null });
  expect(find<Props<typeof ViewsDock>>(render(), ViewsDock).props.active).toBe("birdseye");
});
