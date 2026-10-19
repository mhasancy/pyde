"""Tests for pyde_runner.py. Run with: python -m unittest discover -s python/tests"""

from __future__ import annotations

import importlib.util
import json
import os
import socket
import subprocess
import sys
import tempfile
import textwrap
import unittest

RUNNER = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "pyde_runner.py")


class RunResult:
    def __init__(
        self,
        completed: subprocess.CompletedProcess,
        report: dict | None,
        variables: list | None,
        trace: dict | None,
    ):
        self.code = completed.returncode
        self.stdout = completed.stdout
        self.stderr = completed.stderr
        self.report = report
        self.variables = variables
        self.trace = trace


def run(
    source: str,
    stdin: str = "",
    display_name: str | None = None,
    files: dict[str, str] | None = None,
    script_args: list[str] | None = None,
    with_globals: bool = False,
    trace: bool = False,
) -> RunResult:
    with tempfile.TemporaryDirectory() as workdir:
        script = os.path.join(workdir, "main.py")
        with open(script, "w", encoding="utf-8") as handle:
            handle.write(textwrap.dedent(source))
        for name, content in (files or {}).items():
            with open(os.path.join(workdir, name), "w", encoding="utf-8") as handle:
                handle.write(content)
        report_path = os.path.join(workdir, "report.json")
        command = [sys.executable, "-u", "-X", "utf8", RUNNER, "--report", report_path]
        variables_path = None
        if with_globals:
            variables_path = os.path.join(workdir, "variables.json")
            command += ["--globals", variables_path]
        trace_path = None
        if trace:
            trace_path = os.path.join(workdir, "trace.json")
            command += ["--trace", trace_path]
        if display_name:
            command += ["--display-name", display_name]
        command += ["--", script, *(script_args or [])]
        env = dict(os.environ, PYTHONIOENCODING="utf-8")
        completed = subprocess.run(
            command, input=stdin.encode("utf-8"), capture_output=True, cwd=workdir, env=env, timeout=30
        )
        completed.stdout = completed.stdout.decode("utf-8")
        completed.stderr = completed.stderr.decode("utf-8")

        def read_json(path: str | None) -> dict | None:
            if path is None or not os.path.exists(path):
                return None
            with open(path, encoding="utf-8") as handle:
                return json.load(handle)

        variables = read_json(variables_path)
        return RunResult(completed, read_json(report_path), variables and variables["variables"], read_json(trace_path))


