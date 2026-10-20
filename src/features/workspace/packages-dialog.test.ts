import { beforeEach, expect, it, vi } from "vite-plus/test";
import { isValidElement, type ReactElement, type ReactNode } from "react";

const mocks = vi.hoisted(() => ({
  values: [] as unknown[],
  cursor: 0,
  change: vi.fn().mockResolvedValue(undefined),
  focus: vi.fn(),
}));
vi.mock("react", async (original) => ({
  ...(await original<typeof import("react")>()),
  useState(initial: unknown) {
    const slot = mocks.cursor++;
    if (!(slot in mocks.values)) mocks.values[slot] = initial;
    return [
      mocks.values[slot],
      (value: unknown) => {
        mocks.values[slot] = value;
      },
    ];
  },
  useEffect: () => {},
  useRef(initial: unknown) {
    const slot = mocks.cursor++;
    mocks.values[slot] ??= { current: initial };
    return mocks.values[slot];
  },
}));
vi.mock("@/lib/backend", () => ({ backend: { pipChange: mocks.change } }));

import { Button } from "@/components/ui/button";
import { Dialog, DialogContent } from "@/components/ui/dialog";
import { PackagesDialog } from "./packages-dialog";

function elements(tree: ReactNode): ReactElement<Record<string, unknown>>[] {
  if (Array.isArray(tree)) return tree.flatMap(elements);
  if (!isValidElement<{ children?: ReactNode }>(tree)) return [];
  return [tree, ...elements(tree.props.children)];
}
function render() {
  mocks.cursor = 0;
  const shell = elements(
    PackagesDialog({ open: true, onOpenChange: vi.fn(), pythonPath: "python" }),
  );
  const form = shell.find(
    (item) => typeof item.type === "function" && item.type.name === "PackagesContent",
  )!;
  const renderForm = form.type as (props: Record<string, unknown>) => ReactNode;
  return [...shell, ...elements(renderForm(form.props))];
}
function buttons(label: string) {
  return render().filter((item) => item.type === Button && item.props.children === label);
}
function click(button: ReactElement<Record<string, unknown>>) {
  (button.props.onClick as (event: unknown) => void)({ currentTarget: { focus: mocks.focus } });
}

beforeEach(() => {
  mocks.values = [[{ name: "sample-package", version: "1.0" }]];
  vi.clearAllMocks();
});

it("only removes a package after the explicit confirmation; Cancel and Escape keep it", () => {
  click(buttons("Uninstall")[0]!);
  expect(mocks.change).not.toHaveBeenCalled();
  click(buttons("Cancel")[0]!);
  expect(
    render()
      .filter((item) => item.type === Dialog)
      .at(-1)?.props.open,
  ).toBe(false);
  click(buttons("Uninstall")[0]!);
  const prompt = render()
    .filter((item) => item.type === Dialog)
    .at(-1)!;
  (prompt.props.onOpenChange as (open: boolean) => void)(false);
  const content = render()
    .filter((item) => item.type === DialogContent)
    .at(-1)!;
  const preventDefault = vi.fn();
  (content.props.onCloseAutoFocus as (event: unknown) => void)({ preventDefault });
  expect(preventDefault).toHaveBeenCalledOnce();
  expect(mocks.focus).toHaveBeenCalledOnce();
  expect(render().find((item) => item.type === Dialog)?.props.open).toBe(true);
  expect(mocks.change).not.toHaveBeenCalled();
  click(buttons("Uninstall")[0]!);
  click(buttons("Uninstall").at(-1)!);
  expect(mocks.change).toHaveBeenCalledExactlyOnceWith("uninstall", "sample-package", "python");
});
