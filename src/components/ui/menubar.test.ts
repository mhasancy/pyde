import { afterEach, expect, it, vi } from "vite-plus/test";
import type { ReactElement } from "react";
import { MenubarContent } from "./menubar";

class Target {
  private menu: boolean;
  constructor(menu: boolean) {
    this.menu = menu;
  }
  closest(selector: string) {
    return selector === "[data-radix-menubar-content]" && this.menu ? this : null;
  }
}
type Interaction = { target: Target; preventDefault: () => void };
function handler() {
  vi.stubGlobal("Element", Target);
  const tree = MenubarContent({}) as ReactElement<{
    children: ReactElement<{ onInteractOutside: (event: Interaction) => void }>;
  }>;
  return tree.props.children.props.onInteractOutside;
}
afterEach(() => vi.unstubAllGlobals());

it("keeps an outgoing menu from dismissing the next menu during keyboard or pointer navigation", () => {
  const preventDefault = vi.fn();
  handler()({ target: new Target(true), preventDefault });
  expect(preventDefault).toHaveBeenCalledOnce();
});

it("still dismisses a menu when interacting outside the menubar", () => {
  const preventDefault = vi.fn();
  handler()({ target: new Target(false), preventDefault });
  expect(preventDefault).not.toHaveBeenCalled();
});
