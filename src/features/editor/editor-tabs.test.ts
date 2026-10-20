import { beforeEach, expect, it, vi } from "vite-plus/test";
import { isValidElement, type ReactElement, type ReactNode } from "react";
import { EditorTabs, type EditorTab } from "./editor-tabs";

const hooks = vi.hoisted(() => ({ value: undefined as unknown }));
vi.mock("react", async (original) => ({
  ...(await original<typeof import("react")>()),
  useRef: () => ({ current: null }),
  useState(initial: unknown) {
    hooks.value ??= initial;
    return [
      hooks.value,
      (next: unknown) => {
        hooks.value =
          typeof next === "function" ? (next as (previous: unknown) => unknown)(hooks.value) : next;
      },
    ];
  },
}));

function elements(node: ReactNode): ReactElement<Record<string, unknown>>[] {
  if (Array.isArray(node)) return node.flatMap(elements);
  if (!isValidElement<{ children?: ReactNode }>(node)) return [];
  return [node, ...elements(node.props.children)];
}
function render(tabs: EditorTab[]) {
  const props = { tabs, activeId: tabs[0]!.id, onSelect: vi.fn(), onClose: vi.fn() };
  EditorTabs(props);
  return elements(EditorTabs(props));
}
beforeEach(() => {
  hooks.value = undefined;
});

it("keeps a closed file tab inert until its own exit finishes", () => {
  const first = { id: 1, name: "first.py", dirty: false };
  const second = { id: 2, name: "second.py", dirty: false };
  render([first, second]);
  const rows = render([first]);
  const closing = rows.find((row) => row.props["data-state"] === "closed")!;
  expect(closing.props.inert).toBe(true);
  const end = closing.props.onAnimationEnd as (event: {
    target: unknown;
    currentTarget: unknown;
  }) => void;
  const target = {};
  end({ target: {}, currentTarget: target });
  expect(render([first]).filter((row) => row.props["data-state"] === "closed")).toHaveLength(1);
  end({ target, currentTarget: target });
  expect(render([first]).filter((row) => row.props["data-state"] === "closed")).toHaveLength(0);
});

it("cancels the closing state when a tab returns during its exit", () => {
  const first = { id: 1, name: "first.py", dirty: false };
  const second = { id: 2, name: "second.py", dirty: false };
  render([first, second]);
  render([first]);
  expect(
    render([first, second]).filter((row) => row.props["data-state"] === "closed"),
  ).toHaveLength(0);
});
