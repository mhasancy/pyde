"""Tests for pyde_runner.py. Run with: python -m unittest discover -s python/tests"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
import textwrap
import unittest

RUNNER = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "pyde_runner.py")


class RunResult:
    def __init__(self, completed: subprocess.CompletedProcess, report: dict | None):
        self.code = completed.returncode
        self.stdout = completed.stdout
        self.stderr = completed.stderr
        self.report = report


def run(source: str, stdin: str = "", display_name: str | None = None, files: dict[str, str] | None = None) -> RunResult:
    with tempfile.TemporaryDirectory() as workdir:
        script = os.path.join(workdir, "main.py")
        with open(script, "w", encoding="utf-8") as handle:
            handle.write(textwrap.dedent(source))
        for name, content in (files or {}).items():
            with open(os.path.join(workdir, name), "w", encoding="utf-8") as handle:
                handle.write(content)
        report_path = os.path.join(workdir, "report.json")
        command = [sys.executable, "-u", "-X", "utf8", RUNNER, "--report", report_path]
        if display_name:
            command += ["--display-name", display_name]
        command += ["--", script]
        env = dict(os.environ, PYTHONIOENCODING="utf-8")
        completed = subprocess.run(
            command, input=stdin.encode("utf-8"), capture_output=True, cwd=workdir, env=env, timeout=30
        )
        completed.stdout = completed.stdout.decode("utf-8")
        completed.stderr = completed.stderr.decode("utf-8")
        report = None
        if os.path.exists(report_path):
            with open(report_path, encoding="utf-8") as handle:
                report = json.load(handle)
        return RunResult(completed, report)


class SuccessTests(unittest.TestCase):
    def test_prints_output_and_writes_no_report(self):
        result = run('print("hello")\n')
        self.assertEqual(result.code, 0)
        self.assertEqual(result.stdout, "hello\n")
        self.assertIsNone(result.report)

    def test_reads_input(self):
        result = run('name = input("Name: ")\nprint("Hi", name)\n', stdin="Ada\n")
        self.assertEqual(result.stdout, "Name: Hi Ada\n")

    def test_unicode_output(self):
        result = run('print("সালাম 👋")\n')
        self.assertEqual(result.stdout, "সালাম 👋\n")

    def test_sys_exit_code_is_kept(self):
        result = run("import sys\nsys.exit(3)\n")
        self.assertEqual(result.code, 3)
        self.assertIsNone(result.report)

    def test_dunder_main_guard_runs(self):
        result = run('if __name__ == "__main__":\n    print("main")\n')
        self.assertEqual(result.stdout, "main\n")


class SyntaxErrorTests(unittest.TestCase):
    def test_missing_colon(self):
        result = run("if True\n    print(1)\n")
        self.assertEqual(result.code, 1)
        report = result.report
        self.assertEqual(report["kind"], "syntax")
        self.assertEqual(report["type"], "SyntaxError")
        self.assertEqual(report["line"], 1)
        self.assertIn("':'", report["message"])
        self.assertIn("SyntaxError", result.stderr)

    def test_indentation_error_type(self):
        result = run("def f():\nprint(1)\n")
        self.assertEqual(result.report["type"], "IndentationError")
        self.assertEqual(result.report["line"], 2)
        self.assertEqual(result.report["details"]["previousLine"], "def f():")


class RuntimeErrorTests(unittest.TestCase):
    def test_name_error_suggests_spelling(self):
        result = run('pritn("hi")\n')
        report = result.report
        self.assertEqual(report["type"], "NameError")
        self.assertEqual(report["line"], 1)
        self.assertEqual(report["details"]["name"], "pritn")
        self.assertEqual(report["details"]["suggestion"], "print")

    def test_name_error_suggests_capitalised_keyword(self):
        result = run("ready = true\n")
        self.assertEqual(result.report["details"]["suggestion"], "True")

    def test_runner_frames_are_hidden(self):
        result = run("1 / 0\n")
        self.assertIn("ZeroDivisionError", result.stderr)
        self.assertNotIn("pyde_runner", result.stderr)

    def test_display_name_and_source_line(self):
        result = run('x = 1\nprint(y)\n', display_name="untitled.py")
        self.assertIn('File "untitled.py", line 2', result.stderr)
        self.assertIn("print(y)", result.stderr)
        self.assertEqual(result.report["file"], "untitled.py")
        self.assertEqual(result.report["sourceLine"], "print(y)")

    def test_index_error_reports_list_length(self):
        result = run("nums = [1, 2, 3]\nprint(nums[5])\n")
        report = result.report
        self.assertEqual(report["type"], "IndexError")
        self.assertEqual(report["line"], 2)
        nums = next(v for v in report["values"] if v["name"] == "nums")
        self.assertEqual(nums["length"], 3)
        self.assertEqual(nums["type"], "list")

    def test_key_error_lists_keys(self):
        result = run('ages = {"ada": 36}\nprint(ages["bob"])\n')
        report = result.report
        self.assertEqual(report["details"]["key"], "'bob'")
        ages = next(v for v in report["values"] if v["name"] == "ages")
        self.assertEqual(ages["keys"], ["'ada'"])

    def test_type_error_values_show_types(self):
        result = run('age = "17"\nprint(age + 1)\n')
        report = result.report
        self.assertEqual(report["type"], "TypeError")
        age = next(v for v in report["values"] if v["name"] == "age")
        self.assertEqual(age["type"], "str")
        self.assertEqual(age["repr"], "'17'")

    def test_error_inside_function_points_at_user_line_and_locals(self):
        result = run(
            """
            def average(items):
                total = sum(items)
                return total / len(items)

            average([])
            """
        )
        report = result.report
        self.assertEqual(report["type"], "ZeroDivisionError")
        self.assertEqual(report["line"], 4)
        self.assertEqual([f["function"] for f in report["frames"]], ["<module>", "average"])
        self.assertIn("total", [item["name"] for item in report["locals"]])

    def test_attribute_error_suggestion(self):
        result = run('"abc".uper()\n')
        details = result.report["details"]
        self.assertEqual(details["objectType"], "str")
        self.assertEqual(details["suggestion"], "upper")

    def test_file_named_like_stdlib_module_is_detected(self):
        result = run("import random\nprint(random.randint(1, 6))\n", files={"random.py": "x = 1\n"})
        details = result.report["details"]
        self.assertEqual(result.report["type"], "AttributeError")
        self.assertEqual(details["shadowedModule"], "random")

    def test_file_not_found_reports_cwd(self):
        result = run('open("data.txt")\n', files={"date.txt": ""})
        details = result.report["details"]
        self.assertEqual(details["filename"], "data.txt")
        self.assertTrue(details["cwd"])
        self.assertEqual(details["suggestion"], "date.txt")

    def test_recursion_error_names_function(self):
        result = run("def f(n):\n    return f(n + 1)\n\nf(0)\n")
        self.assertEqual(result.report["type"], "RecursionError")
        self.assertEqual(result.report["details"]["function"], "f")

    def test_eof_error_when_no_input(self):
        result = run('input("Name: ")\n')
        self.assertEqual(result.report["type"], "EOFError")


if __name__ == "__main__":
    unittest.main()
