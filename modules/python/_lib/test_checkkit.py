"""Tests for checkkit's list swaps and has_node. Standard library only.

Run from the repo root:  python3 -I -m unittest discover -s modules/python/_lib -p 'test_*.py'
(tests/checkkit_lists.rs runs it as part of `cargo test`.)
"""

import ast
import contextlib
import io
import json
import os
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import checkkit  # noqa: E402


def write(source):
    f = tempfile.NamedTemporaryFile("w", suffix=".py", delete=False, encoding="utf-8")
    f.write(source)
    f.close()
    return f.name


def stopped(fn, *args):
    """Run fn; return the fail lines a _stop printed (or None if it didn't stop)."""
    out = io.StringIO()
    try:
        with contextlib.redirect_stdout(out):
            fn(*args)
    except SystemExit:
        return [json.loads(line)["fail"] for line in out.getvalue().splitlines()]
    return None


class Swaps(unittest.TestCase):
    def setUp(self):
        self.paths = []

    def tearDown(self):
        for p in self.paths:
            os.unlink(p)

    def file(self, source):
        p = write(source)
        self.paths.append(p)
        return p

    def test_scalar_unchanged(self):
        p = self.file("age = 15\nprint(age + 1)\n")
        self.assertEqual(checkkit.run_with(p, {"age": 20}), "21\n")
        q = self.file("age = 15\n")
        self.assertEqual(checkkit.load_with(q, {"age": "x"}).age, "x")
        self.assertIs(checkkit.load_with(q, {"age": True}).age, True)
        self.assertIsNone(checkkit.load_with(q, {"age": None}).age)
        self.assertEqual(checkkit.load_with(q, {"age": 2.5}).age, 2.5)

    def test_flat_list(self):
        p = self.file("prices = [1, 2]\ntotal = sum(prices)\n")
        m = checkkit.load_with(p, {"prices": [5, 6, 7]})
        self.assertEqual(m.prices, [5, 6, 7])
        self.assertEqual(m.total, 18)

    def test_nested_list(self):
        p = self.file("grid = []\nn = len(grid[0])\n")
        m = checkkit.load_with(p, {"grid": [[1, 2, 3], ["a", None, 2.5, True]]})
        self.assertEqual(m.grid, [[1, 2, 3], ["a", None, 2.5, True]])
        self.assertEqual(m.n, 3)

    def test_empty_list(self):
        p = self.file("prices = [1]\ntotal = sum(prices)\n")
        m = checkkit.load_with(p, {"prices": []})
        self.assertEqual((m.prices, m.total), ([], 0))

    def test_tuple(self):
        p = self.file("point = (0, 0)\nx, y = point\n")
        m = checkkit.load_with(p, {"point": (3, 4)})
        self.assertEqual(m.point, (3, 4))
        self.assertIsInstance(m.point, tuple)
        self.assertEqual((m.x, m.y), (3, 4))
        q = self.file("point = (1, 2)\n")
        self.assertEqual(checkkit.load_with(q, {"point": ()}).point, ())

    def test_one_tuple_keeps_its_type(self):
        p = self.file("t = (0, 0)\n")
        self.assertEqual(checkkit.load_with(p, {"t": (1,)}).t, (1,))

    def test_dict(self):
        p = self.file("stock = {}\nitems = len(stock)\n")
        m = checkkit.load_with(p, {"stock": {"apple": 3, "pear": [1, 2]}})
        self.assertEqual(m.stock, {"apple": 3, "pear": [1, 2]})
        self.assertEqual(m.items, 2)

    def test_run_with_list(self):
        p = self.file("prices = [1]\nfor p in prices:\n    print(p * 2)\n")
        self.assertEqual(checkkit.run_with(p, {"prices": [1, 2, 3]}), "2\n4\n6\n")

    def test_swapped_list_is_fresh_each_time(self):
        p = self.file("prices = [1]\nprices.append(99)\n")
        want = [1, 2]
        self.assertEqual(checkkit.load_with(p, {"prices": want}).prices, [1, 2, 99])
        self.assertEqual(want, [1, 2])
        self.assertEqual(checkkit.load_with(p, {"prices": want}).prices, [1, 2, 99])

    def test_label_shows_the_list(self):
        p = self.file("prices = [1]\nraise ValueError('boom')\n")
        got = stopped(checkkit.load_with, p, {"prices": [1, 2]})
        self.assertEqual(len(got), 1)
        self.assertTrue(got[0].startswith("with prices = [1, 2], main.py stopped with an error"), got)

    def test_missing_scalar_line_message_unchanged(self):
        p = self.file("other = 1\n")
        self.assertEqual(
            stopped(checkkit.load_with, p, {"age": 18}),
            ["main.py should set age near the top, as the starter did — put that line back"],
        )

    def test_missing_line_says_list_tuple_dict(self):
        p = self.file("other = 1\n")
        for value, word in (([1], "list"), ((1, 2), "tuple"), ({"a": 1}, "dict")):
            self.assertEqual(
                stopped(checkkit.load_with, p, {"xs": value}),
                [f"main.py should set the {word} xs near the top, as the starter did — put that line back"],
            )

    def test_not_swappable_value_is_a_clear_error(self):
        p = self.file("xs = [1]\n")
        with self.assertRaises(TypeError):
            checkkit.load_with(p, {"xs": [object()]})
        with self.assertRaises(TypeError):
            checkkit.load_with(p, {"xs": {1, 2}})

    def test_only_first_assignment_swapped(self):
        p = self.file("xs = [1]\nxs = xs + [2]\n")
        self.assertEqual(checkkit.load_with(p, {"xs": [7]}).xs, [7, 2])


