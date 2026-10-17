"""Checks one question of the cafe-report project, named by the first argument (q1, q2, q3).

report.sql holds three queries, each under its "-- Question N" comment line. The shared
sqlcheck helper (modules/sql/_lib/sqlcheck.py) finds the query for one question, runs it on a
fresh copy of the café data, and compares the rows with the answer. Here is only what is
particular to this project: the questions and the nudges for wrong answers.

Prints one {"fail": "..."} line per problem (none means the goal is met) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

REPORT = "report.sql"

# For each question: the rows, whether their order matters, and nudges for wrong answers.
QUESTIONS = {
    "1": {
        "rows": [
            ("Blueberry muffin", 5),
            ("Nan's banana bread", 6.5),
            ("Almond croissant", 7),
            ("Ham and cheese croissant", 8.5),
            ("Bacon and egg roll", 12.5),
            ("Avocado toast", 16),
        ],
        "columns": ("name", "price"),
        "sources": ("SELECT name FROM items", "SELECT price FROM items"),
        "ordered": True,
        "too_many": "keep only the food items with WHERE",
        "too_few": "there are 6 food items: check the text in your WHERE",
        "order": "cheapest first",
    },
    "2": {
        "rows": [
            ("Fresh orange juice", 6.5),
            ("Lemon lime bitters", 6),
            ("Nan's banana bread", 6.5),
            ("Blueberry muffin", 5),
        ],
        "columns": ("name", "price"),
        "sources": ("SELECT name FROM items", "SELECT price FROM items"),
        "ordered": False,
        "too_many": "\"less than $7\" leaves out $7 itself, and AND is worked out before OR, so brackets may help",
        "too_few": "check each condition in your WHERE, and that 'cold drinks' is spelt exactly",
    },
    "3": {
        "rows": [
            (124, "2026-03-15 14:48"),
            (123, "2026-03-15 14:09"),
            (122, "2026-03-15 12:41"),
            (121, "2026-03-15 11:26"),
            (120, "2026-03-15 10:24"),
        ],
        "columns": ("order_id", "ordered_at"),
        "sources": ("SELECT order_id FROM orders", "SELECT ordered_at FROM orders"),
        "ordered": True,
        "too_many": "keep just five with LIMIT",
        "too_few": "the question asks for five",
        "order": "newest first",
        "wrong_rows": "sort newest first, then keep five",
    },
}

sqlcheck.main(REPORT, "cafe.sql", QUESTIONS)
