import { describe, expect, it } from "vite-plus/test";
import fixtures from "./explain/fixtures.json";
import { explainError, type ErrorReport } from "./explain";
import { buildTutorPrompt, numberedCode, selectedTutorModel } from "./local-model";

describe("selectedTutorModel", () => {
  it("does not select an installed model without the learner's choice", () => {
    expect(selectedTutorModel("", ["small", "large"])).toBe("");
    expect(selectedTutorModel("removed", ["small"])).toBe("");
  });

  it("uses the explicitly selected model when it is installed", () => {
    expect(selectedTutorModel("large", ["small", "large"])).toBe("large");
  });
});

describe("numberedCode", () => {
  it("numbers every line", () => {
    expect(numberedCode("a = 1\nprint(a)", 2)).toBe("1 | a = 1\n2 | print(a)");
  });

  it("keeps long files short and around the error", () => {
    const code = Array.from({ length: 500 }, (_, i) => `x${i + 1} = ${i + 1}`).join("\n");
    const out = numberedCode(code, 300).split("\n");
    expect(out).toHaveLength(120);
    expect(out.some((line) => line.startsWith("300 | x300"))).toBe(true);
  });
});

describe("buildTutorPrompt", () => {
  it("includes the code, the error and the values, and asks for hints only", () => {
    const report = (fixtures as unknown as Record<string, ErrorReport>)["str-plus-int"]!;
    const prompt = buildTutorPrompt('age = "17"\nprint(age + 1)\n', report, explainError(report));
    expect(prompt).toContain("2 | print(age + 1)");
    expect(prompt).toContain('Error: TypeError: can only concatenate str (not "int") to str');
    expect(prompt).toContain("- age = '17' (str)");
    expect(prompt).toContain("do not give the complete corrected code");
  });
});
