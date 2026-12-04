"""Tests for sqlcheck. Standard library only.

Run from the repo root:  python3 -I -m unittest discover -s modules/sql/_lib -p 'test_*.py'
(tests/sqlcheck_helper.rs runs it as part of `cargo test`.)
"""

import json
import os
import subprocess
import tempfile
import time
import unittest
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import sqlcheck  # noqa: E402

SEED = (
    "CREATE TABLE t(id INTEGER, name TEXT, price REAL);"
    "INSERT INTO t VALUES (1,'bun',2.5),(2,'loaf',NULL),(3,'pie',4.0);"
)
Q = {
    "rows": [("bun", 2.5), ("pie", 4)],
    "columns": ("name", "price"),
    "sources": ("SELECT name FROM t", "SELECT price FROM t"),
    "ordered": True,
    "too_many": "drop the NULL one",
    "too_few": "keep both",
    "order": "cheapest first",
}
KEYS = "12"


def run(sql, q=Q, n="1"):
    text = f"-- Question 1\n{sql}\n\n-- Question 2\nSELECT 1;\n"
    return sqlcheck.check_question(n, q, text, SEED, "r.sql", KEYS)


class Check(unittest.TestCase):
    def test_correct_variants_pass(self):
        for sql in (
            "SELECT name, price FROM t WHERE price IS NOT NULL ORDER BY price;",
            "select price, name from t where price > 0 order by price",
            "SELECT name AS a, price AS b FROM t WHERE price IS NOT NULL ORDER BY b;;",
            "-- note\nSELECT name, price /* c */ FROM t WHERE price > 0 ORDER BY price; -- end",
            "SELECT name, price * 1.0 FROM t WHERE price > 0 ORDER BY 2;",
        ):
            self.assertIsNone(run(sql), sql)

    def test_messages(self):
        cases = {
            "": 'Question 1 has no query yet: write it under the "-- Question 1" line',
            "SELECT 1; SELECT 2;": "Question 1 should be one query, but there's more than one under it",
            "SELECT name FROM t;": "Question 1 should show 2 columns, but your query shows 1",
            "SELECT id, name FROM t;": "Question 1 should show name and price: check which columns you chose",
            "SELECT name, price FROM t;": "Question 1 returned 3 rows, expected 2: drop the NULL one",
            "SELECT name, price FROM t WHERE price > 3;": "Question 1 returned 1 row, expected 2: keep both",
            "SELECT name, price FROM t WHERE price > 0 ORDER BY price DESC;": "Question 1 has the right rows in the wrong order: cheapest first",
            "SELECT name, price FROM t WHERE price IS NULL OR id = 1;": "Question 1 shows the row (loaf, NULL), which isn't part of the answer",
            "SELECT nope FROM t;": "Question 1: your query failed: no such column: nope",
        }
        for sql, want in cases.items():
            self.assertEqual(run(sql), want, sql)

    def test_missing_marker(self):
        got = sqlcheck.check_question("2", Q, "-- Question 1\nSELECT 1;\n", SEED, "r.sql", KEYS)
        self.assertEqual(got, 'the "-- Question 2" line is missing from r.sql: put it back, with your query under it')

    def test_unordered_questions_accept_any_row_order(self):
        q = dict(Q, ordered=False)
        self.assertIsNone(run("SELECT name, price FROM t WHERE price > 0 ORDER BY price DESC;", q))

    def test_source_none_accepts_any_values(self):
        q = {
            "rows": [(3,)],
            "columns": ("a count",),
            "sources": (None,),
            "ordered": False,
            "too_many": "x",
            "too_few": "y",
        }
        self.assertIsNone(run("SELECT COUNT(*) FROM t;", q))

    def test_required_aliases_any_case(self):
        q = dict(Q, aliases=("Cost",))
        ok = "SELECT name, price AS cost FROM t WHERE price > 0 ORDER BY price;"
        self.assertIsNone(run(ok, q))
        self.assertIsNone(run(ok.replace("cost", "COST"), q))
        self.assertEqual(
            run("SELECT name, price FROM t WHERE price > 0 ORDER BY price;", q),
            "Question 1 gives the right rows, but name the column Cost with AS",
        )
        # Wrong rows are still reported before the alias is mentioned.
        msg = run("SELECT name, price FROM t;", q)
        assert msg is not None
        self.assertIn("returned 3 rows", msg)

    def test_alias_must_name_its_own_column(self):
        q = dict(Q, columns=("item", "cost"), aliases=("item", "cost"))
        right = "SELECT name AS item, price AS cost FROM t WHERE price > 0 ORDER BY price;"
        self.assertIsNone(run(right, q))
        self.assertIsNone(run("SELECT price AS COST, name AS Item FROM t WHERE price > 0 ORDER BY price;", q))
        self.assertEqual(
            run("SELECT price AS item, name AS cost FROM t WHERE price > 0 ORDER BY price;", q),
            "Question 1: the column named item holds cost's values — check which column each AS names",
        )
        # One alias on the wrong column is enough to fail.
        self.assertEqual(
            run("SELECT price AS item, name FROM t WHERE price > 0 ORDER BY price;", q),
            "Question 1: the column named item holds cost's values — check which column each AS names",
        )

    def test_question_column_names_label_their_own_column(self):
        # No aliases required, but a header that matches a question column must be that column.
        self.assertIsNone(run("SELECT price, name FROM t WHERE price > 0 ORDER BY price;"))
        self.assertEqual(
            run("SELECT price AS name, name AS price FROM t WHERE price > 0 ORDER BY price;"),
            "Question 1: the column named name holds price's values — check which column each AS names",
        )

    def test_possessive_of_a_name_ending_in_s(self):
        q = dict(Q, columns=("name", "units"), aliases=("units",))
        self.assertEqual(
            run("SELECT price AS name, name AS units FROM t WHERE price > 0 ORDER BY price;", q),
            "Question 1: the column named name holds units' values — check which column each AS names",
        )

    def test_identical_columns_take_either_name(self):
        q = {
            "rows": [(1, 1), (2, 2)],
            "columns": ("a", "b"),
            "sources": (None, None),
            "ordered": False,
            "too_many": "x",
            "too_few": "y",
            "aliases": ("a", "b"),
        }
        self.assertIsNone(run("SELECT id AS b, id AS a FROM t WHERE id < 3;", q))

    def test_aggregate_in_where_says_use_having(self):
        self.assertEqual(
            run("SELECT name, COUNT(*) FROM t WHERE COUNT(*) > 1 GROUP BY name;"),
            "Question 1: your query failed: misuse of aggregate: COUNT() — aggregates go in HAVING, not WHERE",
        )

    def test_nested_aggregate_gets_no_having_nudge(self):
        for sql in (
            "SELECT SUM(COUNT(*)) FROM t GROUP BY name;",
            "-- where does it go?\nSELECT SUM(COUNT(*)) FROM t GROUP BY name;",
        ):
            msg = run(sql)
            assert msg is not None
            self.assertIn("misuse of aggregate", msg)
            self.assertNotIn("HAVING", msg)

    def test_require_matches_query_text_without_comments(self):
        q = dict(Q, require=[(r"\bfrom\b", "your query needs a FROM")])
        self.assertEqual(run("SELECT 'bun', 2.5 UNION SELECT 'pie', 4 -- from t", q), "Question 1: your query needs a FROM")
        self.assertIsNone(run("SELECT name, price FROM t WHERE price > 0 ORDER BY price;", q))

    def test_one_column_is_singular(self):
        q = {"rows": [(3,)], "columns": ("a count",), "sources": (None,), "ordered": False, "too_many": "x", "too_few": "y"}
        self.assertEqual(run("SELECT 1, 2;", q), "Question 1 should show 1 column, but your query shows 2")
        self.assertEqual(run("SELECT name, price FROM t;", Q.copy() | {"rows": [("bun",)]}), "Question 1 should show 1 column, but your query shows 2")

    def test_forbid_rejects_matching_query_text(self):
        q = dict(Q, forbid=[(r"\bnull\b", "no NULL here")])
        self.assertEqual(run("SELECT name, price FROM t WHERE price IS NOT NULL ORDER BY price;", q), "Question 1: no NULL here")
        self.assertIsNone(run("SELECT name, price FROM t WHERE price > 0 ORDER BY price; -- null is skipped", q))

    def test_nudges_replace_wrong_rows_for_a_keyed_row(self):
        q = dict(Q, wrong_rows="generic", nudges={("loaf", "NULL"): "that row has no price", "pie": "a bare cell"})
        self.assertEqual(
            run("SELECT name, price FROM t WHERE id IN (1, 2);", q),
            "Question 1 shows the row (loaf, NULL), which isn't part of the answer: that row has no price",
        )
        # A bare string keys a one-cell row; the keyed row is named even when it isn't the first extra row.
        q1 = {"rows": [("bun",)], "columns": ("name",), "sources": (None,), "ordered": False, "too_many": "x", "too_few": "y",
              "wrong_rows": "generic", "nudges": {"pie": "a bare cell"}}
        self.assertEqual(
            run("SELECT name FROM t WHERE id IN (2, 3) LIMIT 1 OFFSET 1;", q1),
            "Question 1 shows the row (pie), which isn't part of the answer: a bare cell",
        )

    def test_unkeyed_wrong_row_keeps_wrong_rows(self):
        q = dict(Q, wrong_rows="generic", nudges={("pie", "4"): "keyed"})
        self.assertEqual(
            run("SELECT name, price FROM t WHERE price IS NULL OR id = 1;", q),
            "Question 1 shows the row (loaf, NULL), which isn't part of the answer: generic",
        )

    def test_nudges_do_not_change_a_correct_answer(self):
        q = dict(Q, nudges={("bun", "2.5"): "keyed"})
        self.assertIsNone(run("SELECT name, price FROM t WHERE price > 0 ORDER BY price;", q))


