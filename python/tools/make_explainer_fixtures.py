"""Regenerate src/features/assistant/explain/fixtures.json from real Python errors.

The TypeScript explainer tests use these reports, so they always match what
pyde_runner.py really produces. Run after changing the runner or adding a case:

    python python/tools/make_explainer_fixtures.py

Each case: (id, source, stdin, extra files).
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RUNNER = os.path.join(ROOT, "python", "pyde_runner.py")
OUTPUT = os.path.join(ROOT, "src", "features", "assistant", "explain", "fixtures.json")

CASES: list[tuple[str, str, str, dict[str, str]]] = [
    ("missing-colon", "if True\n    print(1)\n", "", {}),
    ("unclosed-bracket", 'print("hi"\n', "", {}),
    ("mismatched-bracket", "print(len([1, 2, 3)))\n", "", {}),
    ("assign-in-if", "x = 1\nif x = 1:\n    pass\n", "", {}),
    ("assign-to-literal", "10 = score\n", "", {}),
    ("unterminated-string", 'print("hi)\n', "", {}),
    ("print-statement", 'print "hi"\n', "", {}),
    ("missing-comma", 'total = 1\nprint("Total:" total)\n', "", {}),
    ("smart-quotes", "print(“hi”)\n", "", {}),
    ("expected-indent", "for n in range(3):\nprint(n)\n", "", {}),
    ("unexpected-indent", "x = 1\n    print(x)\n", "", {}),
    ("unindent-mismatch", "if True:\n        x = 1\n    y = 2\n", "", {}),
    ("tabs-and-spaces", "if True:\n\tx = 1\n        y = 2\n", "", {}),
    ("unbound-local", "count = 0\ndef add():\n    count = count + 1\nadd()\n", "", {}),
    ("name-typo", 'pritn("hi")\n', "", {}),
    ("module-not-imported", "print(math.pi)\n", "", {}),
    ("name-undefined", "print(hello)\n", "", {}),
    ("str-plus-int", 'age = "17"\nprint(age + 1)\n', "", {}),
    ("int-plus-str", 'n = 5\nprint(n + " apples")\n', "", {}),
    ("input-plus-int", 'age = input("Age? ")\nprint(age + 1)\n', "17\n", {}),
    ("none-operand", "def f():\n    pass\nprint(f() + 1)\n", "", {}),
    ("unsupported-operand", "print([1] - [1])\n", "", {}),
    ("hidden-builtin", "sum = 0\nprint(sum([1, 2]))\n", "", {}),
    ("missing-operator", "x = 2(3 + 4)\n", "", {}),
    ("brackets-on-function", "names = [1]\nprint(len[names])\n", "", {}),
    ("int-subscript", "x = 5\nprint(x[0])\n", "", {}),
    ("loop-over-int", "for i in 5:\n    pass\n", "", {}),
    ("missing-argument", "def greet(name):\n    print(name)\ngreet()\n", "", {}),
    ("forgot-self", "class Dog:\n    def bark():\n        print('woof')\nDog().bark()\n", "", {}),
    ("too-many-arguments", "def f(a):\n    pass\nf(1, 2)\n", "", {}),
    ("int-parse", 'int("abc")\n', "", {}),
    ("int-parse-decimal", 'int("3.5")\n', "", {}),
    ("int-parse-empty", 'n = int(input("Number? "))\n', "\n", {}),
    ("float-parse", 'float("abc")\n', "", {}),
    ("unpack", "x, y = [1, 2, 3]\n", "", {}),
    ("index-out-of-range", "nums = [1, 2, 3]\nprint(nums[5])\n", "", {}),
    ("key-missing", 'ages = {"ada": 36}\nprint(ages["bob"])\n', "", {}),
    ("shadowed-module", "import random\nprint(random.randint(1, 6))\n", "", {"random.py": "x = 1\n"}),
    ("attribute-on-none", "x = None\nx.append(1)\n", "", {}),
    ("attribute-typo", '"abc".uper()\n', "", {}),
    ("attribute-generic", "x = 5\nx.append(1)\n", "", {}),
    ("module-not-found", "import numpyy\n", "", {}),
    ("import-name", "from math import sqroot\n", "", {}),
    ("zero-division", "total = 10\ncount = 0\nprint(total / count)\n", "", {}),
    ("recursion", "def f(n):\n    return f(n + 1)\n\nf(0)\n", "", {}),
    ("file-not-found", 'open("data.txt")\n', "", {}),
    ("eof", 'input("Name: ")\n', "", {}),
    ("assertion", "x = 3\nassert x > 5, 'x is too small'\n", "", {}),
    ("keyboard-interrupt", "raise KeyboardInterrupt\n", "", {}),
    ("generic", "raise RuntimeError('boom')\n", "", {}),
    ("else-if", "x = 1\nif x == 1:\n    pass\nelse if x == 2:\n    pass\n", "", {}),
    ("keyword-as-name", "class = 5\n", "", {}),
    ("str-item-assignment", 'word = "hello"\nword[0] = "H"\n', "", {}),
    ("range-of-input", 'n = input("How many? ")\nfor i in range(n):\n    pass\n', "3\n", {}),
    ("list-index-str", 'names = ["Ada"]\nfor name in names:\n    print(names[name])\n', "", {}),
    ("remove-missing", "items = [1, 2, 3]\nitems.remove(5)\n", "", {}),
    ("math-domain", "import math\nx = -1\nprint(math.sqrt(x))\n", "", {}),
    ("overflow", "x = 2.0\nprint(x ** 10000)\n", "", {}),
    (
        "thread-index",
        "import threading\nnums = [1, 2]\nworker = threading.Thread(target=lambda: nums[5], name='worker')\n"
        "worker.start()\nworker.join()\n",
        "",
        {},
    ),
]


def report_for(source: str, stdin: str, files: dict[str, str]) -> dict:
    with tempfile.TemporaryDirectory() as workdir:
        script = os.path.join(workdir, "main.py")
        with open(script, "w", encoding="utf-8") as handle:
            handle.write(source)
        for name, content in files.items():
            with open(os.path.join(workdir, name), "w", encoding="utf-8") as handle:
                handle.write(content)
        report_path = os.path.join(workdir, "report.json")
        subprocess.run(
            [sys.executable, "-u", "-X", "utf8", RUNNER, "--report", report_path, "--display-name", "main.py", "--", script],
            input=stdin,
            capture_output=True,
            text=True,
            encoding="utf-8",
            cwd=workdir,
            timeout=30,
        )
        with open(report_path, encoding="utf-8") as handle:
            raw = handle.read()
        # Make the file independent of the machine that generated it.
        for path in {os.path.realpath(workdir), workdir}:
            raw = raw.replace(json.dumps(path)[1:-1], "/project")
        raw = raw.replace("/project\\\\", "/project/")  # Windows separators after the folder
        report = json.loads(raw)
    report["python"] = "fixture"
    for frame in report["frames"]:
        if not frame["isUser"]:
            frame["file"] = "<library>"
    return report


def main() -> None:
    fixtures = {case_id: report_for(source, stdin, files) for case_id, source, stdin, files in CASES}
    with open(OUTPUT, "w", encoding="utf-8") as handle:
        json.dump(fixtures, handle, ensure_ascii=False, indent=2)
        handle.write("\n")
    print(f"wrote {len(fixtures)} reports to {os.path.relpath(OUTPUT, ROOT)} (Python {sys.version.split()[0]})")


if __name__ == "__main__":
    main()
