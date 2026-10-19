import type { ErrorReport, Rule, RuleOutput, ValueInfo } from "./types";

// ---------------------------------------------------------------- helpers

const code = (text: string) => `\`${text}\``;

function onLine(report: ErrorReport): string {
  return report.line ? `line ${report.line}` : "the marked line";
}

function isType(report: ErrorReport, ...types: string[]): boolean {
  return types.includes(report.type);
}

function valueNotes(
  values: ValueInfo[] = [],
  keep: (value: ValueInfo) => boolean = () => true,
): string[] {
  return values
    .filter(keep)
    .map((v) => `Right now ${code(v.name)} is ${code(v.repr)} (type ${code(v.type)}).`);
}

function looksNumeric(value: ValueInfo): boolean {
  return value.type === "str" && /^'\s*-?\d+(\.\d+)?\s*'$/.test(value.repr);
}

const BUILTIN_FUNCTIONS = new Set([
  "abs",
  "all",
  "any",
  "dict",
  "float",
  "input",
  "int",
  "len",
  "list",
  "max",
  "min",
  "open",
  "print",
  "range",
  "round",
  "set",
  "sorted",
  "str",
  "sum",
  "tuple",
  "type",
]);

const COMMON_MODULES = new Set([
  "math",
  "random",
  "time",
  "datetime",
  "os",
  "sys",
  "json",
  "re",
  "string",
  "statistics",
  "turtle",
]);

/** Import name → package name on PyPI, for the most common mismatches. */
const PIP_NAMES: Record<string, string> = {
  cv2: "opencv-python",
  PIL: "pillow",
  sklearn: "scikit-learn",
  bs4: "beautifulsoup4",
  yaml: "pyyaml",
  dotenv: "python-dotenv",
};

const STOP_BLOCK = [
  "if",
  "elif",
  "else",
  "for",
  "while",
  "def",
  "class",
  "try",
  "except",
  "finally",
  "with",
]
  .map(code)
  .join(", ");

const none = (message: string): RuleOutput => ({
  title: "A value is `None`",
  summary: `${message} ${code("None")} means "no value". It usually comes from a function that does not ${code("return")} anything.`,
  steps: [
    `Check the function that produced this value: does it end with ${code("return something")}?`,
    `Methods like ${code("list.sort()")}, ${code("list.append()")} and ${code("random.shuffle()")} change the list and return ${code("None")}. Do not store their result.`,
    `Use ${code("print(...)")} before this line to see which variable is ${code("None")}.`,
  ],
  example: { wrong: "names = names.sort()", right: "names.sort()" },
});

const shadowedModule = (module: string, path?: string): RuleOutput => ({
  title: `Your file hides Python's ${code(module)} module`,
  summary: `There is a file called ${code(`${module}.py`)} next to your program${path ? ` (${code(path)})` : ""}. Python imports that file instead of the real ${code(module)} module.`,
  steps: [
    `Rename your file, for example to ${code(`my_${module}.py`)}.`,
    `If a ${code("__pycache__")} folder is next to it, delete that folder too.`,
    "Run your program again.",
  ],
});

// ---------------------------------------------------------------- syntax rules