COUNT = {"rows": [(3,)], "columns": ("the count",), "sources": (None,), "ordered": False, "too_many": "x", "too_few": "y"}


def whole(sql, q=COUNT):
    return sqlcheck.check_whole(q, sql, SEED)


class WholeFile(unittest.TestCase):
    def test_pass(self):
        for sql in ("SELECT COUNT(*) FROM t;", "-- count them\nselect count(id) as n from t", "SELECT COUNT(*) FROM t;;"):
            self.assertIsNone(whole(sql), sql)

    def test_fail_messages_say_your_query(self):
        self.assertEqual(whole("SELECT 1;"), "your query shows the row (1), which isn't part of the answer")
        self.assertEqual(whole("SELECT 1, 2;"), "your query should show 1 column, but it shows 2")
        self.assertEqual(whole("SELECT id FROM t;"), "your query returned 3 rows, expected 1: x")
        self.assertEqual(whole("SELECT nope FROM t;"), "your query failed: no such column: nope")

    def test_empty_and_comment_only_files(self):
        for sql in ("", "  \n", "-- nothing yet\n/* still nothing */"):
            self.assertEqual(whole(sql), "write a query first", repr(sql))

    def test_more_than_one_statement(self):
        self.assertEqual(whole("SELECT 1; SELECT 2;"), "your query should be one query, but there's more than one")

    def test_require_and_forbid_apply(self):
        q = dict(COUNT, require=[(r"\bfrom\b", "count from the data")], forbid=[(r"\bwhere\b", "no filter needed")])
        self.assertEqual(whole("SELECT 3;", q), "your query: count from the data")
        self.assertEqual(whole("SELECT COUNT(*) FROM t WHERE id > 0;", q), "your query: no filter needed")
        self.assertIsNone(whole("SELECT COUNT(*) FROM t;", q))

    def test_nudge_keyed_on_a_text_cell(self):
        q = dict(COUNT, wrong_rows="generic", nudges={("0.5",): "that is a rate, not a count"})
        self.assertEqual(
            whole("SELECT 1.0 * COUNT(*) / 6 AS r FROM t;", q),
            "your query shows the row (0.5), which isn't part of the answer: that is a rate, not a count",
        )
        self.assertEqual(whole("SELECT 4;", q), "your query shows the row (4), which isn't part of the answer: generic")


