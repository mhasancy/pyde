# Writing error explanations

The Assistant panel is PyDE's main feature. This guide covers how to add or improve an explanation.

The v0.1.0 explainer covers more than 55 common mistakes. Its fixture generator currently produces
59 real-Python reports. The runner supports Python 3.10+; CI exercises Python 3.10 and 3.13 on
Windows, macOS and Linux. Keep rules independent of one interpreter's exact error wording.

## Pipeline

```
learner code ──► python/pyde_runner.py ──► ErrorReport (JSON facts)
                                              │
                                              ▼
                 src/features/assistant/explain/rules.ts  (first matching rule wins)
                                              │
                                              ▼
                 Explanation { title, summary, steps[], example? } ──► Assistant panel
```

## Adding a rule

1. **Reproduce it.** Add a case to `CASES` in `python/tools/make_explainer_fixtures.py`:
   `("my-case", "source code\n", "stdin", {"extra_file.py": "..."})`.
2. **Regenerate fixtures.** Run `python python/tools/make_explainer_fixtures.py` and look at the new
   report in `src/features/assistant/explain/fixtures.json`. Are the facts you need there?
   If not, add them to `exception_details` in `pyde_runner.py`, with a test in `python/tests/test_runner.py`,
   and to `ErrorDetails` in `explain/types.ts`.
3. **Write the rule** in `rules.ts`. Put it **before** any more general rule that would also match,
   such as `name-undefined` after `name-typo`. Match on `report.type` plus a message regex. Python's
   messages change between versions, so keep regexes loose and prefer `report.details` when it exists.
4. **Test it.** Add `"my-case": "my-rule-id"` to `expectedRule` in `explain.test.ts`, plus a specific
   assertion if the rule uses values or details.
5. Run `pnpm test`, then try the real thing in `pnpm app:dev`.

## Safe facts and previews

The Python runner reports facts; learner-facing explanations belong in TypeScript. Preview only
bounded portions of exact built-in values. Do not call a learner object's `repr`, iteration, length,
properties or dynamic attribute hooks while collecting facts. Custom objects and container subclasses
use type placeholders. Keep these guarantees in the error report, debugger and end-of-run variables.

When changing the report shape, update `python/pyde_runner.py`, `explain/types.ts`, the Python tests
and the generated fixtures together. Keep a regression for any new preview behavior. The debugger
and trace have their own bounded snapshots; recording stops after 500 trace records.

## Style guide for explanations

- **Audience:** someone in their first weeks of programming. Assume they know `print`, variables and
  `if`, and nothing else.
- **Title:** what went wrong, in under ten words, e.g. "Text and a number can't be added together".
  Use a question when guessing: "Did you mean `print`?"
- **Summary:** one or two sentences on why it happened. No exception names, no "object", "instance",
  "iterable" or "callable".
- **Steps:** concrete actions, most likely fix first. Use the learner's own names and values
  (`report.values`, `report.details`) whenever possible: "`nums` has 3 items, so valid positions are 0 to 2."
- **Example:** a tiny `wrong` / `right` pair (1–5 lines). Leave it out rather than give a misleading one.
- Wrap code in backticks. The panel renders them as inline code.
- Be kind and neutral. Never say "you forgot" when "add `:`" works.
- Don't solve the whole exercise; point to the fix.

## Wanted rules

Ideas, roughly by how often beginners hit them. Move an item to `docs/TASKS.md` when you start it.

- `SyntaxError` for a missing `:` after `else`
- `NameError` for a misspelled variable whose closest match is a _local_ (already covered) vs. one only
  defined inside another function (scope)
- `AttributeError: 'list' object has no attribute 'split'` (method on the wrong type)
- Fixtures for the `permission-error` and `memory` rules (rules exist, fixtures missing)
- An `is-a-directory` fixture (needs Linux/macOS; Windows reports a folder as PermissionError)
- A `syntax-generic` fixture that really falls through
- `attribute-partially-initialized` fixture (a learner file that imports itself)
