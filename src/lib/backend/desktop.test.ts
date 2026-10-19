import { beforeEach, describe, expect, it, vi } from "vite-plus/test";

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  listen: vi.fn(),
  emit: vi.fn(),
  offClose: vi.fn(),
  offQuit: vi.fn(),
  offFocus: vi.fn(),
  offResize: vi.fn(),
  window: {
    label: "main",
    onCloseRequested: vi.fn(),
    onFocusChanged: vi.fn(),
    onResized: vi.fn(),
    isFocused: vi.fn(),
    isFullscreen: vi.fn(),
  },
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, Channel: class {} }));
vi.mock("@tauri-apps/api/event", () => ({ listen: mocks.listen, emit: mocks.emit }));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => mocks.window }));
vi.mock("./desktop-menu", () => ({ setAppMenu: vi.fn() }));

beforeEach(() => {
  vi.resetModules();
  vi.resetAllMocks();
  mocks.invoke.mockResolvedValue(undefined);
  mocks.emit.mockResolvedValue(undefined);
  mocks.window.label = "main";
  mocks.listen.mockResolvedValue(mocks.offQuit);
  mocks.window.onCloseRequested.mockResolvedValue(mocks.offClose);
  mocks.window.onFocusChanged.mockResolvedValue(mocks.offFocus);
  mocks.window.onResized.mockResolvedValue(mocks.offResize);
  mocks.window.isFocused.mockResolvedValue(true);
  mocks.window.isFullscreen.mockResolvedValue(false);
});

describe("desktop preference synchronization", () => {
  it("requests the current main-window preferences when Settings subscribes", async () => {
    const backend = await loadBackend(false);
    mocks.window.label = "settings";
    const handler = vi.fn();
    await backend.onPreferenceChange(handler);
    expect(mocks.emit).toHaveBeenCalledExactlyOnceWith("pyde:preference-changed", {
      key: "request",
    });
    const receive = mocks.listen.mock.calls[0]![1] as (event: { payload: unknown }) => void;
    receive({ payload: { key: "request" } });
    expect(handler).not.toHaveBeenCalled();
    const change = { key: "settings", value: { uiScale: 150 } };
    receive({ payload: change });
    expect(handler).toHaveBeenCalledExactlyOnceWith(change);
  });

  it("lets the main window answer preference requests and cleans up a failed subscription", async () => {
    const backend = await loadBackend(false);
    const handler = vi.fn();
    await backend.onPreferenceChange(handler);
    const receive = mocks.listen.mock.calls[0]![1] as (event: { payload: unknown }) => void;
    receive({ payload: { key: "request" } });
    expect(handler).toHaveBeenCalledWith({ key: "request" });
    expect(mocks.emit).not.toHaveBeenCalled();
    mocks.window.label = "settings";
    mocks.emit.mockRejectedValueOnce(new Error("closed"));
    await expect(backend.onPreferenceChange(vi.fn())).rejects.toThrow("closed");
    expect(mocks.offQuit).toHaveBeenCalledOnce();
  });
});

async function loadBackend(mac: boolean) {
  vi.doMock("../platform", () => ({ IS_MAC: mac }));
  return (await import("./desktop")).desktopBackend;
}

function closeRequest() {
  const callback = mocks.window.onCloseRequested.mock.calls[0]![0] as (event: {
    preventDefault: () => void;
  }) => Promise<void>;
  const preventDefault = vi.fn();
  return { run: () => callback({ preventDefault }), preventDefault };
}

function quitRequest() {
  return mocks.listen.mock.calls[0]![1] as () => Promise<void>;
}

describe("desktop close lifecycle", () => {
  it.each([false, true])(
    "keeps the window open after Cancel or a failed save (Mac: %s)",
    async (mac) => {
      const backend = await loadBackend(mac);
      const handler = vi
        .fn()
        .mockResolvedValueOnce(false)
        .mockRejectedValueOnce(new Error("save failed"));
      const off = await backend.onCloseRequested(handler);
      const close = closeRequest();
      await close.run();
      await close.run();
      expect(close.preventDefault).toHaveBeenCalledTimes(2);
      expect(mocks.invoke).not.toHaveBeenCalled();
      off();
      expect(mocks.offClose).toHaveBeenCalledOnce();
      expect(mocks.offQuit).toHaveBeenCalledOnce();
    },
  );

  it("asks once when repeated close and quit requests arrive during the same prompt", async () => {
    const backend = await loadBackend(true);
    let answer: (allow: boolean) => void = () => {};
    const handler = vi.fn(
      () =>
        new Promise<boolean>((resolve) => {
          answer = resolve;
        }),
    );
    await backend.onCloseRequested(handler);
    const close = closeRequest();
    const first = close.run();
    await close.run();
    await quitRequest()();
    expect(handler).toHaveBeenCalledOnce();
    answer(false);
    await first;
    expect(mocks.invoke).not.toHaveBeenCalled();
  });

  it("hides an approved Mac window, but quits the app after an approved Quit", async () => {
    const backend = await loadBackend(true);
    await backend.onCloseRequested(async () => true);
    await closeRequest().run();
    expect(mocks.invoke).toHaveBeenNthCalledWith(1, "hide_main_window");
    await quitRequest()();
    await vi.waitFor(() => expect(mocks.invoke).toHaveBeenNthCalledWith(2, "finish_app_quit"));
  });

  it("quits Windows with its Settings window and lets the final close proceed", async () => {
    const backend = await loadBackend(false);
    const handler = vi.fn().mockResolvedValue(true);
    await backend.onCloseRequested(handler);
    const close = closeRequest();
    await close.run();
    await close.run();
    expect(mocks.invoke).toHaveBeenCalledExactlyOnceWith("finish_app_quit");
    expect(handler).toHaveBeenCalledOnce();
    expect(close.preventDefault).toHaveBeenCalledOnce();
  });

  it("removes the close listener if registering Quit fails", async () => {
    const backend = await loadBackend(true);
    mocks.listen.mockRejectedValue(new Error("no events"));
    await expect(backend.onCloseRequested(async () => true)).rejects.toThrow("no events");
    expect(mocks.offClose).toHaveBeenCalledOnce();
  });
});

describe("window state listeners", () => {
  it("reports the initial state and removes both listeners on cleanup", async () => {
    const backend = await loadBackend(false);
    const handler = vi.fn();
    const off = await backend.onWindowState(handler);
    expect(handler).toHaveBeenCalledExactlyOnceWith({ focused: true, fullscreen: false });
    off();
    expect(mocks.offFocus).toHaveBeenCalledOnce();
    expect(mocks.offResize).toHaveBeenCalledOnce();
  });

  it("removes both listeners if the first state query fails", async () => {
    const backend = await loadBackend(false);
    mocks.window.isFocused.mockRejectedValue(new Error("closed"));
    await expect(backend.onWindowState(vi.fn())).rejects.toThrow("closed");
    expect(mocks.offFocus).toHaveBeenCalledOnce();
    expect(mocks.offResize).toHaveBeenCalledOnce();
  });
});