class HasNode(unittest.TestCase):
    def check(self, source, name):
        p = write(source)
        try:
            return checkkit.has_node(p, name)
        finally:
            os.unlink(p)

    def test_for(self):
        self.assertTrue(self.check("for x in [1]:\n    pass\n", "For"))
        self.assertFalse(self.check("x = sum([1])\n", "For"))

    def test_nested_in_function_and_if(self):
        self.assertTrue(self.check("def f():\n    if True:\n        for x in []:\n            pass\n", "For"))

    def test_comprehension_is_not_a_for_loop(self):
        self.assertFalse(self.check("x = [i for i in range(3)]\n", "For"))

    def test_while_break_continue(self):
        src = "while True:\n    if 1:\n        continue\n    break\n"
        self.assertTrue(self.check(src, "While"))
        self.assertTrue(self.check(src, "Break"))
        self.assertTrue(self.check(src, "Continue"))
        self.assertFalse(self.check("for x in []:\n    pass\n", "While"))

    def test_accepts_the_class_too(self):
        import ast

        p = write("for x in []:\n    pass\n")
        try:
            self.assertTrue(checkkit.has_node(p, ast.For))
        finally:
            os.unlink(p)

    def test_unknown_name_is_an_error(self):
        with self.assertRaises(ValueError):
            self.check("x = 1\n", "Forr")


