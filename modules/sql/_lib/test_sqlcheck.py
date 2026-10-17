"""Tests for sqlcheck. Standard library only.

Run from the repo root:  python3 -I -m unittest discover -s modules/sql/_lib -p 'test_*.py'
(tests/sqlcheck_helper.rs runs it as part of `cargo test`.)
"""

import os
import sys
import unittest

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


if __name__ == "__main__":
    unittest.main()
