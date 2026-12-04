# The error explainer

The Python agent reports **facts**. The rules turn them into an explanation a
beginner can act on.

```
learner code ──► pyde_agent.py ──► ErrorReport (JSON facts)
                                              │
                                              ▼ explain/rules.rs  (the first rule that matches wins)
                                              │
                                              ▼
                 Explanation { title, summary, steps, example }
```

## The audience

Someone in their first weeks of programming. They know `print`, variables and
`if`, and nothing else.

## The style

- **Title.** What went wrong, in under ten words. Use a question when you are
  guessing: "Did you mean `print`?"
- **Summary.** One or two sentences about why it happened. **No exception
  names**, and no "object", "instance", "iterable" or "callable".
- **Steps.** Concrete actions, the most likely fix first. Use the learner's own
  names and values whenever you can: "`nums` has 3 items, so valid positions
  are 0 to 2."
- **Example.** A tiny "instead of / write" pair. Leave it out rather than give a
  misleading one.
- **Kind.** Be kind and neutral. **Never say "you forgot" when "add `:`" works.**

## The rules

The rules are in `crates/pyde-core/src/explain/rules.rs`. They are ordered from
the most specific to the most general, and the first one that matches wins.

| Group | Rules |
| ----- | ----- |
| Syntax that looks like other syntax | `syntax-else-if`, `syntax-keyword-as-name` |
| Syntax and indentation | `syntax-missing-colon`, `syntax-unclosed-bracket`, `syntax-unmatched-bracket`, `syntax-assign-in-condition`, `syntax-assign-target`, `syntax-unterminated-string`, `syntax-print-without-parentheses`, `syntax-missing-comma`, `syntax-invalid-character`, `indent-expected`, `indent-unexpected`, `indent-unindent-mismatch`, `tab-error`, `syntax-generic` |
| Types | `type-str-item-assignment`, `type-str-as-int`, `type-index-not-int`, `type-str-number-mix`, `type-none-operand`, `type-unsupported-operand`, `type-not-callable`, `type-not-subscriptable`, `type-not-iterable`, `type-missing-argument`, `type-too-many-arguments` |
| Values | `value-not-in-list`, `value-math-domain`, `value-int-parse`, `value-float-parse`, `value-unpack`, `index-out-of-range`, `key-missing` |
| Names | `unbound-local`, `name-typo`, `name-module-not-imported`, `name-undefined` |
| Modules and files | `attribute-shadowed-module`, `attribute-partially-initialized`, `attribute-none`, `attribute-typo`, `attribute-generic`, `module-not-found`, `import-name`, `file-not-found`, `permission-error`, `is-a-directory` |
| The rest | `zero-division`, `recursion`, `eof-input`, `keyboard-interrupt`, `assertion`, `memory`, `overflow`, `generic` |

## Adding a rule

1. **Reproduce it.** Write a small program that fails the way you mean.
2. **Check the facts.** Run it with the agent and look at the report. If the
   facts you need are not there, add them to `exception_details` in
   `pyde_agent.py` and to `ErrorDetails` in `report.rs`.
3. **Write the rule.** Put it before any more general rule that would also
   match. Match on `report.type` and, where you can, on `report.details` — not
   on Python's exact wording, because that changes between versions.
4. **Test it.** Add a test in `crates/pyde-core/src/explain/rules.rs` that
   builds the report and checks the rule id.

## Keeping the facts safe

When the agent looks at the learner's values, it may only look inside **exact**
built-in types. A learner's own `__repr__`, `__len__`, `__iter__` or
`__getitem__` must never be called while their program is being inspected. A
custom object is shown as a placeholder, and a container that is a subclass is
shown as a placeholder too.

The same rule holds for the debugger and for the values at the end of a run.

## The "Learn more" link

Error types that have their own page in Python's documentation link to it. The
syntax errors link to the tutorial's syntax chapter instead. The list is in
`crates/pyde-core/src/explain/mod.rs`.
