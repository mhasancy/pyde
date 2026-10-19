import { beforeEach, describe, expect, it, vi } from "vite-plus/test";
import type { AppMenu } from "./types";

const mocks = vi.hoisted(() => ({
  create: vi.fn(),
  set: vi.fn(),
  close: vi.fn(),
  previousClose: vi.fn(),
  main: { unminimize: vi.fn(), show: vi.fn(), setFocus: vi.fn() },
  settings: { isFocused: vi.fn(), close: vi.fn() },
}));
vi.mock("@tauri-apps/api/menu", () => ({ Menu: { new: mocks.create } }));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => mocks.main }));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  WebviewWindow: { getByLabel: async () => mocks.settings },
}));

interface Item {
  id?: string;
  text?: string;
  item?: string;
  items?: Item[];
  accelerator?: string;
  checked?: boolean;
  enabled?: boolean;
  action?: () => void;
}

beforeEach(() => {
  vi.resetModules();
  vi.resetAllMocks();
  mocks.create.mockResolvedValue({ setAsAppMenu: mocks.set, close: mocks.close });
  mocks.set.mockResolvedValue({ close: mocks.previousClose });
  mocks.settings.isFocused.mockResolvedValue(false);
});

function createdItems(): Item[] {
  return (mocks.create.mock.calls.at(-1)![0] as { items: Item[] }).items;
}

describe("native Mac menus", () => {
  it("uses native editing, keeps editor-only keys local, preserves state, and puts Help last", async () => {
    const { setAppMenu } = await import("./desktop-menu");
    const menus: AppMenu[] = [
      {
        text: "File",
        items: [
          null,
          { id: "new", text: "New", shortcut: "CmdOrCtrl+N" },
          null,
          { id: "quit", text: "Quit" },
          null,
        ],
      },
      {
        text: "Edit",
        items: [
          { id: "undo", text: "Undo", shortcut: "CmdOrCtrl+Z" },
          { id: "indent", text: "Indent", shortcut: "Tab" },
          { id: "comment", text: "Comment", shortcut: "Alt+3" },
          { id: "complete", text: "Complete", shortcut: "Ctrl+Space" },
        ],
      },
      {
        text: "View",
        items: [
          { id: "output", text: "Output", checked: false },
          { id: "fullscreen", text: "Full Screen" },
          { id: "minimize", text: "Minimize" },
        ],
      },
      { text: "Run", items: [{ id: "run", text: "Run", enabled: false, shortcut: "F5" }] },
      { text: "Help", items: [{ id: "help", text: "Help" }, null, { id: "about", text: "About" }] },
    ];
    await setAppMenu(menus, vi.fn());
    const items = createdItems();
    expect(items.map((item) => item.text)).toEqual([
      "PyDE",
      "File",
      "Edit",
      "View",
      "Run",
      "Window",
      "Help",
    ]);
    expect(items[1]!.items).toEqual([
      expect.objectContaining({ id: "new", accelerator: "CmdOrCtrl+N" }),
    ]);
    expect(items[2]!.items?.[0]).toEqual({ item: "Undo", text: "Undo" });
    expect(items[2]!.items?.slice(1).every((item) => item.accelerator === undefined)).toBe(true);
    expect(items[3]!.items).toEqual([
      expect.objectContaining({ id: "output", checked: false }),
      { item: "Fullscreen" },
    ]);
    expect(items[4]!.items?.[0]).toMatchObject({ id: "run", enabled: false, accelerator: "F5" });
    expect(items.at(-1)!.items).toHaveLength(1);
    expect(mocks.previousClose).toHaveBeenCalledOnce();
    expect(mocks.close).toHaveBeenCalledOnce();
  });

  it.each(["close-tab", "close-window"])(
    "closes focused Settings for %s without closing a file",
    async (id) => {
      const { setAppMenu } = await import("./desktop-menu");
      const onAction = vi.fn();
      mocks.settings.isFocused.mockResolvedValue(true);
      await setAppMenu([{ text: "File", items: [{ id, text: "Close" }] }], onAction);
      createdItems()[1]!.items![0]!.action!();
      await vi.waitFor(() => expect(mocks.settings.close).toHaveBeenCalledOnce());
      expect(mocks.main.show).not.toHaveBeenCalled();
      expect(onAction).not.toHaveBeenCalled();
    },
  );

  it("brings the main window forward for a document action", async () => {
    const { setAppMenu } = await import("./desktop-menu");
    const onAction = vi.fn();
    await setAppMenu([{ text: "File", items: [{ id: "new", text: "New" }] }], onAction);
    createdItems()[1]!.items![0]!.action!();
    await vi.waitFor(() => expect(onAction).toHaveBeenCalledWith("new"));
    expect(mocks.main.show).toHaveBeenCalledOnce();
    expect(mocks.main.unminimize).toHaveBeenCalledOnce();
    expect(mocks.main.setFocus).toHaveBeenCalledOnce();
  });

  it("releases resources after a failed install and allows the next queued update", async () => {
    const { setAppMenu } = await import("./desktop-menu");
    mocks.set.mockRejectedValueOnce(new Error("menu failed"));
    const first = setAppMenu([], vi.fn());
    const second = setAppMenu([], vi.fn());
    await expect(first).rejects.toThrow("menu failed");
    await second;
    expect(mocks.close).toHaveBeenCalledTimes(2);
    expect(mocks.previousClose).toHaveBeenCalledOnce();
  });
});