class DebugRun:
    """Spawns the runner with --debug and drives its socket, like the desktop does."""

    PORT_PREFIX = "@PYDE_DEBUG "

    def __init__(self, source: str, mode: str = "nice", display_name: str | None = None):
        self.dir = tempfile.TemporaryDirectory()
        self.process = None
        self.sock = None
        try:
            script = os.path.join(self.dir.name, "main.py")
            with open(script, "w", encoding="utf-8") as handle:
                handle.write(textwrap.dedent(source))
            report = os.path.join(self.dir.name, "report.json")
            display = ["--display-name", display_name] if display_name else []
            self.process = subprocess.Popen(
                [sys.executable, "-u", "-X", "utf8", RUNNER, "--report", report, "--debug", mode, *display]
                + ["--", script],
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                cwd=self.dir.name,
                env=dict(os.environ, PYTHONIOENCODING="utf-8"),
            )
            first = (self.process.stdout.readline() or "").decode("utf-8")
            if not first.startswith(self.PORT_PREFIX):
                raise AssertionError(f"runner never announced a debug port, printed: {first!r}")
            port = int(first[len(self.PORT_PREFIX) :].strip())
            self.sock = socket.create_connection(("127.0.0.1", port), timeout=10)
            self.sock.settimeout(10)
            self.file = self.sock.makefile("r", encoding="utf-8", newline="\n")
        except BaseException:
            self.close()
            raise

    def __enter__(self) -> "DebugRun":
        return self

    def __exit__(self, *exc_info) -> None:
        self.close()

    def pause(self) -> dict:
        return json.loads(self.file.readline())

    def send(self, **command) -> None:
        self.sock.sendall((json.dumps(command) + "\n").encode("utf-8"))

    def close(self) -> None:
        """Ends the session: socket closed, process finished, output gathered."""
        if getattr(self, "_done", False):
            return
        self._done = True
        # file first: the socket fd stays open as long as the file object holds it
        if getattr(self, "file", None) is not None:
            try:
                self.file.close()
            except OSError:
                pass
        if self.sock is not None:
            try:
                self.sock.close()
            except OSError:
                pass
        self.wait()
        self.dir.cleanup()

    def wait(self, timeout: int = 30) -> None:
        """Waits for the runner to finish and gathers its output, without cleanup."""
        if self.process is None:
            return
        try:
            outs = self.process.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            self.process.kill()
            outs = self.process.communicate()
        self.stdout = outs[0].decode("utf-8")
        self.stderr = outs[1].decode("utf-8")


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

    def test_program_arguments_reach_sys_argv(self):
        result = run('import sys\nprint(sys.argv[1:])\n', script_args=["-n", "5", "quiet"])
        self.assertEqual(result.stdout, "['-n', '5', 'quiet']\n")

    def test_globals_snapshot_lists_top_level_values(self):
        result = run("count = 3\nteam = ['Ada', 'Alan']\nprint('ok')\n", with_globals=True)
        self.assertEqual(result.code, 0)
        names = [item["name"] for item in result.variables]
        self.assertEqual(
            names,
            next(
                names
                for names in [
                    ["count", "team"],
                    ["team", "count"],
                ]  # dict order is the learner's; either way both names appear
            ),
        )
        count = next(item for item in result.variables if item["name"] == "count")
        self.assertEqual((count["type"], count["repr"]), ("int", "3"))
        team = next(item for item in result.variables if item["name"] == "team")
        self.assertEqual(team["length"], 2)

    def test_globals_snapshot_also_after_a_crash(self):
        result = run("answer = 42\npritn(answer)\n", with_globals=True)
        self.assertEqual(result.code, 1)
        names = [item["name"] for item in result.variables]
        self.assertIn("answer", names)

    def test_globals_snapshot_omitted_without_the_flag(self):
        result = run("count = 3\nprint('ok')\n")
        self.assertIsNone(result.variables)