const syntaxRules: Rule[] = [
  {
    id: "syntax-missing-colon",
    test: (r) => isType(r, "SyntaxError") && /expected ':'/.test(r.message),
    explain: (r) => ({
      title: "Missing colon `:`",
      summary: `Lines that start a block (${STOP_BLOCK}) must end with a colon.`,
      steps: [
        `Add ${code(":")} at the end of ${onLine(r)}.`,
        "The indented lines below it belong to that block.",
      ],
      example: {
        wrong: 'if age >= 18\n    print("adult")',
        right: 'if age >= 18:\n    print("adult")',
      },
    }),
  },
  {
    id: "syntax-unclosed-bracket",
    test: (r) => /'[([{]' was never closed/.test(r.message),
    explain: (r) => {
      const bracket = /'([([{])'/.exec(r.message)?.[1] ?? "(";
      const closing = { "(": ")", "[": "]", "{": "}" }[bracket] ?? ")";
      return {
        title: `A ${code(bracket)} is never closed`,
        summary: `Every ${code(bracket)} needs a matching ${code(closing)}. Python reached the end without finding it.`,
        steps: [
          `Look at ${onLine(r)} and add the missing ${code(closing)}.`,
          "Count the brackets: there should be as many closing as opening ones.",
        ],
        example: { wrong: 'print("Hello"', right: 'print("Hello")' },
      };
    },
  },
  {
    id: "syntax-unmatched-bracket",
    test: (r) => /unmatched '[)\]}]'|closing parenthesis '.' does not match/.test(r.message),
    explain: (r) => ({
      title: "Extra or mismatched closing bracket",
      summary: "A closing bracket does not match an opening one: too many, or the wrong kind.",
      steps: [
        `Check the brackets on ${onLine(r)}: ${code("(")} pairs with ${code(")")}, ${code("[")} with ${code("]")}, ${code("{")} with ${code("}")}.`,
        "Remove the extra bracket, or change it to the right kind.",
      ],
      example: { wrong: "print(len([1, 2, 3)))", right: "print(len([1, 2, 3]))" },
    }),
  },
  {
    id: "syntax-assign-in-condition",
    test: (r) =>
      /Maybe you meant '=='/.test(r.message) && /^\s*(if|elif|while)\b/.test(r.sourceLine ?? ""),
    explain: (r) => ({
      title: "Use `==` to compare",
      summary: `${code("=")} stores a value in a variable. ${code("==")} asks whether two values are equal.`,
      steps: [`On ${onLine(r)}, change ${code("=")} to ${code("==")}.`],
      example: { wrong: "if answer = 42:", right: "if answer == 42:" },
    }),
  },
  {
    id: "syntax-assign-target",
    test: (r) => isType(r, "SyntaxError") && /cannot assign to/.test(r.message),
    explain: (r) => ({
      title: "The left side of `=` must be a variable name",
      summary: `In Python the variable goes on the left of ${code("=")} and the value on the right.`,
      steps: [
        `On ${onLine(r)}, make sure the left side is a name like ${code("total")}.`,
        `If you wanted to compare two values, use ${code("==")}.`,
      ],
      example: { wrong: "10 = score", right: "score = 10" },
    }),
  },
  {
    id: "syntax-unterminated-string",
    test: (r) =>
      /unterminated (triple-quoted )?string literal|EOL while scanning|EOF while scanning/.test(
        r.message,
      ),
    explain: (r) => ({
      title: "A string is missing its closing quote",
      summary: "Text in Python starts and ends with the same quote mark: `\"...\"` or `'...'`.",
      steps: [
        `Add the closing quote on ${onLine(r)}.`,
        `If the text itself contains a quote, use the other kind outside: ${code(`"It's fine"`)}.`,
      ],
      example: { wrong: 'print("Hello)', right: 'print("Hello")' },
    }),
  },
  {
    id: "syntax-print-without-parentheses",
    test: (r) => /Missing parentheses in call to 'print'/.test(r.message),
    explain: () => ({
      title: "`print` needs parentheses",
      summary: `In Python 3, ${code("print")} is a function, so what you print goes inside ${code("( )")}.`,
      steps: [`Write ${code('print("...")')} instead of ${code('print "..."')}.`],
      example: { wrong: 'print "Hello"', right: 'print("Hello")' },
    }),
  },
  {
    id: "syntax-missing-comma",
    test: (r) => /Perhaps you forgot a comma/.test(r.message),
    explain: (r) => ({
      title: "Missing comma",
      summary: "Items in a list, tuple, dictionary or function call are separated by commas.",
      steps: [`Add a ${code(",")} between the items on ${onLine(r)}.`],
      example: { wrong: 'print("Total:" total)', right: 'print("Total:", total)' },
    }),
  },
  {
    id: "syntax-invalid-character",
    test: (r) => /invalid (non-printable )?character/.test(r.message),
    explain: (r) => {
      const char = /invalid character '(.)'/.exec(r.message)?.[1];
      return {
        title: "A character Python doesn't understand",
        summary: `${char ? `${code(char)} is not allowed in Python code. ` : ""}This often happens when code is copied from a web page or a document, which can turn quotes into "smart quotes".`,
        steps: [
          `Retype the quotes and symbols on ${onLine(r)} with your keyboard: use ${code('"')} or ${code("'")}, not “ ” or ‘ ’.`,
          `Replace ${code("–")} (dash) with ${code("-")} (minus) if you see one.`,
        ],
      };
    },
  },
  {
    id: "indent-expected",
    test: (r) => isType(r, "IndentationError") && /expected an indented block/.test(r.message),
    explain: (r) => ({
      title: "This block is empty",
      summary: `After a line that ends with ${code(":")}, Python expects at least one indented line.`,
      steps: [
        `Indent ${onLine(r)} with 4 spaces (press Tab in PyDE).`,
        `If the block is meant to be empty for now, write ${code("pass")} inside it.`,
      ],
      example: { wrong: "for n in range(3):\nprint(n)", right: "for n in range(3):\n    print(n)" },
    }),
  },
  {
    id: "indent-unexpected",
    test: (r) => isType(r, "IndentationError") && /unexpected indent/.test(r.message),
    explain: (r) => ({
      title: "This line is indented, but should not be",
      summary: `Indentation (spaces at the start of a line) shows that a line belongs to a block, such as an ${code("if")} or a ${code("for")}. This line is not inside one.`,
      steps: [
        `Remove the spaces at the start of ${onLine(r)}.`,
        "Or, if it belongs to a block, check the line above it ends with `:`.",
      ],
      example: { wrong: 'name = "Ada"\n    print(name)', right: 'name = "Ada"\nprint(name)' },
    }),
  },
  {
    id: "indent-unindent-mismatch",
    test: (r) => /unindent does not match any outer indentation level/.test(r.message),
    explain: (r) => ({
      title: "Indentation does not line up",
      summary: "When a line moves back left, it must line up exactly with an earlier block.",
      steps: [
        `Line up ${onLine(r)} with the ${code("if")}, ${code("for")} or ${code("def")} it belongs to.`,
        "Use 4 spaces for each level, every time.",
      ],
    }),
  },
  {
    id: "tab-error",
    test: (r) => isType(r, "TabError"),
    explain: (r) => ({
      title: "Tabs and spaces are mixed",
      summary:
        "Some lines are indented with tabs and others with spaces. Python can't tell how they line up.",
      steps: [
        `Delete the indentation on ${onLine(r)} and the lines around it, then indent again with Tab in PyDE (it inserts 4 spaces).`,
      ],
    }),
  },
  {
    id: "syntax-generic",
    test: (r) => r.kind === "syntax" || isType(r, "SyntaxError", "IndentationError"),
    explain: (r) => ({
      title: "Python could not understand this line",
      summary: "The code breaks Python's grammar rules, so the program did not start at all.",
      steps: [
        `Look at ${onLine(r)}, near the marked spot, and also at the line just before it.`,
        "Check for a missing bracket, quote, colon or comma.",
        ...(r.details.previousLine
          ? [`The line before is ${code(r.details.previousLine.trim())}. Is it complete?`]
          : []),
      ],
    }),
  },
];

