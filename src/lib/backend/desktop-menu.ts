import { Menu, type MenuOptions, type PredefinedMenuItemOptions } from "@tauri-apps/api/menu";
import type { AppMenu, AppMenuItem } from "./types";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";

type NativeItem = NonNullable<MenuOptions["items"]>[number];
const EDIT_ITEMS: Record<string, PredefinedMenuItemOptions["item"]> = {
  undo: "Undo",
  redo: "Redo",
  cut: "Cut",
  copy: "Copy",
  paste: "Paste",
  "select-all": "SelectAll",
};
const EDITOR_SHORTCUTS = new Set([
  "indent",
  "dedent",
  "comment",
  "uncomment",
  "complete",
  "parameters",
]);
const APP_ITEMS = new Set(["settings", "about", "quit", "minimize"]);
let pending = Promise.resolve();

export function setAppMenu(menus: AppMenu[], onAction: (id: string) => void): Promise<void> {
  const dispatch = async (id: string) => {
    if (id === "close-tab" || id === "close-window") {
      const settings = await WebviewWindow.getByLabel("settings");
      if (settings && (await settings.isFocused())) {
        await settings.close();
        return;
      }
    }
    if (id !== "settings") {
      const main = getCurrentWindow();
      await main.unminimize();
      await main.show();
      await main.setFocus();
    }
    onAction(id);
  };
  const convertItems = (items: (AppMenuItem | null)[]): NativeItem[] => {
    const visible: (AppMenuItem | null)[] = [];
    for (const item of items) {
      if (item && APP_ITEMS.has(item.id)) continue;
      if (item || (visible.length && visible.at(-1) !== null)) visible.push(item);
    }
    if (visible.at(-1) === null) visible.pop();
    return visible.map(convert);
  };
  const convert = (item: AppMenuItem | null): NativeItem => {
    if (item === null) return { item: "Separator" };
    if (Object.hasOwn(EDIT_ITEMS, item.id)) return { item: EDIT_ITEMS[item.id]!, text: item.text };
    if (item.id === "fullscreen") return { item: "Fullscreen" };
    if (item.items)
      return {
        id: item.id,
        text: item.text,
        enabled: item.enabled,
        items: convertItems(item.items),
      };
    return {
      id: item.id,
      text: item.text,
      enabled: item.enabled,
      // Editor keys must not become app-wide shortcuts that capture typing in Settings.
      accelerator: EDITOR_SHORTCUTS.has(item.id) ? undefined : item.shortcut,
      ...(item.checked === undefined ? {} : { checked: item.checked }),
      action: () => void dispatch(item.id),
    };
  };
  const application: NativeItem = {
    text: "PyDE",
    items: [
      { id: "about", text: "About PyDE", action: () => void dispatch("about") },
      { item: "Separator" },
      {
        id: "settings",
        text: "Settings…",
        accelerator: "CmdOrCtrl+,",
        action: () => void dispatch("settings"),
      },
      { item: "Separator" },
      { item: "Services" },
      { item: "Separator" },
      { item: "Hide" },
      { item: "HideOthers" },
      { item: "ShowAll" },
      { item: "Separator" },
      {
        id: "quit",
        text: "Quit PyDE",
        accelerator: "CmdOrCtrl+Q",
        action: () => void dispatch("quit"),
      },
    ],
  };
  // Serialize updates so an older async rebuild can never replace a newer menu state.
  pending = pending
    .catch(() => {})
    .then(async () => {
      const menu = await Menu.new({
        items: [
          application,
          ...menus
            .filter(({ text }) => text !== "Help")
            .map(({ text, items }) => ({
              text,
              items: convertItems(items),
            })),
          {
            text: "Window",
            items: [
              { item: "Minimize" },
              { item: "Maximize" },
              { item: "Separator" },
              { item: "BringAllToFront" },
            ],
          },
          ...menus
            .filter(({ text }) => text === "Help")
            .map(({ text, items }) => ({
              text,
              items: convertItems(items),
            })),
        ],
      });
      try {
        const previous = await menu.setAsAppMenu();
        await previous?.close();
      } finally {
        await menu.close();
      }
    });
  return pending;
}