class FailClosed(unittest.TestCase):
    """has_node, prints_name and computed_names stop with a readable fail line on a
    broken file, whatever order a check calls them in."""

    def stops(self, source, want):
        p = write(source)
        try:
            for fn, args in (
                (checkkit.has_node, ("For",)),
                (checkkit.prints_name, ("x",)),
                (checkkit.computed_names, ()),
            ):
                self.assertEqual(stopped(fn, p, *args), [want], fn.__name__)
        finally:
            os.unlink(p)

    def test_syntax_error(self):
        self.stops("x = 1\nprint((x)\n", "main.py has a syntax error on line 2: '(' was never closed")

    def test_indentation_error(self):
        self.stops("for x in []:\nprint(x)\n", "main.py has a syntax error on line 2: expected an indented block after 'for' statement on line 1")

    def test_same_message_as_load_module(self):
        p = write("x = 1\nprint((x)\n")
        try:
            self.assertEqual(stopped(checkkit.has_node, p, "For"), stopped(checkkit.load_module, p))
        finally:
            os.unlink(p)

    def test_missing_file(self):
        for fn, args in ((checkkit.has_node, ("For",)), (checkkit.prints_name, ("x",)), (checkkit.computed_names, ())):
            got = stopped(fn, "/nonexistent/main.py", *args)
            self.assertEqual(got, ["couldn't find /nonexistent/main.py — has it been saved?"], fn.__name__)

    def test_good_file_unchanged(self):
        p = write("total = 1 + 2\nname = 'a'\nfor i in []:\n    pass\nprint(total)\n")
        try:
            self.assertTrue(checkkit.has_node(p, "For"))
            self.assertTrue(checkkit.prints_name(p, "total"))
            self.assertFalse(checkkit.prints_name(p, "name"))
            self.assertEqual(checkkit.computed_names(p), {"total"})
        finally:
            os.unlink(p)


class ExpectEqual(unittest.TestCase):
    CASES = [
        (7.0, 7), (8, 7), ("7", 7), (True, 1), (9.5, 29 / 3), (10, 29 / 3), ("Sam", "sam"),
        ("Hello world", "Hello, world"), (None, "x"), ([1, 2], [1, 2, 3]), (3, "3"),
    ]

    def test_no_message_shows_the_expected_value(self):
        for actual, expected in self.CASES:
            for exact in (True, False):
                msg = checkkit.expect_equal(actual, expected, "x", exact)
                if msg is None:
                    self.assertFalse(exact)  # 7.0 for 7 passes by value
                    continue
                self.assertNotIn(repr(expected), msg.replace(repr(actual), ""), (actual, expected, msg))

    def test_type_messages(self):
        self.assertEqual(checkkit.expect_equal(7.0, 7, "boxes"), "boxes should be a whole number (int), but it's 7.0 (float)")
        self.assertEqual(checkkit.expect_equal(7, 7.5, "average"), "average should be a decimal (float), but it's 7 (int)")
        self.assertEqual(checkkit.expect_equal(17, "17", "age"), "age should be text (str), but it's 17 (int)")
        self.assertEqual(checkkit.expect_equal(1, True, "ok"), "ok should be True or False (bool), but it's 1 (int)")

    def test_value_messages(self):
        self.assertEqual(checkkit.expect_equal(8, 7, "boxes"), "boxes is 8, which isn't right")
        self.assertEqual(
            checkkit.expect_equal("sam", "Sam", "name"), "name is 'sam', which isn't right — check spelling, capitals and spaces"
        )
        self.assertIsNone(checkkit.expect_equal("Sam", "Sam", "name"))
        self.assertIsNone(checkkit.expect_equal(7, 7, "boxes"))

    def test_exact_type_off_compares_numbers_by_value(self):
        self.assertIsNone(checkkit.expect_equal(7.0, 7, "total", exact_type=False))
        self.assertIsNone(checkkit.expect_equal(7, 7.0, "total", exact_type=False))
        self.assertEqual(checkkit.expect_equal(7.5, 7, "total", exact_type=False), "total is 7.5, which isn't right")
        self.assertIsNotNone(checkkit.expect_equal(True, 1, "total", exact_type=False))
        self.assertIsNotNone(checkkit.expect_equal(1, True, "flag", exact_type=False))
        self.assertIsNotNone(checkkit.expect_equal("7", 7, "total", exact_type=False))

    def test_exact_type_passes_through(self):
        class M:
            total = 6050.0

        self.assertEqual(checkkit.expect_values(M, {"total": 6050}), ["total should be a whole number (int), but it's 6050.0 (float)"])
        self.assertEqual(checkkit.expect_values(M, {"total": 6050}, exact_type=False), [])
        p = write("price = 6050.0\ntotal = price * 1\n")
        try:
            m = checkkit.load_module(p)
            self.assertEqual(checkkit.expect_computed(m, p, {"total": 6050}, exact_type=False), [])
            self.assertEqual(len(checkkit.expect_computed(m, p, {"total": 6050})), 1)
        finally:
            os.unlink(p)