class PreviewTests(unittest.TestCase):
    def test_module_metadata_does_not_call_dynamic_attributes(self):
        result = run('''
            import atexit, traceback, types
            traceback.print_exception = lambda *args, **kwargs: None
            events = []
            module = types.ModuleType("demo")
            def missing(name):
                events.append(name)
                raise RuntimeError("do not call")
            module.__getattr__ = missing
            atexit.register(lambda: print(events))
            raise AttributeError("missing", name="missing", obj=module)
        ''', with_globals=True)
        self.assertEqual(result.stdout, "[]\n")
        self.assertEqual(result.report["type"], "AttributeError")

    def test_static_attribute_hints_keep_instance_and_class_names(self):
        result = run('''
            import traceback
            traceback.print_exception = lambda *args, **kwargs: None
            class Base:
                def __init__(self): self.score = 10
            class Student(Base):
                def __dir__(self): raise RuntimeError("do not call")
                @property
                def __dict__(self): raise RuntimeError("do not call")
            class Record:
                score = 10
            Student().socre
        ''')
        self.assertEqual(result.report["details"]["suggestion"], "score")
        result = run('''
            class Record:
                score = 10
            Record.socre
        ''')
        self.assertEqual(result.report["details"]["suggestion"], "score")
        result = run('''
            class Student:
                def __init__(self): self.score = 10
            Student().socre
        ''')
        self.assertEqual(result.report["details"]["suggestion"], "score")

    def test_previews_do_not_run_learner_methods(self):
        source = '''
            import atexit
            events = []
            class Meta(type):
                def __getattribute__(self, name):
                    events.append("type attribute")
                    return super().__getattribute__(name)
                @property
                def __name__(self):
                    events.append("type name")
                    return "wrong"
                def __eq__(self, other):
                    events.append("type equality")
                    return False
                def __hash__(self):
                    events.append("type hash")
                    return 1
            class Item(metaclass=Meta):
                def __dir__(self):
                    events.append("dir")
                    return ["missing"]
                def __repr__(self):
                    events.append("repr")
                    return "wrong"
                @property
                def __class__(self):
                    events.append("class")
                    return Item
                def __lt__(self, other):
                    events.append("sort")
                    return False
            class Items(list):
                def __len__(self):
                    events.append("length")
                    raise RuntimeError("cannot inspect length")
                def __iter__(self):
                    events.append("iteration")
                    return super().__iter__()
            class Name(str):
                def __getitem__(self, key):
                    events.append("name slice")
                    return super().__getitem__(key)
                def __str__(self):
                    events.append("name string")
                    return super().__str__()
            class Named:
                pass
            Named.__name__ = Name("Named")
            named = Named()
            item = Item()
            items = Items([item])
            nested = [item, items, {item: item}]
            events.clear()
            atexit.register(lambda: print(events))
        '''
        for crash, trace in (("", False), ("1 / 0", False), ("item.missing", False), ("", True)):
            with self.subTest(crash=crash, trace=trace):
                # Python's own traceback formatter may call __dir__ for spelling hints.
                # This case isolates the runner's facts from that standard Python behavior.
                formatting = ("import traceback\ntraceback.print_exception = lambda *args, **kwargs: None\n"
                              if crash == "item.missing" else "")
                result = run(formatting + textwrap.dedent(source) + "\n" + crash + "\n",
                             with_globals=True, trace=trace)
                self.assertEqual(result.stdout, "[]\n")
                self.assertEqual(result.code, int(bool(crash)))
                if crash:
                    self.assertEqual(result.report["type"], "ZeroDivisionError" if crash == "1 / 0" else "AttributeError")
                values = {value["name"]: value for value in result.variables}
                self.assertEqual(values["item"]["type"], "Item")
                self.assertEqual(values["item"]["repr"], "<Item object>")
                self.assertNotIn("length", values["items"])

    def test_large_previews_use_bounded_temporary_memory(self):
        spec = importlib.util.spec_from_file_location("preview_runner", RUNNER)
        runner = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(runner)
        import tracemalloc
        values = {index: index for index in range(200_000)}
        namespace = {"values": values, "text": "x" * 1_000_000,
                     "bytes": b"x" * 1_000_000, "integer": 1 << 1_000_000}
        cycle = []
        cycle.append(cycle)
        namespace["cycle"] = cycle
        class Name(str):
            def __str__(self): raise RuntimeError("do not call")
            def __getitem__(self, key): raise RuntimeError("do not call")
        class Named:
            pass
        Named.__name__ = Name("N" * 1_000_000)
        namespace["named"] = Named()
        namespace.update((f"_hidden_{index}", index) for index in range(100_000))
        tracemalloc.start()
        try:
            preview = runner.snapshot(namespace, is_module=True)
            peak = tracemalloc.get_traced_memory()[1]
        finally:
            tracemalloc.stop()
        self.assertLess(peak, 512 * 1024)
        self.assertTrue(all(len(value["repr"]) <= runner.MAX_REPR for value in preview))
        self.assertEqual(preview[0]["length"], 200_000)
        self.assertEqual(len(preview[0]["keys"]), runner.MAX_KEYS)

    def test_report_builder_failure_keeps_required_fields(self):
        spec = importlib.util.spec_from_file_location("fallback_runner", RUNNER)
        runner = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(runner)
        def broken_builder():
            raise RuntimeError("cannot build report")
        with tempfile.TemporaryDirectory() as workdir:
            path = os.path.join(workdir, "report.json")
            runner.write_report(path, broken_builder)
            with open(path, encoding="utf-8") as handle:
                report = json.load(handle)
        self.assertEqual(report["kind"], "internal")
        self.assertEqual(report["type"], "ReportError")
        self.assertEqual(report["frames"], [])
        self.assertEqual(report["values"], [])
        self.assertEqual(report["details"], {})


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

    def test_inspection_does_not_hide_the_original_error(self):
        result = run(
            """\
            class BrokenList(list):
                def __len__(self):
                    raise RuntimeError("cannot inspect length")
            items = BrokenList()
            1 / 0
            """
        )
        self.assertEqual(result.code, 1)
        self.assertIn("ZeroDivisionError", result.stderr)
        report = result.report
        self.assertEqual(report["type"], "ZeroDivisionError")
        items = next(value for value in report["locals"] if value["name"] == "items")
        self.assertEqual(items["repr"], "<BrokenList object>")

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

    def test_crash_in_a_background_thread_is_reported(self):
        result = run(
            """\
            import threading
            def work():
                items = [1]
                print(items[3])
            worker = threading.Thread(target=work, name="worker")
            worker.start()
            worker.join()
            print("main done")
            """
        )
        self.assertEqual(result.code, 0)  # the main program still finished
        self.assertIn("main done", result.stdout)
        self.assertIn("Exception in thread worker", result.stderr)
        self.assertEqual((result.report["type"], result.report["line"]), ("IndexError", 4))
        self.assertEqual(result.report["details"]["thread"], "worker")

    def test_sys_exit_in_a_thread_is_not_an_error(self):
        result = run("import sys, threading\nthreading.Thread(target=sys.exit).start()\n")
        self.assertIsNone(result.report)
        self.assertEqual(result.stderr, "")


