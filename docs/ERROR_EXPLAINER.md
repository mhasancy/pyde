# Writing error explanations

The Assistant panel is PyDE's main feature. This guide covers how to add or improve an explanation.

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

- `'str' object does not support item assignment` (strings can't be changed in place)
- `list.remove(x): x not in list` and `.index()` not found
- `TypeError: 'str' object cannot be interpreted as an integer` (`range(input())`)
- `TypeError: list indices must be integers or slices, not str` (often `for i in items: items[i]`)
- `SyntaxError: invalid syntax` with `else if` (suggest `elif`)
- `SyntaxError` for a missing `:` after `else`, and keywords used as names (`class = ...`)
- `NameError` for a misspelled variable whose closest match is a _local_ (already covered) vs. one only
  defined inside another function (scope)
- `AttributeError: 'list' object has no attribute 'split'` (method on the wrong type)
- `ValueError: math domain error`, `OverflowError`
- Fixtures for the `permission-error` and `memory` rules (rules exist, fixtures missing)
- An `IsADirectoryError` rule (opening a folder instead of a file)
- A `syntax-generic` fixture that really falls through
- `attribute-partially-initialized` fixture (a learner file that imports itself)