LABELLED = {"labels": {"completeness": ("1", "count the rows that have a value"), "uniqueness": ("0.5", "divide by the total")}}
SHAPE_SEED = SEED


def goal(which, sql, q=LABELLED):
    return sqlcheck.label_goal(q, which, sql, SHAPE_SEED)


GOOD = "SELECT 'completeness', 1 UNION ALL SELECT 'uniqueness', 0.5;"


class Labels(unittest.TestCase):
    def test_right_rows_pass_in_any_order_and_numeric_form(self):
        for sql in (
            GOOD,
            "SELECT 'uniqueness', 0.50 UNION ALL SELECT 'completeness', 1.0;",
            "SELECT 'completeness' AS check_name, 2 / 2 AS score UNION ALL SELECT 'uniqueness', 1.0 / 2;",
        ):
            self.assertIsNone(goal("completeness", sql), sql)
            self.assertIsNone(goal("uniqueness", sql), sql)
            self.assertIsNone(goal("shape", sql), sql)

    def test_wrong_value_gives_the_nudge_not_the_figure(self):
        msg = goal("completeness", "SELECT 'completeness', 2 UNION ALL SELECT 'uniqueness', 0.5;")
        self.assertEqual(msg, "the completeness row should be a different number — count the rows that have a value")
        self.assertIsNone(goal("uniqueness", "SELECT 'completeness', 2 UNION ALL SELECT 'uniqueness', 0.5;"))

    def test_missing_label_and_wrong_case(self):
        want = "no row labelled 'completeness': each row's first column is its label, spelt exactly"
        self.assertEqual(goal("completeness", "SELECT 'uniqueness', 0.5;"), want)
        self.assertEqual(goal("completeness", "SELECT 'Completeness', 1;"), want)
        self.assertEqual(goal("completeness", "SELECT 'completeness ', 1;"), want)

    def test_label_twice(self):
        sql = "SELECT 'completeness', 1 UNION ALL SELECT 'completeness', 1;"
        self.assertEqual(goal("completeness", sql), "more than one row is labelled 'completeness': each label should have one row")
        self.assertEqual(goal("shape", sql + ""), "the label 'completeness' appears 2 times: each label should have one row")

    def test_one_column_cannot_hold_a_value(self):
        self.assertEqual(goal("completeness", "SELECT 'completeness';"), "your query should show 2 columns (a label and its number), but it shows 1")

    def test_shape_failures(self):
        self.assertEqual(goal("shape", "SELECT 'completeness', 1, 9;"), "your query should show 2 columns (a label and its number), but it shows 3")
        self.assertEqual(goal("shape", GOOD[:-1] + " UNION ALL SELECT 'extra', 3;"), "your query has a row labelled 'extra', which isn't one of the labels asked for")
        self.assertEqual(goal("shape", "SELECT 'completeness', 1;"), "no row labelled 'uniqueness': each row's first column is its label, spelt exactly")

    def test_shape_ignores_the_values(self):
        self.assertIsNone(goal("shape", "SELECT 'completeness', 99 UNION ALL SELECT 'uniqueness', 98;"))

    def test_shared_failures(self):
        for which in ("completeness", "shape"):
            self.assertEqual(goal(which, ""), "write a query first")
            self.assertEqual(goal(which, "SELECT 1; SELECT 2;"), "your query should be one query, but there's more than one")
            self.assertEqual(goal(which, "SELECT nope FROM t;"), "your query failed: no such column: nope")


class FixRound1(unittest.TestCase):
    def test_nudge_keys_match_integral_numbers_either_way(self):
        q = {"rows": [(3,)], "columns": ("n",), "sources": (None,), "ordered": False, "too_many": "x", "too_few": "y"}
        for key in ("85.0", "85", ("85.0",), ("85",)):
            got = whole("SELECT 85.0;", dict(q, nudges={key: "keyed"}))
            self.assertEqual(got, "your query shows the row (85), which isn't part of the answer: keyed", key)
        got = whole("SELECT 0.15;", dict(q, nudges={"0.15": "rate"}))
        self.assertEqual(got, "your query shows the row (0.15), which isn't part of the answer: rate")

    def test_labels_with_require_or_forbid_is_an_author_error(self):
        for key in ("require", "forbid"):
            with self.assertRaises(ValueError):
                goal("shape", GOOD, dict(LABELLED, **{key: [("x", "y")]}))

    def test_label_values_compare_after_normalising(self):
        q = {"labels": {"rate": ("85.0", "n")}}
        self.assertIsNone(goal("rate", "SELECT 'rate', 85;", q))
        self.assertIsNone(goal("rate", "SELECT 'rate', 85.0;", q))
        self.assertIsNotNone(goal("rate", "SELECT 'rate', 84.99;", q))
        q = {"labels": {"rate": ("0.67", "n")}}
        self.assertIsNotNone(goal("rate", "SELECT 'rate', 2.0/3;", q))