class DebugTests(unittest.TestCase):
    """The stepping debugger behind the Run menu's Debug items.

    Commands mean: over = the next line, into = enter what this line calls,
    out = finish the current function, resume = run to the end.
    """

    def drive(self, source: str, actions: list[str], mode: str = "nice") -> tuple[list[dict], DebugRun]:
        session = DebugRun(source, mode)
        self.addCleanup(session.close)
        pauses = []
        for action in actions:
            pause = session.pause()
            pauses.append({"line": pause["line"], "payload": pause})
            session.send(action=action)
        return pauses, session

    def test_steps_to_every_module_line(self):
        pauses, session = self.drive("a = 1\nb = 2\nprint(a + b)\n", ["over", "over", "over"])
        self.assertEqual([p["line"] for p in pauses], [1, 2, 3])
        session.close()
        self.assertEqual(session.process.returncode, 0, msg=session.stderr)

    def test_into_enters_the_function(self):
        session = DebugRun("def double(n):\n    return n * 2\n\ntotal = double(2)\nprint(total)\n")
        self.addCleanup(session.close)
        self.assertEqual(session.pause()["line"], 1)
        session.send(action="into")
        self.assertEqual(session.pause()["line"], 4)
        session.send(action="into")
        inner = session.pause()
        self.assertEqual(inner["line"], 2)
        self.assertEqual(inner["frames"][0]["function"], "double")
        session.send(action="out")
        self.assertEqual(session.pause()["line"], 5)
        session.close()
        self.assertEqual(session.process.returncode, 0)
        self.assertIn("4", session.stdout)

    def test_fast_mode_never_pauses_inside_functions(self):
        source = "def double(n):\n    return n * 2\n\ntotal = double(2)\nprint(total)\n"
        pauses, session = self.drive(source, ["over", "over", "over"], mode="fast")
        self.assertEqual([p["line"] for p in pauses], [1, 4, 5])
        session.close()
        self.assertEqual(session.process.returncode, 0)

    def test_pause_reports_layout_and_values(self):
        session = DebugRun("x = 1\ny = x + 1\nprint(y)\n")
        self.addCleanup(session.close)
        first = session.pause()
        names = [v["name"] for v in first["locals"]]
        self.assertEqual([first["line"], names], [1, []])
        self.assertEqual(first["values"], [])
        self.assertEqual(first["frames"][0]["function"], "<module>")
        self.assertTrue(first["frames"][0]["isUser"])
        session.send(action="over")
        second = session.pause()
        self.assertEqual(second["line"], 2)
        x = next(v for v in second["locals"] if v["name"] == "x")
        self.assertEqual((x["type"], x["repr"]), ("int", "1"))
        self.assertNotIn("y", [v["name"] for v in second["locals"]])
        self.assertEqual({v["name"] for v in second["values"]}, {"x"})

    def test_crash_while_debugging_still_writes_the_report(self):
        session = DebugRun("answer = 42\npritn\n")
        self.addCleanup(session.close)
        self.assertEqual(session.pause()["line"], 1)
        session.send(action="resume")
        session.wait()
        self.assertEqual(session.process.returncode, 1, msg=session.stderr)
        with open(os.path.join(session.dir.name, "report.json"), encoding="utf-8") as handle:
            report = json.load(handle)
        self.assertEqual(report["type"], "NameError")


    def run_to(self, mode: str, display_name: str | None, target: int) -> None:
        source = "def double(n):\n    return n * 2\n\na = 1\nb = double(a)\nprint(b)\n"
        session = DebugRun(source, mode, display_name)
        self.addCleanup(session.close)
        self.assertEqual(session.pause()["line"], 1)
        session.send(action="run_to", line=target)
        self.assertEqual(session.pause()["line"], target)
        session.send(action="resume")
        session.wait()
        self.assertEqual(session.process.returncode, 0, msg=session.stderr)
        self.assertIn("2", session.stdout)

    def test_run_to_cursor_in_a_saved_file(self):
        self.run_to("nice", None, 5)

    def test_run_to_cursor_in_unsaved_code(self):
        # Unsaved code runs under a bare display name such as "untitled.py".
        self.run_to("nice", "untitled.py", 5)

    def test_run_to_cursor_inside_a_function_in_fast_mode(self):
        self.run_to("fast", None, 2)

    def test_debugger_frames_stay_out_of_tracebacks_and_the_stack(self):
        session = DebugRun("def f():\n    return 1 / 0\n\nf()\n", display_name="untitled.py")
        self.addCleanup(session.close)
        first = session.pause()
        self.assertEqual([frame["function"] for frame in first["frames"]], ["<module>"])
        session.send(action="resume")
        session.wait()
        self.assertEqual(session.process.returncode, 1)
        self.assertNotIn("bdb.py", session.stderr)
        self.assertIn('File "untitled.py", line 4', session.stderr)

    def test_pause_spells_out_expression_steps(self):
        session = DebugRun("price = 3\ntotal = 10 + price * 2\n")
        self.addCleanup(session.close)
        session.pause()
        session.send(action="over")
        steps = session.pause()["steps"]
        self.assertEqual(steps, ["total = 10 + price * 2", "total = 10 + 3 * 2", "total = 10 + 6", "total = 16"])

    def test_expression_preview_does_not_call_properties_or_overloaded_operators(self):
        source = textwrap.dedent("""\
            events = []
            class Item(int):
                @property
                def value(self):
                    events.append('property')
                    return 1
                def __add__(self, other):
                    events.append('add')
                    return 2
                def __getitem__(self, key):
                    events.append('index')
                    return 3
                def __bool__(self):
                    events.append('bool')
                    return True
            item = Item(3)
            a = item.value
            b = item + 1
            c = item[0]
            d = not item
            print(events)
            """)
        with DebugRun(source) as session:
            session.pause()
            for statement in ('a = item.value', 'b = item + 1', 'c = item[0]', 'd = not item'):
                line = source.splitlines().index(statement) + 1
                session.send(action="run_to", line=line)
                self.assertEqual(session.pause()["line"], line)
            session.send(action="resume")
            session.wait()
            self.assertEqual(session.process.returncode, 0, msg=session.stderr)
            self.assertEqual(session.stdout.strip(), "['property', 'add', 'index', 'bool']")

    def test_expression_preview_does_not_compare_custom_metaclasses(self):
        source = textwrap.dedent("""\
            events = []
            class Meta(type):
                def __eq__(cls, other):
                    events.append('compare')
                    return True
            class Item(metaclass=Meta):
                def __add__(self, other):
                    events.append('add')
                    return 3
            item = Item()
            answer = item + 1
            print(events)
            """)
        with DebugRun(source) as session:
            session.pause()
            session.send(action="run_to", line=source.splitlines().index("answer = item + 1") + 1)
            session.pause()
            session.send(action="resume")
            session.wait()
            self.assertEqual(session.process.returncode, 0, msg=session.stderr)
            self.assertEqual(session.stdout.strip(), "['add']")