// ---------------------------------------------------------------- runtime rules

const runtimeRules: Rule[] = [
  {
    id: "unbound-local",
    test: (r) => isType(r, "UnboundLocalError"),
    explain: (r) => {
      const name = r.details.name ?? "the variable";
      return {
        title: `${code(name)} is used before it gets a value in this function`,
        summary: `Because the function assigns to ${code(name)} somewhere, Python treats it as a new local variable, and here it doesn't have a value yet.`,
        steps: [
          `Pass ${code(name)} into the function as a parameter and ${code("return")} the new value.`,
          `Or give ${code(name)} a value inside the function before using it.`,
        ],
        example: {
          wrong: "count = 0\ndef add():\n    count = count + 1",
          right: "def add(count):\n    return count + 1\n\ncount = add(0)",
        },
      };
    },
  },
  {
    id: "name-typo",
    test: (r) => isType(r, "NameError") && !!r.details.suggestion,
    explain: (r) => {
      const name = r.details.name ?? "?";
      const suggestion = r.details.suggestion ?? "";
      return {
        title: `Unknown name ${code(name)}. Did you mean ${code(suggestion)}?`,
        summary:
          "Python doesn't know anything with that name. Names must be spelled exactly the same everywhere, including capital letters.",
        steps: [`On ${onLine(r)}, change ${code(name)} to ${code(suggestion)}.`],
        example: { wrong: `${name}`, right: `${suggestion}` },
      };
    },
  },
  {
    id: "name-module-not-imported",
    test: (r) => isType(r, "NameError") && COMMON_MODULES.has(r.details.name ?? ""),
    explain: (r) => {
      const name = r.details.name ?? "";
      return {
        title: `${code(name)} is a module that needs importing`,
        summary: `${code(name)} comes with Python, but you have to import it before you can use it.`,
        steps: [`Add ${code(`import ${name}`)} at the top of your file.`],
        example: { wrong: `${name}.something()`, right: `import ${name}\n\n${name}.something()` },
      };
    },
  },
  {
    id: "name-undefined",
    test: (r) => isType(r, "NameError"),
    explain: (r) => {
      const name = r.details.name ?? "this name";
      return {
        title: `Unknown name ${code(name)}`,
        summary: `Python doesn't know anything called ${code(name)} at this point in the program.`,
        steps: [
          `Did you create it (${code(`${name} = ...`)}) before ${onLine(r)}? Python runs your code from top to bottom.`,
          "Is it spelled the same everywhere? Capital letters matter.",
          `If you meant text, put it in quotes: ${code(`"${name}"`)}.`,
        ],
        example: { wrong: "print(hello)", right: 'print("hello")' },
      };
    },
  },
  {
    id: "type-str-number-mix",
    test: (r) =>
      isType(r, "TypeError") &&
      /can only concatenate str \(not "(int|float)"\) to str|unsupported operand type\(s\) for [+-]=?: '(int|float)' and 'str'|'str' and '(int|float)'/.test(
        r.message,
      ),
    explain: (r) => {
      const numericText = r.values.filter(looksNumeric);
      return {
        title: "Text and a number can't be added together",
        summary: `${code("+")} joins two pieces of text, or adds two numbers, but it can't mix them.`,
        steps: [
          ...valueNotes(r.values, (v) => ["str", "int", "float"].includes(v.type)),
          ...(numericText.length
            ? [
                `${code("input()")} always gives you text, even when the user types digits. Convert it with ${code(`int(${numericText[0]?.name})`)} or ${code("float(...)")}.`,
              ]
            : []),
          `To do maths, turn text into a number with ${code("int(...)")} or ${code("float(...)")}.`,
          `To build a message, turn the number into text with ${code("str(...)")}, or use an f-string: ${code('f"Age: {age}"')}.`,
        ],
        example: {
          wrong: 'age = input("Age? ")\nprint(age + 1)',
          right: 'age = int(input("Age? "))\nprint(age + 1)',
        },
      };
    },
  },
  {
    id: "type-none-operand",
    test: (r) => isType(r, "TypeError") && /'NoneType'/.test(r.message),
    explain: () => none("Python tried to use a value that is `None`."),
  },
  {
    id: "type-unsupported-operand",
    test: (r) => isType(r, "TypeError") && /unsupported operand type\(s\)/.test(r.message),
    explain: (r) => {
      const [, op = "?", left = "?", right = "?"] =
        /unsupported operand type\(s\) for (.+?): '(\w+)' and '(\w+)'/.exec(r.message) ?? [];
      return {
        title: `${code(op)} doesn't work with ${code(left)} and ${code(right)}`,
        summary: `The values on both sides of ${code(op)} have types that can't be combined that way.`,
        steps: [
          ...valueNotes(r.values),
          `Convert one side so both have a type that works with ${code(op)}, for example two numbers.`,
        ],
      };
    },
  },
  {
    id: "type-not-callable",
    test: (r) => isType(r, "TypeError") && /object is not callable/.test(r.message),
    explain: (r) => {
      const type = /'(\w+)' object is not callable/.exec(r.message)?.[1] ?? "value";
      const hidden = [...r.locals, ...r.values].find(
        (v) => BUILTIN_FUNCTIONS.has(v.name) && v.type === type,
      );
      return {
        title: `A ${code(type)} value was used like a function`,
        summary: `Putting ${code("( )")} after something calls it as a function, but this value is a ${code(type)}, not a function.`,
        steps: hidden
          ? [
              `You stored a value in ${code(hidden.name)}, which hides Python's ${code(`${hidden.name}()`)} function. Rename your variable, for example to ${code(`my_${hidden.name}`)} or ${code("total")}.`,
            ]
          : [
              `To multiply, write the ${code("*")}: ${code("2 * (3 + 4)")}, not ${code("2(3 + 4)")}.`,
              "Check that a variable doesn't have the same name as a function you call later.",
            ],
        example: hidden
          ? {
              wrong: `${hidden.name} = 0\n${hidden.name}([1, 2])`,
              right: `total = 0\n${hidden.name}([1, 2])`,
            }
          : undefined,
      };
    },
  },
  {
    id: "type-not-subscriptable",
    test: (r) => isType(r, "TypeError") && /object is not subscriptable/.test(r.message),
    explain: (r) => {
      const type = /'(\w+)' object is not subscriptable/.exec(r.message)?.[1] ?? "value";
      if (type === "NoneType") return none("Square brackets were used on `None`.");
      if (type === "function" || type === "builtin_function_or_method" || type === "method") {
        return {
          title: "Use `( )` to call a function, not `[ ]`",
          summary: `Square brackets pick an item from a list, string or dictionary. To call a function, use parentheses.`,
          steps: [
            `On ${onLine(r)}, change the ${code("[ ]")} after the function name to ${code("( )")}.`,
          ],
          example: { wrong: "len[names]", right: "len(names)" },
        };
      }
      return {
        title: `Can't use ${code("[ ]")} on a ${code(type)}`,
        summary: `Square brackets pick an item from a list, string or dictionary. A ${code(type)} doesn't have items.`,
        steps: [
          ...valueNotes(r.values, (v) => v.type === type),
          "Check that the variable holds the list or text you expect.",
        ],
      };
    },
  },
  {
    id: "type-not-iterable",
    test: (r) => isType(r, "TypeError") && /'(int|float)' object is not iterable/.test(r.message),
    explain: () => ({
      title: "Can't loop over a number",
      summary: `A ${code("for")} loop needs a collection of values (a list, text, a range…). A single number is not one.`,
      steps: [`To repeat something ${code("n")} times, loop over ${code("range(n)")}.`],
      example: { wrong: "for i in 5:", right: "for i in range(5):" },
    }),
  },
  {
    id: "type-missing-argument",
    test: (r) =>
      isType(r, "TypeError") &&
      /missing \d+ required (positional|keyword-only) arguments?/.test(r.message),
    explain: (r) => {
      const fn = /^([\w.]+)\(\)/.exec(r.message)?.[1] ?? "The function";
      const names = [...r.message.matchAll(/'(\w+)'/g)].map((m) => code(m[1] ?? ""));
      return {
        title: `${code(`${fn}()`)} needs more values`,
        summary: `The function's definition lists parameters${names.length ? ` (${names.join(", ")})` : ""} that were not given when it was called.`,
        steps: [
          `Pass a value for each parameter when you call ${code(`${fn}(...)`)} on ${onLine(r)}.`,
        ],
        example: {
          wrong: "def greet(name): ...\n\ngreet()",
          right: 'def greet(name): ...\n\ngreet("Ada")',
        },
      };
    },
  },
  {
    id: "type-too-many-arguments",
    test: (r) =>
      isType(r, "TypeError") &&
      /takes \d+ positional arguments? but \d+ (were|was) given/.test(r.message),
    explain: (r) => {
      const [, fn = "function", takes = "0", given = "1"] =
        /^([\w.]+)\(\) takes (\d+) positional arguments? but (\d+)/.exec(r.message) ?? [];
      const forgotSelf = fn.includes(".") && Number(given) === Number(takes) + 1;
      return forgotSelf
        ? {
            title: "Did you forget `self`?",
            summary: `Methods automatically receive the object as their first argument. ${code(`${fn}()`)} has no parameter for it.`,
            steps: [`Add ${code("self")} as the first parameter of the method.`],
            example: {
              wrong: "class Dog:\n    def bark():",
              right: "class Dog:\n    def bark(self):",
            },
          }
        : {
            title: `${code(`${fn}()`)} got too many values`,
            summary: `It accepts ${takes} positional value(s) but was given ${given}.`,
            steps: [
              `Compare the call on ${onLine(r)} with the function's ${code("def")} line and remove the extra values.`,
            ],
          };
    },
  },
  {
    id: "value-int-parse",
    test: (r) =>
      isType(r, "ValueError") && /invalid literal for int\(\) with base 10/.test(r.message),
    explain: (r) => {
      const text = /base 10: (.*)$/.exec(r.message)?.[1] ?? "the text";
      const empty = text === "''";
      const decimal = /\d\.\d/.test(text);
      return {
        title: `${code("int()")} couldn't turn ${code(text)} into a whole number`,
        summary: empty
          ? "The text was empty. Maybe Enter was pressed without typing anything."
          : `${code("int()")} only accepts text made of digits, like ${code("'42'")}.`,
        steps: [
          ...(decimal
            ? [`${code(text)} has a decimal point. Use ${code("float(...)")} for numbers like 3.5.`]
            : []),
          "Check what was typed. Spaces, letters and symbols are not allowed.",
          `To ask again until the answer is valid, use ${code("try:")} / ${code("except ValueError:")} in a loop.`,
        ],
        example: decimal
          ? { wrong: 'int("3.5")', right: 'float("3.5")' }
          : {
              wrong: 'age = int(input("Age? "))',
              right:
                'text = input("Age? ")\nif text.isdigit():\n    age = int(text)\nelse:\n    print("Please type digits, like 17")',
            },
      };
    },
  },
  {
    id: "value-float-parse",
    test: (r) => isType(r, "ValueError") && /could not convert string to float/.test(r.message),
    explain: (r) => {
      const text = /float: (.*)$/.exec(r.message)?.[1] ?? "the text";
      return {
        title: `${code("float()")} couldn't turn ${code(text)} into a number`,
        summary: `${code("float()")} accepts text like ${code("'3.5'")} or ${code("'10'")}. Use a dot, not a comma, for decimals.`,
        steps: [
          "Check what was typed: no letters, spaces or commas.",
          `Use ${code("try:")} / ${code("except ValueError:")} to handle bad input.`,
        ],
      };
    },
  },
  {
    id: "value-unpack",
    test: (r) =>
      isType(r, "ValueError") && /(not enough|too many) values to unpack/.test(r.message),
    explain: (r) => ({
      title: "The number of variables doesn't match the number of values",
      summary: `When you write ${code("a, b = ...")}, the right side must have exactly as many values as there are names on the left.`,
      steps: [
        ...valueNotes(r.values),
        "Add or remove names on the left, or check the list on the right.",
      ],
      example: { wrong: "x, y = [1, 2, 3]", right: "x, y, z = [1, 2, 3]" },
    }),
  },
  {
    id: "index-out-of-range",
    test: (r) => isType(r, "IndexError") && /index out of range/.test(r.message),
    explain: (r) => {
      const sized = r.values.filter((v) => typeof v.length === "number");
      return {
        title: "That position doesn't exist",
        summary:
          "You asked for an item at a position past the end. Positions start at 0, so the last item is at `len(x) - 1`.",
        steps: [
          ...sized.map((v) =>
            v.length === 0
              ? `${code(v.name)} is empty, so it has no positions at all.`
              : `${code(v.name)} has ${v.length} item(s), so valid positions are 0 to ${(v.length ?? 1) - 1}.`,
          ),
          `In loops, use ${code("for item in items:")} or ${code("range(len(items))")} so you never go past the end.`,
        ],
        example: {
          wrong: "nums = [10, 20, 30]\nprint(nums[3])",
          right: "nums = [10, 20, 30]\nprint(nums[2])",
        },
      };
    },
  },
  {
    id: "key-missing",
    test: (r) => isType(r, "KeyError"),
    explain: (r) => {
      const key = r.details.key ?? r.message;
      const dict = r.values.find((v) => v.keys);
      return {
        title: `The key ${code(key)} isn't in the dictionary`,
        summary:
          "A dictionary only has the keys you put in it, spelled exactly the same, including capital letters.",
        steps: [
          ...(dict
            ? [
                `${code(dict.name)} has these keys: ${dict.keys?.length ? dict.keys.map(code).join(", ") : "(none, it's empty)"}.`,
              ]
            : []),
          `Check if a key exists first: ${code(`if ${key} in my_dict:`)}.`,
          `Or use ${code(`my_dict.get(${key}, default)`)} to get a fallback value.`,
        ],
      };
    },
  },
  {
    id: "attribute-shadowed-module",
    test: (r) =>
      (isType(r, "AttributeError") || isType(r, "ImportError")) && !!r.details.shadowedModule,
    explain: (r) => shadowedModule(r.details.shadowedModule ?? "module", r.details.shadowPath),
  },
  {
    id: "attribute-partially-initialized",
    test: (r) =>
      isType(r, "AttributeError") && /partially initialized module '(\w+)'/.test(r.message),
    explain: (r) =>
      shadowedModule(/partially initialized module '(\w+)'/.exec(r.message)?.[1] ?? "module"),
  },
  {
    id: "attribute-none",
    test: (r) => isType(r, "AttributeError") && r.details.objectType === "NoneType",
    explain: () => none("Python tried to use `.something` on `None`."),
  },
  {
    id: "attribute-typo",
    test: (r) => isType(r, "AttributeError") && !!r.details.suggestion,
    explain: (r) => ({
      title: `${code(r.details.objectType ?? "This value")} has no ${code(r.details.name ?? "?")}. Did you mean ${code(r.details.suggestion ?? "")}?`,
      summary: "The name after the dot is misspelled.",
      steps: [
        `On ${onLine(r)}, change ${code(`.${r.details.name}`)} to ${code(`.${r.details.suggestion}`)}.`,
      ],
    }),
  },
  {
    id: "attribute-generic",
    test: (r) => isType(r, "AttributeError"),
    explain: (r) => ({
      title: `${code(r.details.objectType ?? "This value")} doesn't have ${code(r.details.name ?? "that")}`,
      summary: "The name after the dot doesn't exist for this type of value.",
      steps: [
        ...valueNotes(r.values),
        "Check the spelling after the dot.",
        `Check the value's type: maybe it's not what you expect. ${code("dir(value)")} lists what it has.`,
      ],
    }),
  },
  {
    id: "module-not-found",
    test: (r) => isType(r, "ModuleNotFoundError"),
    explain: (r) => {
      const name = (r.details.name ?? "").split(".")[0] || "this module";
      const pip = PIP_NAMES[name] ?? name;
      return {
        title: `Python can't find the module ${code(name)}`,
        summary:
          "It isn't part of Python's standard library and isn't installed, or the name is misspelled.",
        steps: [
          "Check the spelling, including capital letters.",
          `If it is a package from the internet, install it. In a terminal run ${code(`python -m pip install ${pip}`)}. (A package manager inside PyDE is planned.)`,
          "If it's your own file, keep it in the same folder as this program.",
        ],
      };
    },
  },
  {
    id: "import-name",
    test: (r) => isType(r, "ImportError") && /cannot import name/.test(r.message),
    explain: (r) => {
      const [, name = "?", module = "?"] =
        /cannot import name '(\w+)' from '([\w.]+)'/.exec(r.message) ?? [];
      return {
        title: `${code(module)} has no ${code(name)}`,
        summary: "The module was found, but it doesn't contain that name.",
        steps: [
          "Check the spelling and capital letters.",
          `Look up what ${code(module)} provides, for example with ${code(`import ${module}; print(dir(${module}))`)}.`,
        ],
      };
    },
  },
  {
    id: "zero-division",
    test: (r) => isType(r, "ZeroDivisionError"),
    explain: (r) => ({
      title: "Dividing by zero",
      summary: "Maths doesn't allow dividing by 0, so Python stops.",
      steps: [
        ...valueNotes(r.values, (v) => v.repr === "0" || v.repr === "0.0" || v.length === 0),
        `Check the value after ${code("/")}, ${code("//")} or ${code("%")} before dividing: ${code("if count != 0:")}.`,
        `An average of an empty list divides by ${code("len([])")}, which is 0.`,
      ],
    }),
  },
  {
    id: "recursion",
    test: (r) => isType(r, "RecursionError"),
    explain: (r) => {
      const fn = r.details.function;
      return {
        title: fn ? `${code(`${fn}()`)} keeps calling itself` : "A function keeps calling itself",
        summary:
          "A function that calls itself needs a stopping case. Without one it repeats until Python gives up.",
        steps: [
          `Add a base case at the start, e.g. ${code("if n == 0: return 1")}.`,
          "Make sure each call moves closer to that base case.",
        ],
      };
    },
  },
  {
    id: "file-not-found",
    test: (r) => isType(r, "FileNotFoundError"),
    explain: (r) => ({
      title: `Can't find the file ${code(r.details.filename ?? "?")}`,
      summary: r.details.cwd
        ? `Python looked for it in ${code(r.details.cwd)}.`
        : "Python looked for it in the program's folder.",
      steps: [
        ...(r.details.suggestion
          ? [`There is a file called ${code(r.details.suggestion)}. Did you mean that one?`]
          : []),
        "Check the name and the extension (e.g. `.txt`). Windows sometimes hides extensions.",
        "Save your program in the same folder as the file, or use the file's full path.",
      ],
    }),
  },
  {
    id: "permission-error",
    test: (r) => isType(r, "PermissionError"),
    explain: (r) => ({
      title: "Not allowed to use this file",
      summary: `Your computer refused access to ${code(r.details.filename ?? "the file")}.`,
      steps: [
        "Close the file if another program (like Excel) has it open.",
        "Check you are not opening a folder instead of a file.",
        "Choose a folder you own, like Documents.",
      ],
    }),
  },
  {
    id: "eof-input",
    test: (r) => isType(r, "EOFError"),
    explain: () => ({
      title: "`input()` didn't get an answer",
      summary: "The program asked for input, but input was closed before anything was typed.",
      steps: [
        "Run the program again, type your answer in the input box below the output, and press Enter.",
      ],
    }),
  },
  {
    id: "keyboard-interrupt",
    test: (r) => isType(r, "KeyboardInterrupt"),
    explain: () => ({
      title: "The program was interrupted",
      summary: "The program was stopped before it finished.",
      steps: ["Run it again when you're ready."],
    }),
  },
  {
    id: "assertion",
    test: (r) => isType(r, "AssertionError"),
    explain: (r) => ({
      title: "An `assert` check failed",
      summary: `${code("assert")} stops the program when its condition is ${code("False")}.${r.message ? ` The message was: ${code(r.message)}.` : ""}`,
      steps: [...valueNotes(r.values), `Check why the condition on ${onLine(r)} is False.`],
    }),
  },
  {
    id: "memory",
    test: (r) => isType(r, "MemoryError"),
    explain: () => ({
      title: "Out of memory",
      summary: "The program tried to store more data than your computer has room for.",
      steps: [
        "Look for a list or string that keeps growing inside a loop that never ends.",
        "Work with smaller amounts of data.",
      ],
    }),
  },
];