@unittest.skipIf(sys.platform == "wasi", "WASI has no subprocess")
class MainQuery(unittest.TestCase):
    """main_query end to end: goal names, the learner's file and the seed, the way a check.py calls it."""

    def goal(self, goal, text, q):
        with tempfile.TemporaryDirectory() as tmp:
            os.makedirs(os.path.join(tmp, "mod", "_data"))
            with open(os.path.join(tmp, "mod", "_data", "s.sql"), "w") as f:
                f.write(SEED)
            if text is not None:
                with open(os.path.join(tmp, "q.sql"), "w") as f:
                    f.write(text)
            script = "import sys; sys.path.insert(0, %r); import sqlcheck; sqlcheck.main_query('q.sql', 's.sql', %r)" % (
                os.path.dirname(os.path.abspath(__file__)),
                q,
            )
            env = dict(os.environ, WORK_DIR=tmp, MODULE_DIR=os.path.join(tmp, "mod"))
            r = subprocess.run([sys.executable, "-I", "-B", "-c", script, goal], env=env, capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stderr)
            return r.stdout.strip()

    def test_rows_goal(self):
        self.assertEqual(self.goal("q1", "SELECT COUNT(*) FROM t;", COUNT), "")
        fail = lambda msg: json.dumps({"fail": msg})  # noqa: E731
        self.assertEqual(self.goal("q1", "SELECT 4;", COUNT), fail("your query shows the row (4), which isn't part of the answer"))
        self.assertEqual(self.goal("q1", None, COUNT), fail("q.sql doesn't exist yet"))

    def test_label_goals(self):
        self.assertEqual(self.goal("q1:shape", GOOD, LABELLED), "")
        self.assertEqual(self.goal("q1:uniqueness", GOOD, LABELLED), "")
        self.assertIn("different number", self.goal("q1:uniqueness", "SELECT 'uniqueness', 7;", LABELLED))

    def test_unknown_goals(self):
        for goal, q in (("q2", COUNT), ("q1:nope", LABELLED), ("q1:shape", COUNT), ("q1", LABELLED), ("", COUNT)):
            self.assertIn("unknown goal", self.goal(goal, "SELECT 1;", q), goal)


class FromData(unittest.TestCase):
    """from_data: a right answer must change when the seed is thinned (SEED has 3 rows in t)."""

    def test_real_count_passes_typed_count_fails(self):
        q = dict(COUNT, from_data=True)
        self.assertIsNone(whole("SELECT COUNT(*) FROM t;", q))
        for sql in ("SELECT 3;", "SELECT 3 FROM t LIMIT 1;", 'SELECT 3 AS "from";', "SELECT MAX(3, id) FROM t WHERE id = 1;"):
            self.assertEqual(whole(sql, q), "your query: " + sqlcheck.FROM_DATA, sql)

    def test_wrong_answers_keep_their_own_messages(self):
        q = dict(COUNT, from_data=True)
        self.assertEqual(whole("SELECT 4;", q), "your query shows the row (4), which isn't part of the answer")

    def test_projects_say_the_question(self):
        q = dict(COUNT, from_data=True)
        text = "-- Question 1\nSELECT 3;\n"
        self.assertEqual(sqlcheck.check_question("1", q, text, SEED, "r.sql", "1"), "Question 1: " + sqlcheck.FROM_DATA)

    def test_each_row_with_a_chosen_thinning(self):
        q = {"rows": [("all", 3), ("priced", 2)], "columns": ("label", "n"), "sources": (None, None), "ordered": False,
             "too_many": "x", "too_few": "y", "from_data": {"thin": "id = 3", "each_row": True}}
        good = "SELECT 'all', COUNT(*) FROM t UNION ALL SELECT 'priced', COUNT(price) FROM t;"
        self.assertIsNone(whole(good, q))
        half = "SELECT 'all', COUNT(*) FROM t UNION ALL SELECT 'priced', 2;"
        self.assertEqual(whole(half, q), "your query: " + sqlcheck.FROM_DATA_ROWS)
        # The default thinning compares the whole result, so one typed row slips through:
        self.assertIsNone(whole(half, dict(q, from_data={"thin": "id = 3"})))

    def test_labels(self):
        q = dict(LABELLED, from_data=True)
        real = "SELECT 'completeness', COUNT(*) - 2 FROM t UNION ALL SELECT 'uniqueness', 0.5;"
        self.assertIsNone(goal("completeness", real, q))
        self.assertEqual(goal("uniqueness", real, q), "the uniqueness row: " + sqlcheck.FROM_DATA)
        self.assertIsNone(goal("shape", real, q))

    def test_label_goal_messages_can_be_replaced(self):
        got = sqlcheck.label_goal(LABELLED, "shape", "SELECT 1; SELECT 2;", SEED, many="Question 1: one query")
        self.assertEqual(got, "Question 1: one query")


if __name__ == "__main__":
    unittest.main()


class FinalFix(unittest.TestCase):
    def test_decimal_text_matches_the_number(self):
        q = dict(COUNT, rows=[(15,)])
        self.assertIsNone(whole("SELECT printf('%.1f', 15);", q))
        self.assertIsNone(whole("SELECT '15.00';", q))
        rate = dict(COUNT, rows=[(2.5,)])
        self.assertIsNone(whole("SELECT printf('%.1f', 2.5);", rate))

    def test_text_without_a_decimal_point_stays_text(self):
        self.assertEqual(sqlcheck.cell("0800"), "0800")
        self.assertEqual(sqlcheck.cell("2000"), "2000")
        self.assertEqual(sqlcheck.cell("abc"), "abc")
        self.assertEqual(sqlcheck.cell("1.2.3"), "1.2.3")
        self.assertEqual(sqlcheck.cell("20."), "20.")
        self.assertEqual(sqlcheck.cell("20.50"), "20.5")
        self.assertEqual(sqlcheck.cell("-3.0"), "-3")

    def test_nudge_keyed_85_fires_on_text_85_0(self):
        q = dict(COUNT, nudges={"85": "keyed"})
        self.assertEqual(
            whole("SELECT '85.0';", q), "your query shows the row (85), which isn't part of the answer: keyed"
        )

    def test_nudge_fires_in_either_column_order(self):
        q = dict(COUNT, rows=[(3, 1)], columns=("a", "b"), sources=(None, None), nudges={("4", "NULL"): "keyed"})
        for sql in ("SELECT 4, NULL;", "SELECT NULL, 4;"):
            self.assertTrue(whole(sql, q).endswith(": keyed"), sql)

    def test_number_keys_work(self):
        for key in (4, 4.0, (4,), (4, "x")):
            row = "SELECT 4, 'x';" if key == (4, "x") else "SELECT 4;"
            rows = [(3, "y")] if key == (4, "x") else [(3,)]
            q = dict(COUNT, rows=rows, columns=("a", "b")[: len(rows[0])], sources=(None,) * len(rows[0]), nudges={key: "keyed"})
            self.assertTrue(whole(row, q).endswith(": keyed"), key)


