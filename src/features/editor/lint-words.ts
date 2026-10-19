import { backend, type LintFact } from "@/lib/backend";
import type { CodeProblem } from "./code-editor";

const members = new Map<string, Promise<string[]>>();

/** `math.` completions: asked once per module and interpreter, then remembered. */
export function cachedModuleMembers(module: string, python: string | null): Promise<string[]> {
  const key = `${python ?? ""}\n${module}`;
  let names = members.get(key);
  if (!names) {
    names = backend.moduleMembers(module, python).catch(() => []);
    members.set(key, names);
  }
  return names;
}

/** Live-check facts from the runner, in the plain words the editor underline shows. */
export function lintProblems(facts: LintFact[]): CodeProblem[] {
  return facts.map((fact) => ({
    line: fact.line,
    column: fact.column,
    endLine: fact.endLine,
    endColumn: fact.endColumn,
    severity: fact.kind === "syntax" ? "error" : "warning",
    message:
      fact.kind === "syntax"
        ? `Python can't read this line yet: ${fact.message}.`
        : `\`${fact.name}\` is not created anywhere in this file yet.` +
          (fact.suggestion ? ` Did you mean \`${fact.suggestion}\`?` : ""),
  }));
}
