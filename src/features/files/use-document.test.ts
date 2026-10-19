import { beforeEach, describe, expect, it, vi } from "vite-plus/test";

const mocks = vi.hoisted(() => ({
  values: [] as unknown[],
  cursor: 0,
  write: vi.fn().mockResolvedValue(undefined),
  pick: vi.fn(),
  confirm: vi.fn().mockResolvedValue(true),
  error: vi.fn(),
  read: vi.fn().mockResolvedValue("print('Opened for editing')"),
  openFiles: vi.fn().mockResolvedValue(() => {}),
}));

// Exercise the hook's state transitions without a browser or a new DOM dependency.
vi.mock("react", () => ({
  useState(initial: unknown) {
    const slot = mocks.cursor++;
    if (!(slot in mocks.values)) {
      mocks.values[slot] = typeof initial === "function" ? initial() : initial;
    }
    return [
      mocks.values[slot],
      (update: unknown) => {
        mocks.values[slot] = typeof update === "function" ? update(mocks.values[slot]) : update;
      },
    ];
  },
  useRef(initial: unknown) {
    const slot = mocks.cursor++;
    mocks.values[slot] ??= { current: initial };
    return mocks.values[slot];
  },
  useCallback: (callback: unknown) => callback,
  useEffect: (effect: () => unknown) => {
    const cleanup = effect();
    if (typeof cleanup === "function") cleanup();
  },
}));
vi.mock("sonner", () => ({ toast: { error: mocks.error } }));
vi.mock("@/lib/backend", () => ({
  backend: {
    writeTextFile: mocks.write,
    pickFileToSave: mocks.pick,
    confirm: mocks.confirm,
    readTextFile: mocks.read,
    onOpenFiles: mocks.openFiles,
  },
}));
vi.mock("./session", () => ({ loadSession: () => null, saveSession: () => undefined }));
vi.mock("@/lib/recents", () => ({ loadRecents: () => [], addRecent: () => [] }));

import { useDocument } from "./use-document";

function render() {
  mocks.cursor = 0;
  // eslint-disable-next-line react-hooks/rules-of-hooks -- The hook runtime above is mocked for state-transition tests.
  return useDocument();
}

beforeEach(() => {
  mocks.values = [];
  vi.clearAllMocks();
});

describe("document transitions", () => {
  it("replaces editor identities when discarding active and cached edits", () => {
    render().setText("discard this");
    const first = render().doc;
    render().newFile();
    render().setText("discard this too");
    const second = render().doc;
    render().discardChanges([first.id, second.id]);
    const file = render();
    expect(file.docs.every((doc) => doc.text === doc.savedText)).toBe(true);
    expect(file.docs.every((doc) => doc.id > second.id)).toBe(true);
    expect(file.doc.name).toBe(second.name);
    expect(file.doc.text).toBe("");
  });

  it("never reuses a closed tab's editor identity", async () => {
    render().newFile();
    const closedId = render().activeId;
    await render().closeDocument(closedId);
    render().newFile();
    expect(render().activeId).toBeGreaterThan(closedId);
    await render().closeDocument(render().activeId);
    await render().openPath("C:\\Work\\new.py");
    expect(render().activeId).toBeGreaterThan(closedId + 1);
  });

  it("opens associated files in tabs and keeps unsaved edits when the same file is opened again", async () => {
    const file = render();
    const handler = mocks.openFiles.mock.calls[0]![0] as (paths: string[]) => Promise<void>;
    await handler(["C:\\Work\\lesson.py", "C:\\Work\\window.pyw"]);
    expect(render().docs).toHaveLength(3);
    expect(render().doc.path).toBe("C:\\Work\\window.pyw");
    render().setText("# My unsaved work");
    await handler(["c:/work/window.pyw"]);
    expect(mocks.read).toHaveBeenCalledTimes(3);
    expect(render().docs).toHaveLength(3);
    expect(render().doc.text).toBe("# My unsaved work");
    expect(file.doc.text).toContain("Welcome to PyDE");
  });

  it("keeps the current work and opens the next file when an associated file cannot be read", async () => {
    const file = render();
    const handler = mocks.openFiles.mock.calls[0]![0] as (paths: string[]) => Promise<void>;
    mocks.read.mockRejectedValueOnce(new Error("The file was moved."));
    await handler(["C:\\Work\\missing.py", "C:\\Work\\lesson.py"]);
    expect(render().docs).toHaveLength(2);
    expect(render().docs[0]!.text).toBe(file.doc.text);
    expect(render().doc.path).toBe("C:\\Work\\lesson.py");
    expect(mocks.error).toHaveBeenCalledWith("Could not open the file", {
      description: "The file was moved.",
    });
  });

  it("replaces the final tab with a different editor identity and empty text", async () => {
    const file = render();
    await file.closeDocument(file.activeId);
    const next = render();
    expect(next.doc.id).not.toBe(file.doc.id);
    expect(next.doc.text).toBe("");
  });

  it("refuses Save As onto a path owned by another open tab", async () => {
    mocks.pick.mockResolvedValueOnce("C:\\Work\\B.py");
    await render().saveAs();
    render().newFile();
    mocks.pick.mockResolvedValueOnce("c:/work/b.py");
    expect(await render().saveAs()).toBeNull();
    expect(mocks.write).toHaveBeenCalledTimes(1);
    expect(mocks.error).toHaveBeenCalledWith("This file is already open", expect.any(Object));
    expect(render().doc.path).toBeNull();
  });

  it("allows saving back to the same tab's own path", async () => {
    mocks.pick.mockResolvedValue("C:\\Work\\A.py");
    await render().saveAs();
    expect(await render().saveAs()).toBe("C:\\Work\\A.py");
    expect(mocks.write).toHaveBeenCalledTimes(2);
  });
});
