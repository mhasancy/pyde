import { expect, it } from "vite-plus/test";
import { renderToStaticMarkup } from "react-dom/server";
import type { RunState } from "@/features/runner/use-runner";
import { AssistantPanel } from "./assistant-panel";

it.each([
  ["starting", "Starting your program…", "Output will appear"],
  ["running", "Program running", "press Enter"],
  ["failed", "The program could not finish", "Read the message in Output"],
  ["finished", "No errors. Nice work!", "run it again"],
  ["stopped", "Program stopped", "while"],
] satisfies [RunState, string, string][])(
  "shows an accurate %s status when there is no error explanation",
  (state, title, nextStep) => {
    const html = renderToStaticMarkup(
      AssistantPanel({
        state,
        report: null,
        explanation: null,
        code: "",
        pythonProblem: null,
        localModel: "",
        onLocalModelChange: () => undefined,
      }),
    );
    expect(html).toContain(title);
    expect(html).toContain(nextStep);
    expect(html).not.toContain("Ready when you are");
  },
);