class BdbDebugTests(DebugTests):
    """The same stepping rules with the bdb debugger Python 3.10/3.11 use."""

    def setUp(self):
        os.environ["PYDE_BDB"] = "1"
        self.addCleanup(os.environ.pop, "PYDE_BDB", None)


class ToolTests(unittest.TestCase):
    """Editor helpers: `--tool` answers one JSON request without running learner code."""

    def ask(self, request: dict):
        done = subprocess.run(
            [sys.executable, "-I", RUNNER, "--tool"],
            input=json.dumps(request),
            capture_output=True,
            text=True,
            encoding="utf-8",
            timeout=30,
        )
        return json.loads(done.stdout)

    def test_syntax_error_is_one_problem(self):
        (problem,) = self.ask({"kind": "lint", "code": "if x\n    pass\n"})
        self.assertEqual((problem["kind"], problem["line"]), ("syntax", 1))

    def test_undefined_names_but_not_defined_ones(self):
        code = "import math\ndef f(a):\n    return a + b\nfor i in range(3):\n    print(i, math.pi, totl)\ntotal = 1\n"
        problems = self.ask({"kind": "lint", "code": code})
        self.assertEqual([(p["name"], p["line"]) for p in problems], [("b", 3), ("totl", 5)])
        self.assertEqual(problems[1]["suggestion"], "total")

    def test_star_import_turns_the_name_check_off(self):
        self.assertEqual(self.ask({"kind": "lint", "code": "from math import *\nprint(pi)\n"}), [])

    def test_lint_never_runs_the_code(self):
        self.assertEqual(self.ask({"kind": "lint", "code": "open('x', 'w')\n"}), [])
        self.assertFalse(os.path.exists("x"))

    def test_members_only_for_the_standard_library(self):
        self.assertIn("sqrt", self.ask({"kind": "members", "module": "math"}))
        self.assertEqual(self.ask({"kind": "members", "module": "not_a_module_xyz"}), [])