/** Used when no rule matches. */
export const fallbackRule: Rule = {
  id: "generic",
  test: () => true,
  explain: (r) => ({
    title: `${r.type} on ${onLine(r)}`,
    summary: r.message ? `Python says: ${code(r.message)}.` : "Python stopped with an error.",
    steps: [
      ...valueNotes(r.values),
      `Look at ${onLine(r)} and the values it uses.`,
      "Read the last line of the red error text: it names the problem.",
      `Add ${code("print(...)")} before the line to see what your variables hold.`,
    ],
  }),
};

const PYTHON_KEYWORDS = new Set([
  "False",
  "None",
  "True",
  "and",
  "as",
  "assert",
  "async",
  "await",
  "break",
  "class",
  "continue",
  "def",
  "del",
  "elif",
  "else",
  "except",
  "finally",
  "for",
  "from",
  "global",
  "if",
  "import",
  "in",
  "is",
  "lambda",
  "nonlocal",
  "not",
  "or",
  "pass",
  "raise",
  "return",
  "try",
  "while",
  "with",
  "yield",
]);

/** Checked before the general syntax rules: these share their messages with them. */
const earlySyntaxRules: Rule[] = [
  {
    id: "syntax-else-if",
    test: (r) => isType(r, "SyntaxError") && /^\s*else\s+if\b/.test(r.sourceLine ?? ""),
    explain: (r) => ({
      title: "Python writes `elif`, not `else if`",
      summary: `To test another condition after an ${code("if")}, Python uses one word: ${code("elif")}.`,
      steps: [`Change ${code("else if")} on ${onLine(r)} to ${code("elif")}.`],
      example: {
        wrong: 'if n > 0:\n    print("positive")\nelse if n < 0:\n    print("negative")',
        right: 'if n > 0:\n    print("positive")\nelif n < 0:\n    print("negative")',
      },
    }),
  },
  {
    id: "syntax-keyword-as-name",
    test: (r) => {
      const word = /^\s*([A-Za-z_]\w*)\s*=[^=]/.exec(r.sourceLine ?? "")?.[1];
      return isType(r, "SyntaxError") && word !== undefined && PYTHON_KEYWORDS.has(word);
    },
    explain: (r) => {
      const word = /^\s*([A-Za-z_]\w*)/.exec(r.sourceLine ?? "")?.[1] ?? "?";
      return {
        title: `${code(word)} is a Python word and can't be a variable name`,
        summary: `Python keeps some words for itself, like ${code("if")}, ${code("for")} and ${code("class")}. They can't hold values.`,
        steps: [
          `Pick another name on ${onLine(r)}, for example ${code(`my_${word}`)} or ${code(`${word}_name`)}.`,
          "Change the name everywhere you use it.",
        ],
        example: { wrong: `${word} = 5`, right: `my_${word} = 5` },
      };
    },
  },
];

