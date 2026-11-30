"""Checks the views lesson: script.sql is run whole on a fresh copy of the café data by
sqlcheck.main_state, then the view it made is compared with the author's query.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

WANT = """
SELECT date(o.ordered_at), SUM(o.quantity * i.price)
FROM orders AS o JOIN items AS i ON o.item_id = i.item_id
GROUP BY date(o.ordered_at)
"""

GOALS = {
    "q1": {
        "tests": [
            {
                "rows": "SELECT type FROM sqlite_schema WHERE lower(name) = 'daily_takings'",
                "want": [("view",)],
                "fail": "there's no view called daily_takings yet: CREATE VIEW daily_takings AS, then the SELECT "
                "(a table made with CREATE TABLE ... AS doesn't count: its rows are a copy that never changes)",
            },
            {
                "rows": "SELECT lower(name) FROM pragma_table_info('daily_takings')",
                "want": [("day",), ("takings",)],
                "ordered": True,
                "fail": "daily_takings should have two columns, day then takings: name them with AS",
            },
            {
                "rows": f"SELECT COUNT(*) FROM (SELECT day, takings FROM daily_takings EXCEPT {WANT})",
                "want": [(0,)],
                "fail": "daily_takings has a row that isn't one day's takings: day is date(ordered_at), and takings "
                "adds up quantity * price over the day's order lines (join orders to items for the price)",
            },
            {
                "rows": f"SELECT (SELECT COUNT(*) FROM daily_takings) - (SELECT COUNT(*) FROM ({WANT}))",
                "want": [(0,)],
                "fail": "daily_takings should have one row per day of orders: GROUP BY the day",
            },
        ]
    }
}

sqlcheck.main_state("script.sql", "cafe.sql", GOALS)