class StartupTests(unittest.TestCase):
    def test_wait_mode_takes_its_arguments_from_the_first_line(self):
        with tempfile.TemporaryDirectory() as workdir:
            script = os.path.join(workdir, "main.py")
            with open(script, "w", encoding="utf-8") as handle:
                handle.write("import os, sys\nprint(sys.argv[1:], os.path.basename(os.getcwd()) == os.path.basename(%r))\nprint(input())\n" % workdir)
            request = {"cwd": workdir, "argv": ["--report", os.path.join(workdir, "r.json"), "--", script, "a"]}
            done = subprocess.run(
                [sys.executable, "-u", "-X", "utf8", RUNNER, "--wait"],
                input=json.dumps(request) + "\nhello\n",
                capture_output=True,
                text=True,
                encoding="utf-8",
                timeout=30,
            )
        self.assertEqual(done.stdout.splitlines(), ["['a'] True", "hello"], msg=done.stderr)

    def test_repl_keeps_the_programs_names(self):
        with tempfile.TemporaryDirectory() as workdir:
            script = os.path.join(workdir, "main.py")
            with open(script, "w", encoding="utf-8") as handle:
                handle.write("x = 20\n")
            done = subprocess.run(
                [sys.executable, "-u", "-X", "utf8", RUNNER, "--report", os.path.join(workdir, "r.json"), "--repl", "--", script],
                input="print(x + 1)\n1/0\nprint('still here')\n",
                capture_output=True,
                text=True,
                encoding="utf-8",
                timeout=30,
            )
        self.assertIn("21", done.stdout)
        self.assertIn("still here", done.stdout)
        self.assertIn("ZeroDivisionError", done.stderr)
        self.assertEqual(done.returncode, 0)


