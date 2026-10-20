import { afterEach, beforeEach, expect, it, vi } from "vite-plus/test";
import type { ReactElement } from "react";

const hooks = vi.hoisted(() => ({
  refs: [] as { current: unknown }[],
  cursor: 0,
  effect: undefined as (() => void) | undefined,
}));
vi.mock("react", async (original) => ({
  ...(await original<typeof import("react")>()),
  useRef(initial: unknown) {
    const slot = hooks.cursor++;
    return (hooks.refs[slot] ??= { current: initial });
  },
  useState: () => ["", vi.fn()],
  useLayoutEffect(effect: () => void) {
    hooks.effect = effect;
  },
}));
import { OutputPanel } from "./output-panel";

const scroller = { scrollTop: 100, scrollHeight: 1000, clientHeight: 200, scrollTo: vi.fn() };
const input = { focus: vi.fn() };
const inputRef = { current: input as unknown as HTMLInputElement };
type LogProps = {
  onWheel: (event: { deltaY: number; currentTarget: typeof scroller }) => void;
  onPointerDown: (event: { currentTarget: typeof scroller }) => void;
  onScroll: (event: { currentTarget: typeof scroller }) => void;
  onClick: (event: { currentTarget: typeof scroller }) => void;
  onKeyDown: (event: { key: string; target: unknown; currentTarget: typeof scroller }) => void;
};
function render() {
  hooks.cursor = 0;
  const tree = OutputPanel({
    fontSize: 13,
    output: [{ kind: "stdout", text: "hello" }],
    truncated: false,
    state: "running",
    inputRef,
    onSendLine: vi.fn(),
    onCloseInput: vi.fn(),
  }) as ReactElement<{ children: ReactElement<LogProps> }>;
  hooks.refs[0]!.current = scroller;
  return tree.props.children.props;
}
beforeEach(() => {
  hooks.refs = [];
  scroller.scrollTop = 100;
  scroller.scrollTo.mockClear();
  vi.stubGlobal("window", { matchMedia: () => ({ matches: false }) });
});

afterEach(() => vi.unstubAllGlobals());

it("keeps following during its own smooth scroll, but cancels when the learner scrolls up", () => {
  const log = render();
  hooks.effect?.();
  expect(scroller.scrollTo).toHaveBeenLastCalledWith({ top: 1000, behavior: "smooth" });
  log.onScroll({ currentTarget: scroller });
  expect(hooks.refs[1]!.current).toBe(true);
  log.onWheel({ deltaY: -1, currentTarget: scroller });
  expect(scroller.scrollTo).toHaveBeenLastCalledWith({ top: 100, behavior: "instant" });
  scroller.scrollTo.mockClear();
  hooks.effect?.();
  expect(scroller.scrollTo).not.toHaveBeenCalled();
});

it("resumes at the bottom after a click and leaves input history keys alone", () => {
  const log = render();
  scroller.scrollTop = 800;
  log.onPointerDown({ currentTarget: scroller });
  log.onClick({ currentTarget: scroller });
  expect(hooks.refs[1]!.current).toBe(true);
  log.onKeyDown({ key: "ArrowUp", target: input, currentTarget: scroller });
  expect(hooks.refs[1]!.current).toBe(true);
  log.onKeyDown({ key: "PageUp", target: scroller, currentTarget: scroller });
  expect(hooks.refs[1]!.current).toBe(false);
});

it("follows immediately when reduced motion is enabled", () => {
  vi.stubGlobal("window", { matchMedia: () => ({ matches: true }) });
  render();
  hooks.effect?.();
  expect(scroller.scrollTo).toHaveBeenCalledWith({ top: 1000, behavior: "instant" });
});
