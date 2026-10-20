import { beforeEach, describe, expect, it, vi } from "vite-plus/test";

const mocks = vi.hoisted(() => ({
  values: [] as unknown[],
  cursor: 0,
  write: vi.fn().mockResolvedValue(undefined),
  pick: vi.fn(),
  answer: vi.fn().mockResolvedValue("discard"),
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
    readTextFile: mocks.read,
    onOpenFiles: mocks.openFiles,
  },
}));
vi.mock("./use-close-guard", () => ({
  useCloseGuard: () => ({ asking: null, answer: vi.fn(), ask: mocks.answer }),
}));
vi.mock("./session", () => ({
  loadSession: () => null,
  saveSession: () => undefined,
}));
vi.mock("@/lib/recents", () => ({
  loadRecents: () => [],
  addRecent: () => [],
}));

import { useDocument } from "./use-document";

function render() {
  mocks.cursor = 0;
  // eslint-disable-next-line react-hooks/rules-of-hooks -- The hook runtime above is mocked for state-transition tests.
  return useDocument();
}

beforeEach(() => {
  mocks.values = [];
  vi.clearAllMocks();
  mocks.answer.mockResolvedValue("discard");
});

describe("document transitions", () => {
  it("keeps unsaved work and later tabs open when Close All is cancelled", async () => {
    render().setText("keep this");
    const first = render().activeId;
    render().newFile();
    render().setText("keep this too");
    mocks.answer.mockResolvedValueOnce("cancel");
    await render().closeAllDocuments();
    expect(render().docs).toHaveLength(2);
    expect(render().docs.find((doc) => doc.id === first)?.text).toBe("keep this");
    expect(mocks.answer).toHaveBeenCalledOnce();
  });

  it("keeps the tab when Save As is cancelled or writing fails", async () => {
    render().setText("unsaved work");
    const id = render().activeId;
    mocks.answer.mockResolvedValue("save");
    mocks.pick.mockResolvedValueOnce(null);
    expect(await render().closeDocument(id)).toBe(false);
    mocks.pick.mockResolvedValueOnce("C:\\Work\\lesson.py");
    mocks.write.mockRejectedValueOnce(new Error("Could not save"));
    expect(await render().closeDocument(id)).toBe(false);
    expect(render().doc.text).toBe("unsaved work");
    expect(render().activeId).toBe(id);
  });

  it("saves before closing, or closes without writing when Don't save is chosen", async () => {
    render().setText("print('saved')");
    const id = render().activeId;
    mocks.answer.mockResolvedValueOnce("save");
    mocks.pick.mockResolvedValueOnce("C:\\Work\\lesson.py");
    expect(await render().closeDocument(id)).toBe(true);
    expect(mocks.write).toHaveBeenCalledWith("C:\\Work\\lesson.py", "print('saved')");
    expect(render().empty).toBe(true);
    render().newFile();
    render().setText("discard this");
    const nextId = render().activeId;
    expect(await render().closeDocument(nextId)).toBe(true);
    expect(mocks.write).toHaveBeenCalledOnce();
    expect(render().empty).toBe(true);
  });

  it("keeps newer edits in the tab when a close/save is still writing", async () => {
    await render().openPath("C:\\Work\\lesson.py");
    render().setText("print('first edit')");
    const id = render().activeId;
    let finishWrite!: () => void;
    mocks.write.mockImplementationOnce(
      () => new Promise<void>((resolve) => (finishWrite = resolve)),
    );
    mocks.answer.mockResolvedValueOnce("save");
    const closing = render().closeDocument(id);
    await vi.waitFor(() => expect(mocks.write).toHaveBeenCalledOnce());
    render().setText("print('newer edit')");
    render();
    finishWrite();
    expect(await closing).toBe(false);
    expect(render().activeId).toBe(id);
    expect(render().doc.text).toBe("print('newer edit')");
    expect(render().doc.savedText).toBe("print('first edit')");
    expect(render().dirty).toBe(true);
  });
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

  it("leaves no tabs after closing the final one, and New file works again", async () => {
    const file = render();
    await file.closeDocument(file.activeId);
    expect(render().empty).toBe(true);
    expect(render().docs).toHaveLength(0);
    render().newFile();
    expect(render().empty).toBe(false);
    expect(render().docs).toHaveLength(1);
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