class Functions(unittest.TestCase):
    SRC = (
        "def share(to_pay, friends=4):\n"
        "    print('splitting', to_pay)\n"
        "    return to_pay // friends\n"
        "\n"
        "def boom(a, b):\n"
        "    return a / b\n"
        "\n"
        "limit = 10\n"
        "print(share(100))\n"
    )

    def setUp(self):
        self.path = write(self.SRC)
        self.m = checkkit.load_module(self.path)

    def tearDown(self):
        os.unlink(self.path)

    def test_call_returns_value_and_printed(self):
        self.assertEqual(checkkit.call(self.m, "share", (100, 5)), (20, "splitting 100\n"))

    def test_call_kwargs_and_defaults(self):
        self.assertEqual(checkkit.call(self.m, "share", (100,))[0], 25)
        self.assertEqual(checkkit.call(self.m, "share", (), {"to_pay": 90, "friends": 3})[0], 30)

    def test_call_prints_are_captured_not_shown(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            checkkit.call(self.m, "share", (8,))
        self.assertEqual(out.getvalue(), "")

    def test_missing_name(self):
        self.assertEqual(
            stopped(checkkit.call, self.m, "split"),
            ["main.py has no function called split — check the spelling after def"],
        )

    def test_not_callable(self):
        self.assertEqual(stopped(checkkit.call, self.m, "limit"), ["limit is a value, not a function"])

    def test_wrong_arity(self):
        self.assertEqual(
            stopped(checkkit.call, self.m, "share", (5445, 3, 1)),
            ["share(5445, 3, 1) doesn't fit share's parameters: it takes to_pay, friends"],
        )
        self.assertEqual(
            stopped(checkkit.call, self.m, "boom", (1,)),
            ["boom(1) doesn't fit boom's parameters: it takes a, b"],
        )
        self.assertEqual(
            stopped(checkkit.call, self.m, "share", (1,), {"cost": 2}),
            ["share(1, cost=2) doesn't fit share's parameters: it takes to_pay, friends"],
        )

    def test_wrong_arity_with_no_parameters(self):
        p = write("def hello():\n    return 1\n")
        try:
            m = checkkit.load_module(p)
            self.assertEqual(
                stopped(checkkit.call, m, "hello", (3,)),
                ["hello(3) doesn't fit hello's parameters: it takes no parameters"],
            )
        finally:
            os.unlink(p)

    def test_crash_inside(self):
        self.assertEqual(
            stopped(checkkit.call, self.m, "boom", (5445, 0)),
            ["boom(5445, 0) crashed: ZeroDivisionError: division by zero"],
        )

    def test_type_error_inside_is_a_crash_not_arity(self):
        self.assertEqual(
            stopped(checkkit.call, self.m, "boom", ("a", 2)),
            ["boom('a', 2) crashed: TypeError: unsupported operand type(s) for /: 'str' and 'int'"],
        )

    def test_exit_inside(self):
        p = write("def go():\n    exit()\n")
        try:
            m = checkkit.load_module(p)
            self.assertEqual(stopped(checkkit.call, m, "go"), ["go() called exit() — remove it"])
        finally:
            os.unlink(p)

    def test_label_replaces_the_call_text(self):
        self.assertEqual(
            stopped(checkkit.call, self.m, "boom", (1, 0), None, "with 1 and 0"),
            ["with 1 and 0, boom crashed: ZeroDivisionError: division by zero"],
        )

    def test_function_params(self):
        self.assertEqual(
            checkkit.function_params(self.path, "share"), [("to_pay", checkkit.NO_DEFAULT), ("friends", 4)]
        )
        self.assertEqual(
            checkkit.function_params(self.path, "boom"), [("a", checkkit.NO_DEFAULT), ("b", checkkit.NO_DEFAULT)]
        )

    def test_function_params_missing_and_nested_not_counted(self):
        p = write("def outer(x):\n    def inner(y):\n        return y\n    return inner(x)\nclass K:\n    def meth(self):\n        pass\n")
        try:
            self.assertIsNone(checkkit.function_params(p, "inner"))
            self.assertIsNone(checkkit.function_params(p, "meth"))
            self.assertIsNone(checkkit.function_params(p, "nope"))
            self.assertEqual(checkkit.function_params(p, "outer"), [("x", checkkit.NO_DEFAULT)])
        finally:
            os.unlink(p)

    def test_function_params_keyword_only_and_non_constant_default(self):
        p = write("def f(a, /, b=-1, *, c='x', d=[1, 2], e=len(a)):\n    pass\n")
        try:
            got = checkkit.function_params(p, "f")
            self.assertEqual([n for n, _ in got], ["a", "b", "c", "d", "e"])
            self.assertEqual(got[1][1], -1)
            self.assertEqual(got[2][1], "x")
            self.assertEqual(got[3][1], [1, 2])
            self.assertIs(got[4][1], checkkit.NOT_CONSTANT)
        finally:
            os.unlink(p)

    def test_function_params_same_stop_lines_as_load_module(self):
        gone = os.path.join(tempfile.gettempdir(), "no_such_main_py.py")
        self.assertEqual(stopped(checkkit.function_params, gone, "f"), stopped(checkkit.load_module, gone))
        p = write("def f(:\n")
        try:
            self.assertEqual(stopped(checkkit.function_params, p, "f"), stopped(checkkit.load_module, p))
            self.assertEqual(stopped(checkkit.docstring_of, p, "f"), stopped(checkkit.load_module, p))
            self.assertEqual(stopped(checkkit.calls_name, p, "f"), stopped(checkkit.load_module, p))
        finally:
            os.unlink(p)

    def test_docstring_of(self):
        p = write('def a():\n    """Says hi."""\n    return 1\n\ndef b():\n    return 2\n')
        try:
            self.assertEqual(checkkit.docstring_of(p, "a"), "Says hi.")
            self.assertIsNone(checkkit.docstring_of(p, "b"))
            self.assertIsNone(checkkit.docstring_of(p, "c"))
        finally:
            os.unlink(p)

    def test_has_node_function_and_return(self):
        self.assertTrue(checkkit.has_node(self.path, "FunctionDef"))
        self.assertTrue(checkkit.has_node(self.path, "Return"))
        p = write("print(1)\n")
        try:
            self.assertFalse(checkkit.has_node(p, "FunctionDef"))
            self.assertFalse(checkkit.has_node(p, "Return"))
            self.assertTrue(checkkit.has_node(self.path, ast.FunctionDef))
        finally:
            os.unlink(p)

    def test_calls_name(self):
        self.assertTrue(checkkit.calls_name(self.path, "share"))
        self.assertFalse(checkkit.calls_name(self.path, "boom"))

    def test_calls_name_ignores_recursion_and_counts_other_defs(self):
        p = write("def f(n):\n    return f(n - 1) if n else 0\n")
        q = write("def f(n):\n    return n\n\ndef g():\n    return f(1)\n")
        r = write("def f(n):\n    return n\n\nx = [f(i) for i in range(3)]\n")
        try:
            self.assertFalse(checkkit.calls_name(p, "f"))
            self.assertTrue(checkkit.calls_name(q, "f"))
            self.assertTrue(checkkit.calls_name(r, "f"))
        finally:
            for f in (p, q, r):
                os.unlink(f)


if __name__ == "__main__":
    unittest.main()


class CallSweep(unittest.TestCase):
    """Plan 1g Task 6: call hides stderr, has no dangling ': ', lets KeyboardInterrupt through;
    calls_name counts calls in the decorators and defaults of the function's own def."""

    def module(self, source):
        p = write(source)
        self.addCleanup(os.unlink, p)
        return p, checkkit.load_module(p)

    def test_stderr_is_captured_not_shown(self):
        _, m = self.module("import sys\ndef f():\n    print('out')\n    print('err', file=sys.stderr)\n    return 1\n")
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            self.assertEqual(checkkit.call(m, "f"), (1, "out\n"))
        self.assertEqual(err.getvalue(), "")

    def test_empty_exception_message_has_no_dangling_colon(self):
        _, m = self.module("def f():\n    raise ValueError\n\ndef g():\n    raise ValueError('')\n\ndef h():\n    raise ValueError('bad')\n")
        self.assertEqual(stopped(checkkit.call, m, "f"), ["f() crashed: ValueError"])
        self.assertEqual(stopped(checkkit.call, m, "g"), ["g() crashed: ValueError"])
        self.assertEqual(stopped(checkkit.call, m, "h"), ["h() crashed: ValueError: bad"])

    def test_keyboard_interrupt_is_not_a_learner_crash(self):
        _, m = self.module("def f():\n    raise KeyboardInterrupt\n")
        with self.assertRaises(KeyboardInterrupt):
            checkkit.call(m, "f")

    def test_exit_is_still_reported(self):
        _, m = self.module("import sys\ndef f():\n    sys.exit(2)\n")
        self.assertEqual(stopped(checkkit.call, m, "f"), ["f() called exit() — remove it"])

    def test_calls_name_counts_own_decorators_and_defaults(self):
        cases = {
            "def f(n=0):\n    return n\n\ndef f(n=f()):\n    return n\n": True,
            "def f(n=0):\n    return n\n\ndef f(*, n=f()):\n    return n\n": True,
            "def f(g):\n    return g\n\n@f\ndef f(n):\n    return n\n": False,
            "def wrap(g):\n    return g\n\n@wrap(f(1))\ndef f(n):\n    return n\n": True,
            "def f(n=0):\n    return f(n - 1) if n else 0\n": False,
            "def f(n=len('ab')):\n    return n\n": False,
        }
        for source, want in cases.items():
            p, _ = write(source), None
            self.addCleanup(os.unlink, p)
            self.assertIs(checkkit.calls_name(p, "f"), want, source)


class LoadSweep(unittest.TestCase):
    """Final fix: load_module and load_with/run_with hide stderr, have no dangling ': ' and let
    KeyboardInterrupt through, as call does."""

    def path(self, source):
        p = write(source)
        self.addCleanup(os.unlink, p)
        return p

    def loaders(self, p):
        return (
            ("load_module", lambda: checkkit.load_module(p), "main.py failed when it was loaded: "),
            ("load_with", lambda: checkkit.load_with(p, {"x": 2}), "with x = 2, main.py stopped with an error: "),
            ("run_with", lambda: checkkit.run_with(p, {"x": 2}), "with x = 2, main.py stopped with an error: "),
        )

    def test_stderr_at_import_is_captured_not_shown(self):
        p = self.path("import sys\nx = 1\nprint('err', file=sys.stderr)\nprint('out')\n")
        for name, fn, _ in self.loaders(p):
            err = io.StringIO()
            with contextlib.redirect_stderr(err):
                fn()
            self.assertEqual(err.getvalue(), "", name)
        self.assertEqual(checkkit.run_with(p, {"x": 2}), "out\n")

    def test_empty_exception_message_has_no_dangling_colon(self):
        for raise_line, tail in (("raise ValueError", "ValueError"), ("raise ValueError('')", "ValueError"),
                                 ("raise ValueError('bad')", "ValueError: bad")):
            p = self.path(f"x = 1\n{raise_line}\n")
            for name, fn, start in self.loaders(p):
                self.assertEqual(stopped(fn), [start + tail], (name, raise_line))

    def test_keyboard_interrupt_propagates(self):
        p = self.path("x = 1\nraise KeyboardInterrupt\n")
        for name, fn, _ in self.loaders(p):
            with self.assertRaises(KeyboardInterrupt, msg=name):
                fn()

    def test_exit_is_still_reported(self):
        p = self.path("import sys\nx = 1\nsys.exit(3)\n")
        self.assertEqual(stopped(lambda: checkkit.load_module(p)), ["main.py called exit() while loading — remove it"])
        self.assertEqual(stopped(lambda: checkkit.load_with(p, {"x": 2})), ["with x = 2, main.py called exit() — remove it"])


class RunScript(unittest.TestCase):
    """Plan 2c Task 4: run_script runs the file in-process on WASI (the server's sandbox has
    no processes) and reads the same as a real run: the same output, and the same last line
    after "your script stopped with an error"."""

    # (source, what run_script returns, or the fail lines it stops with)
    CASES = (
        ("print('hi')\nprint('there')\n", "hi\nthere\n"),
        ("print('a')\nraise ValueError('boom')\n", ["your script stopped with an error: ValueError: boom"]),
        ("raise ValueError\n", ["your script stopped with an error: ValueError"]),
        ("import sys\nprint('ok')\nsys.exit(0)\n", "ok\n"),
        ("import sys\nsys.exit()\n", ""),
        ("import sys\nsys.exit(3)\n", ["your script stopped with an error: exit code 3"]),
        ("import sys\nsys.exit(256)\n", ""),
        ("import sys\nsys.exit('bye')\n", ["your script stopped with an error: bye"]),
        ("name = input()\n", ["your script stopped with an error: EOFError: EOF when reading a line"]),
        ("print((1)\n", ["your script stopped with an error: SyntaxError: '(' was never closed"]),
        ("import sys\nprint(sys.argv[1:], __name__)\n", "[] __main__\n"),
        ("import sys\nprint('to stderr', file=sys.stderr)\nprint('out')\n", "out\n"),
        # Fix round 1: os._exit ends only the learner's run, and loses what wasn't flushed.
        ("print('hi')\nimport os\nos._exit(0)\n", ""),
        ("print('hi', flush=True)\nimport os\nos._exit(3)\n", ["your script stopped with an error: exit code 3"]),
        ("import atexit\natexit.register(print, 'bye')\nprint('hi')\n", "hi\nbye\n"),
        # The grader and the check's folders can't be reached by import.
        ("import checkkit\n", ["your script stopped with an error: ModuleNotFoundError: No module named 'checkkit'"]),
        ("import sys\nprint('checkkit' in sys.modules)\n", "False\n"),
    )

    def path(self, source, folder=None):
        folder = folder or tempfile.mkdtemp()
        p = os.path.join(folder, "main.py")
        with open(p, "w", encoding="utf-8") as f:
            f.write(source)
        self.addCleanup(os.unlink, p)
        return p

    def result(self, p):
        stops = stopped(checkkit.run_script, p)
        if stops is not None:
            return stops
        with contextlib.redirect_stdout(io.StringIO()):
            return checkkit.run_script(p)

    def as_wasi(self):
        """Pretend to be WASI, and make any attempt at a process fail the test."""
        from unittest import mock

        def no_processes(*args, **kwargs):
            raise AssertionError("run_script started a process on WASI")

        stack = contextlib.ExitStack()
        stack.enter_context(mock.patch.object(sys, "platform", "wasi"))
        stack.enter_context(mock.patch.object(checkkit.subprocess, "run", no_processes))
        return stack

    def test_cases(self):
        for source, want in self.CASES:
            self.assertEqual(self.result(self.path(source)), want, source)

    def test_cases_in_process(self):
        for source, want in self.CASES:
            p = self.path(source)
            with self.as_wasi():
                self.assertEqual(self.result(p), want, source)

    def test_imports_a_file_next_to_it(self):
        folder = tempfile.mkdtemp()
        helper = os.path.join(folder, "helper_t4.py")
        with open(helper, "w", encoding="utf-8") as f:
            f.write("WORD = 'hello'\n")
        self.addCleanup(os.unlink, helper)
        p = self.path("import helper_t4\nprint(helper_t4.WORD)\n", folder)
        self.assertEqual(self.result(p), "hello\n")
        with self.as_wasi():
            self.assertEqual(self.result(p), "hello\n")
        self.assertNotIn("helper_t4", sys.modules)

    def test_in_process_puts_everything_back(self):
        argv, path, main = sys.argv[:], sys.path[:], sys.modules.get("__main__")
        had_colorsys = "colorsys" in sys.modules
        p = self.path("import sys, colorsys\nprint(sys.argv == [__file__])\nsys.argv.append('x')\nsys.path.append('/nowhere')\n")
        code, out, err = checkkit._run_in_process(p)
        self.assertEqual((code, out, err), (0, "True\n", ""))
        self.assertEqual(sys.argv, argv)
        self.assertEqual(sys.path, path)
        self.assertIs(sys.modules.get("__main__"), main)
        self.assertEqual("colorsys" in sys.modules, had_colorsys)

    def test_keyboard_interrupt_propagates(self):
        p = self.path("raise KeyboardInterrupt\n")
        with self.assertRaises(KeyboardInterrupt):
            checkkit._run_in_process(p)

    def test_in_process_puts_back_builtins_and_checkkit(self):
        real_print, real_report = print, checkkit.report
        p = self.path("import builtins, sys\nbuiltins.print = len\nbuiltins.extra = 1\n")
        self.assertEqual(checkkit._run_in_process(p)[0], 0)
        self.assertIs(print, real_print)
        self.assertNotIn("extra", __builtins__ if isinstance(__builtins__, dict) else vars(__builtins__))
        self.assertIs(checkkit.report, real_report)

    def test_loaders_survive_os_exit(self):
        p = self.path("x = 1\nimport os\nos._exit(0)\n")
        self.assertEqual(stopped(lambda: checkkit.load_module(p)), ["main.py called exit() while loading — remove it"])
        self.assertEqual(stopped(lambda: checkkit.run_with(p, {"x": 2})), ["with x = 2, main.py called exit() — remove it"])
        q = self.path("def f():\n    import os\n    os.abort()\n")
        m = checkkit.load_module(q)
        self.assertEqual(stopped(checkkit.call, m, "f"), ["f() called exit() — remove it"])

    def test_report_writes_what_json_would(self):
        for message in ['a "b" \\ c', "tab\there\nline", "é — 😀 \x01\x7f"]:
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                checkkit.report([message])
            self.assertEqual(out.getvalue(), json.dumps({"fail": message}) + "\n")

    @unittest.skipIf(sys.platform == "wasi", "needs a process of its own: tampering ends it")
    def test_tampering_with_the_checks_output_crashes_the_check(self):
        import subprocess
        learner = self.path("import os\nos.close(1)\nos.open(os.devnull, os.O_WRONLY)\n")
        check = (
            "import sys\nsys.path.insert(0, sys.argv[1])\nimport checkkit\n"
            "checkkit.run_with(sys.argv[2], {})\ncheckkit.report(['still here'])\n"
        )
        done = subprocess.run([sys.executable, "-I", "-c", check, os.path.dirname(checkkit.__file__), learner],
                              capture_output=True, text=True, timeout=30)
        self.assertNotEqual(done.returncode, 0)
        self.assertNotIn("still here", done.stdout)
        self.assertEqual(done.stderr.strip().splitlines()[-1],
                         "checkkit.OutputTampered: main.py closed or replaced the check's output")