const extraRuntimeRules: Rule[] = [
  {
    id: "type-str-item-assignment",
    test: (r) =>
      isType(r, "TypeError") && /'str' object does not support item assignment/.test(r.message),
    explain: (r) => ({
      title: "Text can't be changed letter by letter",
      summary:
        "Strings in Python never change after they are made. To change one letter, build a new string.",
      steps: [
        ...valueNotes(r.values, (v) => v.type === "str"),
        `Make a new string with slices: ${code('word = "H" + word[1:]')}.`,
        `Or use ${code(".replace()")}: ${code('word = word.replace("h", "H")')}.`,
      ],
      example: {
        wrong: 'word = "hello"\nword[0] = "H"',
        right: 'word = "hello"\nword = "H" + word[1:]',
      },
    }),
  },
  {
    id: "type-str-as-int",
    test: (r) =>
      isType(r, "TypeError") && /'str' object cannot be interpreted as an integer/.test(r.message),
    explain: (r) => ({
      title: "A whole number was needed, but this is text",
      summary: `${code("range()")} and similar tools count with whole numbers. ${code("input()")} always gives back text, even when you type digits.`,
      steps: [
        ...valueNotes(r.values, (v) => v.type === "str"),
        `Turn the text into a number first: ${code('n = int(input("How many? "))')}.`,
      ],
      example: {
        wrong: 'n = input("How many? ")\nfor i in range(n):',
        right: 'n = int(input("How many? "))\nfor i in range(n):',
      },
    }),
  },
  {
    id: "type-index-not-int",
    test: (r) =>
      isType(r, "TypeError") && /indices must be integers or slices, not/.test(r.message),
    explain: (r) => {
      const type = /not (\w+)/.exec(r.message)?.[1] ?? "something else";
      return {
        title: `List positions are numbers, not ${code(type)}`,
        summary: `Inside ${code("[ ]")} a list needs a position like ${code("0")} or ${code("1")}, but it got a ${code(type)}.`,
        steps: [
          ...valueNotes(r.values),
          `In ${code("for item in items:")}, ${code("item")} already is the value, so write ${code("item")} instead of ${code("items[item]")}.`,
          `If you need the positions, loop with ${code("for i in range(len(items)):")}.`,
          ...(type === "str"
            ? [`If the position came from ${code("input()")}, use ${code("int(...)")} on it.`]
            : []),
        ],
        example: {
          wrong: 'names = ["Ada", "Bob"]\nfor name in names:\n    print(names[name])',
          right: 'names = ["Ada", "Bob"]\nfor name in names:\n    print(name)',
        },
      };
    },
  },
  {
    id: "value-not-in-list",
    test: (r) => isType(r, "ValueError") && /not in list|is not in list/.test(r.message),
    explain: (r) => ({
      title: "That value isn't in the list",
      summary: `${code(".remove()")} and ${code(".index()")} stop the program when the list doesn't contain the value.`,
      steps: [
        ...valueNotes(r.values),
        `Check first: ${code("if x in items:")} and only then remove it or ask for its position.`,
        "Watch out for text versus numbers: `'5'` and `5` are different values.",
      ],
      example: {
        wrong: "items = [1, 2, 3]\nitems.remove(5)",
        right: "items = [1, 2, 3]\nif 5 in items:\n    items.remove(5)",
      },
    }),
  },
  {
    id: "value-math-domain",
    test: (r) =>
      isType(r, "ValueError") &&
      /math domain error|expected a (nonnegative|positive) input/.test(r.message),
    explain: (r) => ({
      title: "This math function can't take that number",
      summary: `Some functions only work for some numbers: ${code("math.sqrt()")} needs a number that is 0 or more, ${code("math.log()")} needs one above 0.`,
      steps: [
        ...valueNotes(r.values, (v) => v.type === "int" || v.type === "float"),
        `Check the number before the call, e.g. ${code("if x >= 0:")}.`,
      ],
    }),
  },
  {
    id: "overflow",
    test: (r) => isType(r, "OverflowError"),
    explain: (r) => ({
      title: "The number got too big",
      summary: `A decimal number (${code("float")}) can only grow so large. This result went past that.`,
      steps: [
        ...valueNotes(r.values),
        `Whole numbers (${code("int")}) can grow without limit: try ${code("2 ** 10000")} instead of ${code("2.0 ** 10000")}.`,
        "If a loop makes the number grow, check that the loop stops in time.",
      ],
    }),
  },
  {
    id: "is-a-directory",
    test: (r) => isType(r, "IsADirectoryError"),
    explain: (r) => ({
      title: "That's a folder, not a file",
      summary: `${code(r.details.filename ?? "This path")} is a folder. ${code("open()")} needs a file inside it.`,
      steps: [`Add the file name to the path, like ${code('"data/scores.txt"')}.`],
    }),
  },
];

/** Ordered: the first rule whose `test` passes wins. */
export const rules: readonly Rule[] = [
  ...earlySyntaxRules,
  ...syntaxRules,
  ...extraRuntimeRules,
  ...runtimeRules,
];
