import { describe, expect, it } from "vite-plus/test";
import { expandTabs, signatureFor } from "./edit-commands";

describe("expandTabs", () => {
  it("gives one indent step per tab, everywhere", () => {
    expect(expandTabs("def f():\n\tprint(1)", "    ")).toBe("def f():\n    print(1)");
  });
});

describe("signatureFor", () => {
  const code = `def plain(width, height):
    return width * height

def multiline(
    a,
    b,
    c=1,
):
    pass

def helper():
    return plain(1, 2)`;

  it("finds the whole header, multiline included, without the body", () => {
    expect(signatureFor(code, "plain")).toBe("def plain(width, height):");
    expect(signatureFor(code, "multiline")).toBe("def multiline( a, b, c=1, ):");
  });

  it("answers nothing for names that are only builtins or calls", () => {
    expect(signatureFor(code, "print")).toBeNull();
    expect(signatureFor(code, "width")).toBeNull();
  });

  it("matches async defs too", () => {
    expect(signatureFor("async def fetch(url): pass", "fetch")).toBe("async def fetch(url):");
  });
});
