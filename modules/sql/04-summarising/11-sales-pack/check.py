"""Checks one question of the sales-pack project, named by the first argument (q1, q2, q3).

sales.sql holds three queries, each under its "-- Question N" comment line. The shared
sqlcheck helper (modules/sql/_lib/sqlcheck.py) finds the query for one question, runs it on a
fresh copy of the café data, and compares the rows with the answer. Here is only what is
particular to this project: the questions, the column names they ask for, and the nudges.

Prints one {"fail": "..."} line per problem (none means the goal is met) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

SALES = "sales.sql"

# (day, orders, units) for each of the 14 days.
DAYS = [
    ("2026-03-02", 7, 14),
    ("2026-03-03", 8, 14),
    ("2026-03-04", 7, 11),
    ("2026-03-05", 9, 10),
    ("2026-03-06", 9, 17),
    ("2026-03-07", 9, 12),
    ("2026-03-08", 9, 15),
    ("2026-03-09", 10, 21),
    ("2026-03-10", 10, 19),
    ("2026-03-11", 10, 16),
    ("2026-03-12", 10, 14),
    ("2026-03-13", 10, 20),
    ("2026-03-14", 7, 13),
    ("2026-03-15", 9, 16),
]

DAY = "SELECT date(ordered_at) FROM orders"

QUESTIONS = {
    "1": {
        "rows": DAYS,
        "columns": ("day", "orders", "units"),
        "sources": (DAY, None, None),
        "ordered": False,
        "too_many": "group by the date only, not the date and time",
        "too_few": "you need one row per day, so group the orders by the day",
        "wrong_rows": "orders counts the orders (COUNT) and units adds up the quantity (SUM)",
        "aliases": ("day", "orders", "units"),
        # The rows can't tell which alias sits on which count, so check the pairing.
        "require": [
            (
                r"\bcount\s*\([^()]*\)\s*(as\s+)?[\"'`\[]?orders\b",
                "orders is the number of orders, so name the COUNT column orders",
            ),
            (
                r"\bsum\s*\(\s*quantity\s*\)\s*(as\s+)?[\"'`\[]?units\b",
                "units is the total quantity, so name the SUM(quantity) column units",
            ),
        ],
    },
    "2": {
        "rows": [(d, u) for d, _, u in DAYS if u >= 16],
        "columns": ("day", "units"),
        "sources": (DAY, None),
        "ordered": False,
        "too_many": "keep only the days that reach 16 units, with HAVING",
        "too_few": "a day with exactly 16 units counts, and units is the total quantity (SUM), not the number of orders",
        "wrong_rows": "units is the total quantity (SUM), not the number of orders",
        "aliases": ("day", "units"),
    },
    "3": {
        "rows": [
            ("2026-03-02", 2),
            ("2026-03-04", 2),
            ("2026-03-11", 2),
            ("2026-03-15", 2),
        ],
        "columns": ("day", "walk_ins"),
        "sources": (DAY, None),
        "ordered": False,
        "too_many": "count only the walk-in orders, the ones with no customer_id, and keep the days with 2 or more",
        "too_few": "the question says 2 or more, and a walk-in has a NULL customer_id",
        "wrong_rows": "walk_ins counts only the orders with no customer_id",
        "aliases": ("day", "walk_ins"),
    },
}

sqlcheck.main(SALES, "cafe.sql", QUESTIONS)