class FromDataWording(unittest.TestCase):
    """The from_data line suits the answer: numbers keep FROM_DATA, text rows say FROM_DATA_ROWS."""

    def test_number_rows_keep_the_count_wording(self):
        self.assertEqual(sqlcheck.FROM_DATA, "count from the data, don't type the numbers in")
        q = dict(COUNT, from_data=True)
        self.assertEqual(whole("SELECT 3;", q), "your query: count from the data, don't type the numbers in")
        rate = dict(COUNT, rows=[(2.5, 1)], columns=("a", "b"), sources=(None, None), from_data=True)
        self.assertEqual(whole("SELECT 2.5, 1;", rate), "your query: " + sqlcheck.FROM_DATA)

    def test_text_rows_say_query_the_data(self):
        self.assertEqual(sqlcheck.FROM_DATA_ROWS, "query the data, don't type the rows in")
        for rows, sql in (
            ([("bun",), ("pie",)], "SELECT 'bun' UNION ALL SELECT 'pie';"),
            ([("bun", 2.5)], "SELECT 'bun', 2.5;"),
            ([(1, None)], "SELECT 1, NULL;"),
            ([(9, "3000")], "SELECT 9, '3000';"),
        ):
            q = dict(COUNT, rows=rows, columns=("a", "b")[: len(rows[0])], sources=(None,) * len(rows[0]), from_data=True)
            self.assertEqual(whole(sql, q), "your query: " + sqlcheck.FROM_DATA_ROWS, sql)
        text = "-- Question 1\nSELECT 'bun';\n"
        q = dict(COUNT, rows=[("bun",)], from_data=True)
        self.assertEqual(sqlcheck.check_question("1", q, text, SEED, "r.sql", "1"), "Question 1: " + sqlcheck.FROM_DATA_ROWS)

    def test_each_row_mode_uses_the_same_rule(self):
        q = {"rows": [("all", 3), ("priced", 2)], "columns": ("label", "n"), "sources": (None, None), "ordered": False,
             "too_many": "x", "too_few": "y", "from_data": {"thin": "id = 3", "each_row": True}}
        half = "SELECT 'all', COUNT(*) FROM t UNION ALL SELECT 'priced', 2;"
        self.assertEqual(whole(half, q), "your query: " + sqlcheck.FROM_DATA_ROWS)

    def test_from_data_message_overrides(self):
        q = dict(COUNT, from_data=True, from_data_message="work it out from the table")
        self.assertEqual(whole("SELECT 3;", q), "your query: work it out from the table")
        self.assertIsNone(whole("SELECT COUNT(*) FROM t;", q))
        lq = dict(LABELLED, from_data=True, from_data_message="count it")
        real = "SELECT 'completeness', COUNT(*) - 2 FROM t UNION ALL SELECT 'uniqueness', 0.5;"
        self.assertEqual(goal("uniqueness", real, lq), "the uniqueness row: count it")

    def test_labels_keep_the_count_wording(self):
        q = dict(LABELLED, from_data=True)
        real = "SELECT 'completeness', COUNT(*) - 2 FROM t UNION ALL SELECT 'uniqueness', 0.5;"
        self.assertEqual(goal("uniqueness", real, q), "the uniqueness row: count from the data, don't type the numbers in")


class CallableTextTests(unittest.TestCase):
    """require and forbid also take a function of the query text (comments removed)."""

    def test_callable_require_and_forbid(self):
        seen = []

        def has_count(text):
            seen.append(text)
            return "count" in text.lower()

        q = dict(COUNT, require=[(has_count, "count them")])
        self.assertIsNone(whole("SELECT COUNT(*) FROM t; -- note", q))
        self.assertEqual(seen[-1].strip(), "SELECT COUNT(*) FROM t;")
        self.assertEqual(whole("SELECT 3 -- count\n;", q), "your query: count them")
        q = dict(COUNT, forbid=[(lambda text: "where" in text.lower(), "no filter")])
        self.assertEqual(whole("SELECT COUNT(*) FROM t WHERE 1;", q), "your query: no filter")
        self.assertIsNone(whole("SELECT COUNT(*) FROM t;", q))


class Scaled(unittest.TestCase):
    """scaled: a right answer is run again on the seed with a change applied, and its key column
    must keep the same values. A threshold worked out from the data moves with it; a typed one
    doesn't. SEED's prices are 2.5, NULL and 4.0 (average 3.25): only pie is above average."""

    SCALE = {"change": "UPDATE t SET price = price * 10", "column": 0, "message": "work the average out"}
    ABOVE = {"rows": [("pie",)], "columns": ("name",), "sources": ("SELECT name FROM t",), "ordered": False,
             "too_many": "too many", "too_few": "too few", "scaled": SCALE}

    def test_worked_out_thresholds_pass(self):
        for sql in (
            "SELECT name FROM t WHERE price > (SELECT AVG(price) FROM t);",
            "SELECT name FROM t WHERE price > (SELECT AVG(price) FROM t) AND id > 0;",
            "SELECT name FROM t WHERE price > (SELECT AVG(price) FROM t) AND name <> '';",
            "WITH a AS (SELECT AVG(price) AS v FROM t) SELECT name FROM t, a WHERE price > a.v;",
            "SELECT name FROM t GROUP BY name HAVING COUNT(*) > 0 AND MAX(price) > (SELECT AVG(price) FROM t);",
        ):
            self.assertIsNone(whole(sql, self.ABOVE), sql)

    def test_typed_thresholds_fail_with_the_message(self):
        for sql in (
            "SELECT name FROM t WHERE price > 3.25;",
            "SELECT name FROM t WHERE price > (3.25);",
            "SELECT name FROM t WHERE 3 < price;",
            "SELECT name FROM t WHERE price BETWEEN 3.3 AND 99;",
            "SELECT name FROM t WHERE price > (SELECT 3.25);",
        ):
            self.assertEqual(whole(sql, self.ABOVE), "your query: work the average out", sql)

    def test_wrong_rows_keep_their_own_messages(self):
        self.assertEqual(whole("SELECT name FROM t WHERE price > 1;", self.ABOVE), "your query returned 2 rows, expected 1: too many")

    def test_column_is_the_questions_column_in_any_order(self):
        # The price column changes on the scaled data; only the name column (0) is compared,
        # wherever the learner puts it.
        q = dict(self.ABOVE, rows=[("pie", 4.0)], columns=("name", "price"),
                 sources=("SELECT name FROM t", "SELECT price FROM t"))
        for sql in ("SELECT name, price FROM t WHERE price > (SELECT AVG(price) FROM t);",
                    "SELECT price, name FROM t WHERE price > (SELECT AVG(price) FROM t);"):
            self.assertIsNone(whole(sql, q), sql)
        self.assertEqual(whole("SELECT price, name FROM t WHERE price > 3.25;", q), "your query: work the average out")

    def test_projects_say_the_question(self):
        text = "-- Question 1\nSELECT name FROM t WHERE price > 3.25;\n"
        self.assertEqual(sqlcheck.check_question("1", self.ABOVE, text, SEED, "r.sql", "1"), "Question 1: work the average out")

    def test_labels_with_scaled_is_an_author_error(self):
        with self.assertRaises(ValueError):
            goal("shape", GOOD, dict(LABELLED, scaled=self.SCALE))