class TraceTests(unittest.TestCase):
    def test_assignment_after_a_call_uses_the_callers_completed_values(self):
        result = run("def f(x):\n    return x + 1\nx = 1\nx = f(99)\nprint(x)\n", trace=True)
        assignment = next(record for record in result.trace["lines"] if record["line"] == 4)
        self.assertEqual({v["name"]: v["repr"] for v in assignment["values"]}, {"x": "100"})

    def test_recursive_calls_keep_each_frames_pending_assignment(self):
        result = run(
            "def f(x):\n    if x == 0:\n        return 0\n    x = f(x - 1) + 1\n    return x\nresult = f(2)\n",
            trace=True,
        )
        assignments = [record for record in result.trace["lines"] if record["line"] == 4]
        self.assertEqual([record["values"][0]["repr"] for record in assignments], ["1", "2"])
        final = next(record for record in result.trace["lines"] if record["line"] == 6)
        self.assertEqual(final["values"][0]["repr"], "2")

    def test_records_names_and_values_of_executed_lines(self):
        result = run("x = 1\ny = x + 1\nprint(y)\n", trace=True)
        records = result.trace["lines"]
        self.assertEqual([r["line"] for r in records], [1, 2, 3])
        by_line = {r["line"]: {v["name"]: v["repr"] for v in r["values"]} for r in records}
        self.assertEqual(by_line[1], {"x": "1"})
        self.assertEqual(by_line[2], {"x": "1", "y": "2"})
        self.assertEqual(by_line[3], {"y": "2"})

    def test_no_trace_file_without_the_flag(self):
        result = run("x = 1\n")
        self.assertIsNone(result.trace)

    def test_skipped_marker_when_records_run_out(self):
        source = "".join(f"x = {i}\n" for i in range(700))
        result = run(source, trace=True)
        self.assertEqual(len(result.trace["lines"]), 500)
        self.assertTrue(result.trace["skipped"])

    def test_exhausted_trace_disables_callbacks_in_module_and_function(self):
        assignments = "".join(f"x = {i}\n" for i in range(700))
        for body in (assignments, "def work():\n" + textwrap.indent(assignments, "    ") + "work()\n"):
            with self.subTest(body=body[:20]):
                result = run("import sys\n" + body + "print(sys.gettrace() is None)\n", trace=True)
                self.assertEqual(result.stdout, "True\n")
                self.assertEqual(len(result.trace["lines"]), 500)
                self.assertTrue(result.trace["skipped"])

    def test_short_trace_is_removed_before_process_exit(self):
        result = run("import sys, atexit\nx = 1\natexit.register(lambda: print(sys.gettrace() is None))\n",
                     trace=True)
        self.assertEqual(result.stdout, "True\n")

    def test_trace_limit_also_disables_callbacks_while_unwinding(self):
        result = run("import sys\ndef work(n): return work(n - 1) if n else 0\nwork(800)\n"
                     "print(sys.gettrace() is None)\n", trace=True)
        self.assertEqual(result.stdout, "True\n")
        self.assertEqual(len(result.trace["lines"]), 500)
        self.assertTrue(result.trace["skipped"])


if __name__ == "__main__":
    unittest.main()
