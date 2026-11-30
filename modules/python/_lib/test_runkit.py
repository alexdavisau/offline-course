"""Tests for runkit (Content Wave 5). Standard library only; each helper is run natively and as
on WASI, and the two must agree.

Run from the repo root:  python3 -I -m unittest discover -s modules/python/_lib -p 'test_*.py'
(tests/checkkit_lists.rs runs it as part of `cargo test`.)
"""

import contextlib
import io
import json
import os
import sys
import tempfile
import unittest
from unittest import mock

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import checkkit  # noqa: E402
import runkit  # noqa: E402


def stopped(fn, *args, **kwargs):
    """Run fn; return the fail lines a _stop printed (or None if it didn't stop)."""
    out = io.StringIO()
    try:
        with contextlib.redirect_stdout(out):
            fn(*args, **kwargs)
    except SystemExit:
        return [json.loads(line)["fail"] for line in out.getvalue().splitlines()]
    return None


class RunKit(unittest.TestCase):
    def path(self, source, folder=None):
        folder = folder or tempfile.mkdtemp()
        p = os.path.join(folder, "main.py")
        with open(p, "w", encoding="utf-8") as f:
            f.write(source)
        self.addCleanup(os.unlink, p)
        return p

    def as_wasi(self):
        def no_processes(*args, **kwargs):
            raise AssertionError("started a process on WASI")

        stack = contextlib.ExitStack()
        stack.enter_context(mock.patch.object(sys, "platform", "wasi"))
        stack.enter_context(mock.patch.object(checkkit.subprocess, "run", no_processes))
        stack.enter_context(mock.patch.object(runkit.subprocess, "run", no_processes))
        return stack

    def both(self, fn, *args, **kwargs):
        native = fn(*args, **kwargs)
        with self.as_wasi():
            wasi = fn(*args, **kwargs)
        self.assertEqual(native, wasi)
        return native

    def test_run_script_args(self):
        p = self.path("import sys\nprint(sys.argv[1:], __name__)\n")
        self.assertEqual(self.both(runkit.run_script, p, ["a b", 3]), "['a b', '3'] __main__\n")
        self.assertEqual(self.both(runkit.run_script, p), "[] __main__\n")

    def test_run_script_stops_on_error(self):
        p = self.path("import sys\nsys.exit('no orders file')\n")
        self.assertEqual(self.both(stopped, runkit.run_script, p, ["x"]),
                         ["your script stopped with an error: no orders file"])

    def test_run_result_keeps_exit_code_and_stderr(self):
        p = self.path("import sys\nprint('out')\nprint('bad', file=sys.stderr)\nsys.exit(2)\n")
        self.assertEqual(self.both(runkit.run_result, p, ["x"]), (2, "out\n", "bad\n"))
        self.assertEqual(self.both(runkit.run_result, p), (2, "out\n", "bad\n"))

    def test_run_result_exit_message_and_success(self):
        p = self.path("import sys\nif sys.argv[1:] == ['ok']:\n    print('fine')\nelse:\n    sys.exit('no such file')\n")
        self.assertEqual(self.both(runkit.run_result, p, ["ok"]), (0, "fine\n", ""))
        self.assertEqual(self.both(runkit.run_result, p, ["nope"]), (1, "", "no such file\n"))

    def test_run_result_exception_ends_with_its_last_line(self):
        p = self.path("print('a')\nraise ValueError('boom')\n")

        def shape(*args):
            code, out, err = runkit.run_result(p, args)
            return code, out, err.strip().splitlines()[-1]

        self.assertEqual(self.both(shape), (1, "a\n", "ValueError: boom"))
        self.assertEqual(self.both(shape, "x"), (1, "a\n", "ValueError: boom"))

    def test_uncaught_exception_shows_a_traceback_everywhere(self):
        # Checks tell a crash from a deliberate exit by "Traceback" on stderr: the sandbox must
        # write one too, with the file's own line in it and the error last.
        p = self.path("import sys\n\nn = int(sys.argv[1])\n")

        def shape(*args):
            code, out, err = runkit.run_result(p, args)
            lines = err.strip().splitlines()
            return code, lines[0], 'main.py", line 3' in err, lines[-1]

        want = (1, "Traceback (most recent call last):", True, "IndexError: list index out of range")
        self.assertEqual(self.both(shape), want)
        self.assertEqual(self.both(shape, "x")[0::3], (1, "ValueError: invalid literal for int() with base 10: 'x'"))
        self.assertEqual(self.both(shape, "x")[1], "Traceback (most recent call last):")
        # A deliberate exit is still not a traceback.
        q = self.path("import sys\nsys.exit('no')\n")
        self.assertEqual(self.both(lambda: runkit.run_result(q)), (1, "", "no\n"))

    def test_argparse_reads_the_same(self):
        p = self.path(
            "import argparse\n"
            "parser = argparse.ArgumentParser()\n"
            "parser.add_argument('people', type=int)\n"
            "print(parser.parse_args().people * 2)\n"
        )
        self.assertEqual(self.both(runkit.run_result, p, ["4"]), (0, "8\n", ""))
        code, out, err = self.both(runkit.run_result, p, ["four"])
        self.assertEqual((code, out), (2, ""))
        self.assertIn("usage: main.py", err)
        self.assertIn("invalid int value: 'four'", err)

    def test_imports_a_file_next_to_it_with_args(self):
        folder = tempfile.mkdtemp()
        helper = os.path.join(folder, "helper_w5.py")
        with open(helper, "w", encoding="utf-8") as f:
            f.write("WORD = 'hello'\n")
        self.addCleanup(os.unlink, helper)
        p = self.path("import sys, helper_w5\nprint(helper_w5.WORD, sys.argv[1])\n", folder)
        self.assertEqual(self.both(runkit.run_script, p, ["there"]), "hello there\n")
        self.assertNotIn("helper_w5", sys.modules)

    def test_unittest_main_exit_codes(self):
        p = self.path(
            "import unittest\n"
            "def add(a, b):\n    return a + b\n"
            "class T(unittest.TestCase):\n"
            "    def test_add(self):\n        self.assertEqual(add(2, 2), 4)\n"
            "if __name__ == '__main__':\n    unittest.main()\n"
        )
        with open(p, encoding="utf-8") as f:
            bad = self.path(f.read().replace("return a + b", "return a - b"))

        def shape(path):
            # unittest prints its own timing, so compare the code and the summary lines only
            code, out, err = runkit.run_result(path)
            return code, out, [x.split(" in ")[0] for x in err.splitlines() if x.startswith(("Ran ", "OK", "FAILED"))]

        self.assertEqual(self.both(shape, p), (0, "", ["Ran 1 test", "OK"]))
        self.assertEqual(self.both(shape, bad), (1, "", ["Ran 1 test", "FAILED (failures=1)"]))

    def test_call_raises(self):
        p = self.path(
            "def share(total, people):\n"
            "    if people < 1:\n"
            "        raise ValueError('people must be at least 1')\n"
            "    print('sharing')\n"
            "    return total // people\n"
            "def leave():\n    exit()\n"
            "limit = 3\n"
        )
        m = checkkit.load_module(p)
        self.assertEqual(runkit.call_raises(m, "share", (10, 2)), (5, "sharing\n", None))
        value, printed, error = runkit.call_raises(m, "share", (10, 0))
        self.assertEqual((value, printed, type(error), str(error)), (None, "", ValueError, "people must be at least 1"))
        self.assertEqual(stopped(runkit.call_raises, m, "split", (1,)),
                         ["main.py has no function called split — check the spelling after def"])
        self.assertEqual(stopped(runkit.call_raises, m, "limit"), ["limit is a value, not a function"])
        self.assertEqual(stopped(runkit.call_raises, m, "share", (1,)),
                         ["share(1) doesn't fit share's parameters: it takes total, people"])
        self.assertEqual(stopped(runkit.call_raises, m, "leave"), ["leave() called exit() — remove it"])


    def test_missing_file_stops_the_same_everywhere(self):
        gone = os.path.join(tempfile.mkdtemp(), "main.py")
        want = [f"couldn't find {gone} — has it been saved?"]
        self.assertEqual(stopped(runkit.run_result, gone, ("--people", "2")), want)
        with self.as_wasi():
            self.assertEqual(stopped(runkit.run_result, gone), want)

    def test_swap_function(self):
        p = self.path(
            "import unittest\n\n"
            "def double(n):\n    return n * 2\n\n"
            "class T(unittest.TestCase):\n"
            "    def test_double(self):\n        self.assertEqual(double(5), 10)\n\n"
            "if __name__ == '__main__':\n    unittest.main()\n"
        )
        with tempfile.TemporaryDirectory() as tmp:
            good = runkit.swap_function(p, "double", "def double(n):\n    return n + n\n", tmp)
            self.assertEqual(os.path.basename(good), "main.py")
            self.assertEqual(self.both(lambda: runkit.run_result(good)[0]), 0)
            bad = runkit.swap_function(p, "double", "def double(n):\n    return n + 2\n", tmp)
            self.assertEqual(self.both(lambda: runkit.run_result(bad)[0]), 1)
            with open(bad, encoding="utf-8") as f:
                self.assertIn("return n + 2", f.read())
        q = self.path("print(double(4))\n")
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(runkit.run_script(runkit.swap_function(q, "double", "def double(n):\n    return 2 * n\n", tmp)), "8\n")
        broken = self.path("def double(n)\n    return n\n")
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(stopped(runkit.swap_function, broken, "double", "def double(n):\n    pass\n", tmp),
                             ["main.py has a syntax error on line 1: expected ':'"])


if __name__ == "__main__":
    unittest.main()