class TypedCells(unittest.TestCase):
    """R4: NULL, the text 'NULL' and blobs are told apart; numbers and text keep their rules."""

    PAIR = {"rows": [("loaf", None)], "columns": ("name", "price"), "sources": (None, None), "ordered": False,
            "too_many": "x", "too_few": "y", "wrong_rows": "generic"}

    def test_text_null_is_not_sql_null(self):
        self.assertEqual(sqlcheck.cell(None), "NULL")
        self.assertEqual(sqlcheck.cell("NULL"), "'NULL'")
        self.assertEqual(sqlcheck.cell("null"), "null")
        self.assertIsNone(whole("SELECT name, price FROM t WHERE price IS NULL;", self.PAIR))
        self.assertTrue(whole("SELECT name, COALESCE(price, 'NULL') FROM t WHERE price IS NULL;", self.PAIR))
        # A text 'NULL' expected as None never passes, and an expected text 'NULL' isn't a NULL.
        text = dict(self.PAIR, rows=[("loaf", "NULL")])
        self.assertIsNone(whole("SELECT name, COALESCE(price, 'NULL') FROM t WHERE price IS NULL;", text))
        self.assertTrue(whole("SELECT name, price FROM t WHERE price IS NULL;", text))
        # A nudges key "NULL" still means a NULL, in any column order.
        q = dict(COUNT, rows=[(3, 1)], columns=("a", "b"), sources=(None, None), nudges={("4", "NULL"): "keyed"})
        self.assertTrue(whole("SELECT NULL, 4;", q).endswith(": keyed"))
        # The wrong row is still keyed when it spells its NULL as text (review fix round 1).
        self.assertTrue(whole("SELECT 'NULL', 4;", q).endswith(": keyed"))

    def test_blob_is_compared_by_bytes(self):
        self.assertEqual(sqlcheck.cell(b"\x01\xff"), "x'01ff'")
        self.assertEqual(sqlcheck.cell(bytearray(b"\x01")), "x'01'")
        self.assertEqual(sqlcheck.cell(memoryview(b"")), "x''")
        q = dict(COUNT, rows=[(b"\x01",)])
        self.assertIsNone(whole("SELECT x'01';", q))
        self.assertEqual(whole("SELECT x'02';", q), "your query shows the row (x'02'), which isn't part of the answer")
        self.assertTrue(whole("SELECT '<blob>';", q))

    def test_text_digits_still_match_numbers(self):
        for sql in ("SELECT '20';", "SELECT 20;", "SELECT 20.0;", "SELECT '20.0';"):
            self.assertIsNone(whole(sql, dict(COUNT, rows=[(20,)])), sql)
        self.assertIsNone(whole("SELECT 20;", dict(COUNT, rows=[("20",)])))
        self.assertTrue(whole("SELECT '0800';", dict(COUNT, rows=[(800,)])))
        self.assertIsNone(whole("SELECT '0800';", dict(COUNT, rows=[("0800",)])))

    def test_text_null_nudge(self):
        self.assertEqual(
            sqlcheck.TEXT_NULL,
            "that's the text 'NULL', not a missing value: leave a missing value as NULL (no COALESCE or IFNULL to 'NULL')",
        )
        self.assertEqual(
            whole("SELECT name, COALESCE(price, 'NULL') FROM t WHERE price IS NULL;", self.PAIR),
            "your query shows the row (loaf, 'NULL'), which isn't part of the answer: " + sqlcheck.TEXT_NULL,
        )
        # Without a NULL in the answer, wrong_rows stays.
        text = dict(self.PAIR, rows=[("loaf", 0)])
        self.assertEqual(
            whole("SELECT name, COALESCE(price, 'NULL') FROM t WHERE price IS NULL;", text),
            "your query shows the row (loaf, 'NULL'), which isn't part of the answer: generic",
        )
        # A keyed nudge still comes first.
        keyed = dict(self.PAIR, nudges={("loaf", "x"): "keyed"})
        self.assertEqual(
            whole("SELECT name, 'x' FROM t WHERE price IS NULL;", keyed),
            "your query shows the row (loaf, x), which isn't part of the answer: keyed",
        )


