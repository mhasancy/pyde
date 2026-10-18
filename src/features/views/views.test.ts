import { describe, expect, it } from "vite-plus/test";
import { loadArgs, saveArgs, splitArgs } from "@/lib/args";
import { numberIn, sparkline } from "./plot";
import { outlineOf, todosOf, treeOf } from "./structure";

describe("splitArgs", () => {
  it("splits on spaces", () => {
    expect(splitArgs("hello.txt --fast  5")).toEqual(["hello.txt", "--fast", "5"]);
  });

  it("keeps quoted words together", () => {
    expect(splitArgs('my "two words" now')).toEqual(["my", "two words", "now"]);
  });

  it("answers nothing for an empty line", () => {
    expect(splitArgs("   ")).toEqual([]);
  });
});

describe("loadArgs / saveArgs", () => {
  it("never throws when storage is unavailable", () => {
    expect(() => saveArgs("--fast 5")).not.toThrow();
    expect(typeof loadArgs()).toBe("string");
  });
});

describe("outlineOf", () => {
  const code = `x = 1

def outer(a, b=2):
    def inner():
        pass

    return


class Animal:
    def speak(self):
        pass

async def fetch(url):
    pass
`;

  it("lists defs and classes in order, nested by indentation", () => {
    const items = outlineOf(code).map((item) => [item.name, item.kind, item.level]);
    expect(items).toEqual([
      ["outer", "def", 0],
      ["inner", "def", 1],
      ["Animal", "class", 0],
      ["speak", "def", 1],
      ["fetch", "def", 0],
    ]);
  });

  it("remembers the line numbers", () => {
    const speak = outlineOf(code).find((item) => item.name === "speak");
    expect(speak?.line).toBe(11);
  });

  it("answers nothing for a file without defs", () => {
    expect(outlineOf("print(1)\n")).toEqual([]);
  });
});

describe("todosOf", () => {
  it("finds TODOs and FIXMEs wherever they are on the line", () => {
    const todos = todosOf(
      [
        "x = 1  # TODO: rename x",
        "print(x # FIXME something",
        "done = True  # finished",
        "# todo: lowercase counts too",
      ].join("\n"),
    );
    expect(todos.map((t) => [t.line, t.text])).toEqual([
      [1, "TODO: rename x"],
      [2, "FIXME something"],
      [4, "todo: lowercase counts too"],
    ]);
  });
});

describe("treeOf", () => {
  it("shows every statement, nested by indentation, without comments", () => {
    const nodes = treeOf(
      ["i = 0", "", "# noise", "for _ in range(i):", "    if _ > 1:", "        pass"].join("\n"),
    );
    expect(nodes.map((n) => [n.label, n.depth, n.line])).toEqual([
      ["i = 0", 0, 1],
      ["for", 0, 4],
      ["if", 1, 5],
      ["pass", 2, 6],
    ]);
  });
});

describe("numberIn", () => {
  it("accepts plain numbers, rejects everything else", () => {
    expect(numberIn("3")).toBe(3);
    expect(numberIn("2.5")).toBe(2.5);
    expect(numberIn("1e3")).toBe(1000);
    expect(numberIn("[1, 2]")).toBeNull();
    expect(numberIn("True")).toBeNull();
    expect(numberIn("'hi'")).toBeNull();
  });
});

describe("sparkline", () => {
  it("draws one dot for a single value", () => {
    expect(sparkline([5])).toBe("100.00,20.00");
  });

  it("scales up so bigger is higher", () => {
    const points = sparkline([0, 10, 5]).split(" ");
    expect(points.length).toBe(3);
    // The middle value (10) sits at the top, below only the 2px padding.
    expect(Number(points[1]!.split(",")[1])).toBeLessThan(Number(points[0]!.split(",")[1]));
    expect(Number(points[0]!.split(",")[0])).toBeCloseTo(0);
  });
});
