import { describe, expect, it } from "vite-plus/test";
import { nextRecents } from "./recents";

describe("nextRecents", () => {
  it("moves a repeated file to the top instead of duplicating it", () => {
    const list = nextRecents(["a.py", "b.py"], "a.py");
    expect(list).toEqual(["a.py", "b.py"]);
  });

  it("keeps new files at the top and forgets very old ones", () => {
    const filled = ["1", "2", "3", "4", "5", "6", "7", "8"];
    expect(nextRecents(filled, "new.py")).toEqual(["new.py", ..."1234567".split("")]);
  });
});