class TypedCellsFix1(unittest.TestCase):
    """Review fix round 1: a restricted source column, and tags text can't fake."""

    NULLABLE = {"rows": [("loaf", None)], "columns": ("name", "price"),
                "sources": ("SELECT name FROM t", "SELECT price FROM t"), "ordered": False,
                "too_many": "x", "too_few": "y", "wrong_rows": "generic"}

    def test_text_null_in_a_restricted_source_reaches_the_nudge(self):
        self.assertIsNone(whole("SELECT name, price FROM t WHERE price IS NULL;", self.NULLABLE))
        self.assertEqual(
            whole("SELECT name, COALESCE(price, 'NULL') FROM t WHERE price IS NULL;", self.NULLABLE),
            "your query shows the row (loaf, 'NULL'), which isn't part of the answer: " + sqlcheck.TEXT_NULL,
        )
        # Other text in that column is still the wrong column.
        self.assertEqual(
            whole("SELECT name, COALESCE(price, 'none') FROM t WHERE price IS NULL;", self.NULLABLE),
            "your query should show name and price: check which columns you chose",
        )

    def test_a_null_keyed_nudge_fires_on_text_null(self):
        q = dict(self.NULLABLE, rows=[("bun", 2.5)], sources=("SELECT name FROM t", "SELECT price FROM t"),
                 nudges={("loaf", "NULL"): "keyed"})
        self.assertEqual(
            whole("SELECT name, COALESCE(price, 'NULL') FROM t WHERE id = 2;", q),
            "your query shows the row (loaf, 'NULL'), which isn't part of the answer: keyed",
        )

    def test_text_can_never_read_as_a_tag(self):
        self.assertEqual(sqlcheck.cell("NULL"), "'NULL'")
        self.assertEqual(sqlcheck.cell("x'01'"), "'x''01'''")
        self.assertEqual(sqlcheck.cell("'NULL'"), "'''NULL'''")
        self.assertEqual(sqlcheck.cell("it's"), "it's")
        self.assertEqual(sqlcheck.cell("x"), "x")
        self.assertNotEqual(sqlcheck.cell("x'01'"), sqlcheck.cell(b"\x01"))
        self.assertNotEqual(sqlcheck.cell("'NULL'"), sqlcheck.cell("NULL"))
        self.assertTrue(whole("SELECT 'x''01''';", dict(COUNT, rows=[(b"\x01",)])))
        self.assertIsNone(whole("SELECT 'x''01''';", dict(COUNT, rows=[("x'01'",)])))


STATE_SEED = "CREATE TABLE t(id INTEGER PRIMARY KEY, name TEXT, price REAL);INSERT INTO t VALUES (1,'bun',2.5),(2,'pie',4.0);"
STATE_GOAL = {
    "tests": [
        {"rows": "SELECT name, price FROM t WHERE id = 1", "want": [("bun", 2.5)], "fail": "leave the bun alone"},
        {"rows": "SELECT name, price FROM t WHERE id = 2", "want": [("pie", 5)], "fail": "the pie goes up by 1"},
    ],
    "also": [
        {
            "before": "UPDATE t SET price = 10 WHERE id = 2",
            "tests": [{"rows": "SELECT price FROM t WHERE id = 2", "want": [(11,)], "fail": ""}],
            "fail": "work the price out from the old one",
        }
    ],
}


def state(sql, goal=STATE_GOAL, seed=STATE_SEED):
    return sqlcheck.state_goal(goal, sql, seed)


