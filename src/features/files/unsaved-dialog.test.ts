import { expect, it, vi } from "vite-plus/test";
import { isValidElement, type ReactElement, type ReactNode } from "react";

const state = vi.hoisted(() => ({ names: undefined as readonly string[] | null | undefined }));
vi.mock("react", async (original) => ({
  ...(await original<typeof import("react")>()),
  useState(initial: readonly string[] | null) {
    if (state.names === undefined) state.names = initial;
    return [state.names, (names: readonly string[]) => (state.names = names)];
  },
}));

import { Dialog, DialogContent, DialogDescription } from "@/components/ui/dialog";
import { UnsavedDialog } from "./unsaved-dialog";

function elements(tree: ReactNode): ReactElement<Record<string, unknown>>[] {
  if (Array.isArray(tree)) return tree.flatMap(elements);
  if (!isValidElement<{ children?: ReactNode }>(tree)) return [];
  return [tree, ...elements(tree.props.children)];
}

it("keeps the filename through the exit animation and returns focus after cancelling", () => {
  const onAnswer = vi.fn();
  const onClosed = vi.fn();
  const open = elements(UnsavedDialog({ names: ["lesson.py"], onAnswer, onClosed }));
  (open.find((item) => item.type === Dialog)!.props.onOpenChange as (open: boolean) => void)(false);
  expect(onAnswer).toHaveBeenCalledWith("cancel");
  const closing = elements(UnsavedDialog({ names: null, onAnswer, onClosed }));
  expect(closing.find((item) => item.type === DialogDescription)!.props.children).toContain(
    '"lesson.py"',
  );
  const preventDefault = vi.fn();
  (
    closing.find((item) => item.type === DialogContent)!.props.onCloseAutoFocus as (
      event: unknown,
    ) => void
  )({ preventDefault });
  expect(preventDefault).toHaveBeenCalledOnce();
  expect(onClosed).toHaveBeenCalledOnce();
});
