import { beforeEach, expect, it, vi } from "vite-plus/test";
import type { PyDocument } from "./use-document";

const mocks = vi.hoisted(() => ({
  values: [] as unknown[],
  cursor: 0,
  close: vi.fn().mockResolvedValue(() => {}),
}));
vi.mock("react", () => ({
  useState(initial: unknown) {
    const slot = mocks.cursor++;
    if (!(slot in mocks.values)) mocks.values[slot] = initial;
    return [mocks.values[slot], (value: unknown) => (mocks.values[slot] = value)];
  },
  useRef(initial: unknown) {
    const slot = mocks.cursor++;
    mocks.values[slot] ??= { current: initial };
    return mocks.values[slot];
  },
  useCallback: (callback: unknown) => callback,
  useEffect: (effect: () => unknown) => effect(),
}));
vi.mock("@/lib/backend", () => ({ backend: { onCloseRequested: mocks.close } }));

import { useCloseGuard } from "./use-close-guard";

const original: PyDocument = {
  id: 1,
  path: "/lesson.py",
  name: "lesson.py",
  text: "first edit",
  savedText: "",
};
let docs: PyDocument[];
const save = vi.fn();
const discard = vi.fn();
function render() {
  mocks.cursor = 0;
  // eslint-disable-next-line react-hooks/rules-of-hooks -- Mocked hook runtime exercises the actual close listener.
  return useCloseGuard({ docs, save, discard });
}

beforeEach(() => {
  mocks.values = [];
  docs = [{ ...original }];
  vi.clearAllMocks();
});

it.each(["newer edit", ""])(
  "keeps the window open when text changes during saving: %s",
  async (text) => {
    let finishSave!: (path: string) => void;
    save.mockImplementationOnce(() => new Promise<string>((resolve) => (finishSave = resolve)));
    const guard = render();
    const close = mocks.close.mock.calls[0]![0] as () => Promise<boolean>;
    const closing = close();
    guard.answer("save");
    await vi.waitFor(() => expect(save).toHaveBeenCalledOnce());
    docs = [{ ...original, text }];
    render();
    finishSave("/lesson.py");
    expect(await closing).toBe(false);
    expect(discard).not.toHaveBeenCalled();
  },
);

it("allows a completed save but keeps new unsaved tabs open", async () => {
  save.mockResolvedValue("/lesson.py");
  let guard = render();
  const close = mocks.close.mock.calls[0]![0] as () => Promise<boolean>;
  let closing = close();
  guard.answer("save");
  expect(await closing).toBe(true);
  guard = render();
  closing = close();
  docs = [...docs, { ...original, id: 2, name: "new.py" }];
  render();
  guard.answer("save");
  expect(await closing).toBe(false);
});