class StateCheck(unittest.TestCase):
    def test_right_statements_pass(self):
        for sql in (
            "UPDATE t SET price = price + 1 WHERE id = 2;",
            "update t set price = price + 1 where name = 'pie'",
            "BEGIN; UPDATE t SET price = price + 1 WHERE id = 2; COMMIT;",
            "UPDATE t SET price = price + 1 WHERE id = 2; SELECT * FROM t;",
            "-- raise it\nUPDATE t SET price = price + 1 WHERE id = 2;;",
        ):
            self.assertIsNone(state(sql), sql)

    def test_tests_run_in_order(self):
        self.assertEqual(state("UPDATE t SET price = price + 1;"), "leave the bun alone")
        self.assertEqual(state("UPDATE t SET price = price + 2 WHERE id = 2;"), "the pie goes up by 1")

    def test_typed_in_value_fails_the_variant(self):
        self.assertEqual(state("UPDATE t SET price = 5 WHERE id = 2;"), "work the price out from the old one")

    def test_empty_file(self):
        for sql in ("", "-- nothing\n", "/* none */"):
            self.assertEqual(state(sql), sqlcheck.STATE_NO_SCRIPT)

    def test_statement_errors_are_numbered(self):
        self.assertEqual(state("SELECT 1; UPDATE nope SET x = 1;"), "statement 2 failed: no such table: nope")
        self.assertEqual(
            state("INSERT INTO t VALUES (1, 'x', 1);"),
            "statement 1 failed: UNIQUE constraint failed: t.id",
        )

    def test_open_transaction_fails(self):
        self.assertEqual(state("BEGIN; UPDATE t SET price = price + 1 WHERE id = 2;"), sqlcheck.STATE_OPEN)

    def test_rolled_back_change_is_gone(self):
        self.assertEqual(state("BEGIN; UPDATE t SET price = price + 1 WHERE id = 2; ROLLBACK;"), "the pie goes up by 1")

    def test_attach_and_vacuum_are_refused(self):
        for sql in ("ATTACH ':memory:' AS x;", "VACUUM INTO 'copy.db';", "SELECT 1; detach x;"):
            self.assertIn(sqlcheck.STATE_REFUSED, state(sql), sql)

    def test_slow_statements_stop(self):
        old = sqlcheck.STATE_DEADLINE_SECS
        sqlcheck.STATE_DEADLINE_SECS = 0.2
        try:
            sql = "WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM n) SELECT COUNT(*) FROM n;"
            self.assertEqual(state(sql), sqlcheck.STATE_SLOW)
        finally:
            sqlcheck.STATE_DEADLINE_SECS = old

    def test_rejects_accepts_and_savepoints(self):
        seed = "CREATE TABLE s(a INTEGER);"
        goal = {
            "tests": [
                {"rejects": "INSERT INTO s VALUES (NULL)", "fail": "a must not be empty"},
                {"accepts": "INSERT INTO s VALUES (1)", "fail": "a good row must go in"},
                {"rows": "SELECT COUNT(*) FROM s", "want": [(0,)], "fail": "probes leave nothing behind"},
            ]
        }
        self.assertEqual(state("SELECT 1;", goal, seed), "a must not be empty")
        self.assertIsNone(state("CREATE TABLE u(x); DROP TABLE s; CREATE TABLE s(a INTEGER NOT NULL);", goal, seed))
        self.assertEqual(
            state("DROP TABLE s; CREATE TABLE s(a INTEGER NOT NULL CHECK (a > 5));", goal, seed), "a good row must go in"
        )

    def test_plan_text_shown_and_negate(self):
        seed = "CREATE TABLE s(a INTEGER, b TEXT);"
        goal = {
            "tests": [
                {"text": r"\bindex\b", "fail": "make an index"},
                {"text": r"\bdrop\b", "negate": True, "fail": "keep the table"},
                {"plan": "SELECT b FROM s WHERE a = 1", "match": r"using (covering )?index", "fail": "the plan should use it"},
                {"shown": r"\bsearch\b", "fail": "show the plan"},
            ]
        }
        self.assertEqual(state("SELECT 1;", goal, seed), "make an index")
        self.assertEqual(state("CREATE INDEX i ON s(b); DROP TABLE s;", goal, seed), "keep the table")
        self.assertEqual(state("CREATE INDEX i ON s(b);", goal, seed), "the plan should use it")
        self.assertEqual(state("CREATE INDEX i ON s(a);", goal, seed), "show the plan")
        self.assertIsNone(
            state("CREATE INDEX i ON s(a); EXPLAIN QUERY PLAN SELECT b FROM s WHERE a = 1;", goal, seed)
        )

    def test_text_and_shown_skip_string_literals(self):
        seed = "CREATE TABLE s(a INTEGER, b TEXT);"
        text_goal = {"tests": [{"text": r"\bindex\b", "fail": "make an index"}]}
        self.assertEqual(state("INSERT INTO s VALUES (1, 'index');", text_goal, seed), "make an index")
        self.assertEqual(state("SELECT 'it''s an index';", text_goal, seed), "make an index")
        self.assertIsNone(state("CREATE INDEX i ON s(b); SELECT 'x -- y';", text_goal, seed))
        shown_goal = {"tests": [{"shown": r"\bsearch\b", "fail": "show the plan"}]}
        self.assertEqual(state("SELECT 'SEARCH';", shown_goal, seed), "show the plan")
        self.assertEqual(state("SELECT 'a search plan';", shown_goal, seed), "show the plan")
        # A literal elsewhere in the file doesn't hide a real plan line.
        self.assertIsNone(
            state("CREATE INDEX i ON s(a); EXPLAIN QUERY PLAN SELECT b FROM s WHERE a = 1 AND b <> 'search';", shown_goal, seed)
        )
        # In capitals too, and a lower() of a literal is still the literal.
        self.assertIsNone(
            state("CREATE INDEX i ON s(a); EXPLAIN QUERY PLAN SELECT b FROM s WHERE a = 1 AND b <> 'SEARCH';", shown_goal, seed)
        )
        self.assertEqual(state("SELECT lower('SEARCH');", shown_goal, seed), "show the plan")

    def test_code_and_literals(self):
        code, lits = sqlcheck.code_and_literals("SELECT 'a''b', \"q'x\" -- 'c'\n/* 'd' */ FROM t;")
        self.assertEqual(lits, ["a'b"])
        self.assertNotIn("a'b", code)
        self.assertIn("\"q'x\"", code)

    @unittest.skipIf(sys.platform == "wasi", "WASI has no subprocess")
    def test_main_state_goals(self):
        with tempfile.TemporaryDirectory() as d:
            os.makedirs(os.path.join(d, "_data"))
            with open(os.path.join(d, "_data", "seed.sql"), "w") as f:
                f.write(STATE_SEED)
            with open(os.path.join(d, "s.sql"), "w") as f:
                f.write("UPDATE t SET price = price + 1 WHERE id = 2;")
            script = (
                "import sys; sys.path.insert(0, %r); import sqlcheck; "
                "sqlcheck.main_state('s.sql', 'seed.sql', {'q1': %r})" % (os.path.dirname(os.path.abspath(__file__)), STATE_GOAL)
            )
            env = dict(os.environ, MODULE_DIR=d, WORK_DIR=d)
            for arg, want in (("q1", ""), ("q9", json.dumps({"fail": "unknown goal 'q9'"}) + "\n")):
                out = subprocess.run([sys.executable, "-I", "-c", script, arg], env=env, capture_output=True, text=True)
                self.assertEqual(out.stdout, want, out.stderr)
                self.assertEqual(out.returncode, 0)


class StateProbes(unittest.TestCase):
    def test_a_probe_that_errors_fails_even_negated(self):
        goal = {"tests": [{"rows": "SELECT COUNT(*) FROM nope", "want": [(0,)], "negate": True, "fail": "make nope"}]}
        self.assertEqual(state("SELECT 1;", goal), "make nope")

    def test_a_slow_view_stops_the_probe(self):
        goal = {"tests": [{"rows": "SELECT COUNT(*) FROM v", "want": [(1,)], "fail": "count v"}]}
        forever = "CREATE VIEW v AS WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n) SELECT i FROM n;"
        started = time.monotonic()
        self.assertEqual(state(forever, goal), sqlcheck.STATE_PROBE_SLOW)
        self.assertLess(time.monotonic() - started, sqlcheck.STATE_DEADLINE_SECS + 3)


class StateErrors(unittest.TestCase):
    def test_error_nudge_is_added(self):
        goal = dict(STATE_GOAL, errors=[(r"UNIQUE constraint", "that id is taken")])
        self.assertEqual(
            state("INSERT INTO t VALUES (1, 'x', 1);", goal),
            "statement 1 failed: UNIQUE constraint failed: t.id: that id is taken",
        )
        self.assertEqual(state("UPDATE nope SET x = 1;", goal), "statement 1 failed: no such table: nope")
