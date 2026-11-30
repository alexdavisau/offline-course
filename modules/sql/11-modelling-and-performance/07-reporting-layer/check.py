"""Checks one goal of the reporting-layer project: report.sql is run whole on a fresh copy of
the café data by sqlcheck.main_state, then the views and index it made are compared with the
author's queries.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

LINES = """
SELECT o.order_id, date(o.ordered_at), c.name, i.name, i.category, o.quantity, o.quantity * i.price
FROM orders AS o
JOIN items AS i ON o.item_id = i.item_id
LEFT JOIN customers AS c ON o.customer_id = c.customer_id
"""
LINE_COLUMNS = "order_id, day, customer, item, category, quantity, amount"

DAYS = """
SELECT date(o.ordered_at), i.category, SUM(o.quantity * i.price)
FROM orders AS o JOIN items AS i ON o.item_id = i.item_id
GROUP BY date(o.ordered_at), i.category
"""


def is_view(name):
    return {
        "rows": f"SELECT type FROM sqlite_schema WHERE lower(name) = '{name}'",
        "want": [("view",)],
        "fail": f"there's no view called {name} yet: CREATE VIEW {name} AS, then its SELECT",
    }


def columns(name, wanted):
    return {
        "rows": f"SELECT lower(name) FROM pragma_table_info('{name}')",
        "want": [(c,) for c in wanted.split(", ")],
        "ordered": True,
        "fail": f"{name} should have the columns {wanted}, in that order: name them with AS",
    }


def matches(name, cols, want, count_fail, row_fail):
    """Two tests: the view holds no row the author's query doesn't, and as many rows."""
    return [
        {
            "rows": f"SELECT COUNT(*) FROM (SELECT {cols} FROM {name} EXCEPT {want})",
            "want": [(0,)],
            "fail": row_fail,
        },
        {
            "rows": f"SELECT (SELECT COUNT(*) FROM {name}) - (SELECT COUNT(*) FROM ({want}))",
            "want": [(0,)],
            "fail": count_fail,
        },
    ]


GOALS = {
    "lines": {
        "tests": [
            is_view("order_lines"),
            columns("order_lines", LINE_COLUMNS),
            *matches(
                "order_lines",
                LINE_COLUMNS,
                LINES,
                "order_lines should have one row per order line, walk-ins included: keep every order with LEFT JOIN customers",
                "order_lines has a row that isn't an order line as it should be: day is date(ordered_at), customer "
                "and item are names, and amount is quantity * price",
            ),
        ],
        "errors": [(r"no such column", "check each column's table alias: o for orders, i for items, c for customers")],
    },
    "days": {
        "tests": [
            is_view("category_days"),
            columns("category_days", "day, category, takings"),
            {
                "rows": "SELECT COUNT(*) FROM sqlite_schema WHERE lower(name) = 'category_days' AND lower(sql) LIKE '%order_lines%'",
                "want": [(1,)],
                "fail": "build category_days on order_lines (FROM order_lines), so the joins and the amount are written once",
            },
            *matches(
                "category_days",
                "day, category, takings",
                DAYS,
                "category_days should have one row per day and category that had sales: GROUP BY both",
                "category_days has a row that isn't one day's takings for one category: add up amount",
            ),
        ]
    },
    "index": {
        "tests": [
            {
                "rows": "SELECT COUNT(*) FROM orders",
                "want": [(124,)],
                "fail": "orders should still have its 124 rows: views and indexes add nothing to a table and take nothing away",
            },
            {
                "plan": "SELECT * FROM orders WHERE ordered_at >= '2026-03-14'",
                "match": r"SEARCH orders USING (COVERING )?INDEX",
                "fail": "SQLite still reads every order to find the ones after a time: index orders on ordered_at",
            },
        ]
    },
}

sqlcheck.main_state("report.sql", "cafe.sql", GOALS)
