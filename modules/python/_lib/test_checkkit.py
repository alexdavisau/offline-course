"""Tests for checkkit's list swaps and has_node. Standard library only.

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


if __name__ == "__main__":
    unittest.main()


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
