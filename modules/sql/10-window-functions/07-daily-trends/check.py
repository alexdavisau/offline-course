"""Checks one question of the daily-trends project, named by the first argument (q1, q2, q3).

trends.sql holds three queries, each under its "-- Question N" comment line. The shared sqlcheck
helper (modules/sql/_lib/sqlcheck.py) finds the query for one question, runs it on a fresh copy of
the café data, and compares the rows with the answer. Any correct query passes: the Try it asks
for window functions, and the check never requires OVER.

Every question uses from_data: once the rows are right, the query is run again with every second
row of every table deleted, and a result that doesn't change fails. All three right results
change on the thinned seed (checked when the project was written), so typed-in rows fail.

Prints one {"fail": "..."} line per problem (none means the goal is met) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

TRENDS = "trends.sql"

QUESTIONS = {
    "1": {
        "rows": [
            ("2026-03-02", 99.5, None),
            ("2026-03-03", 94.0, -5.5),
            ("2026-03-04", 70.0, -24.0),
            ("2026-03-05", 65.0, -5.0),
            ("2026-03-06", 93.5, 28.5),
            ("2026-03-07", 109.0, 15.5),
            ("2026-03-08", 85.0, -24.0),
            ("2026-03-09", 127.5, 42.5),
            ("2026-03-10", 101.5, -26.0),
            ("2026-03-11", 92.0, -9.5),
            ("2026-03-12", 74.0, -18.0),
            ("2026-03-13", 99.0, 25.0),
            ("2026-03-14", 73.0, -26.0),
            ("2026-03-15", 101.0, 28.0),
        ],
        "columns": ("day", "takings", "change"),
        "sources": ("SELECT date(ordered_at) FROM orders", None, None),
        "ordered": False,
        "too_many": "one row per day: group the order lines by their date, without the time",
        "too_few": "one row for every day of the fortnight: group by the date, and keep the first day, whose change is NULL",
        "wrong_rows": "change is the day's takings minus the takings of the day before (LAG, ordered by day), and the first day has none, so its change is NULL",
        "nudges": {
            ("2026-03-03", 94.0, 5.5): "change is today's takings minus the day before's, so a fall is a negative number",
            ("2026-03-02", 99.5, 5.5): "change compares each day with the day before it: LAG, not LEAD",
            ("2026-03-02", 99.5, -5.5): "change compares each day with the day before it: LAG, not LEAD",
            ("2026-03-02", 99.5, 0): "the first day has no day before it, so its change is NULL, not 0",
        },
        "aliases": ("day", "takings", "change"),
        "from_data": True,
    },
    "2": {
        # No ties for the top spot in any category.
        "rows": [
            ("coffee", "Flat white", 34),
            ("cold drinks", "Fresh orange juice", 7),
            ("food", "Nan's banana bread", 15),
            ("tea", "Chai latte", 15),
        ],
        "columns": ("category", "name", "units"),
        "sources": ("SELECT category FROM items", "SELECT name FROM items", None),
        "ordered": False,
        "too_many": "keep one row per category, its best seller: rank the items within each category, then keep place 1 in an outer query",
        "too_few": "every category needs its best seller: rank within each category (PARTITION BY category), not across the whole menu",
        "wrong_rows": "units are the quantities added up per item; the best seller in a category is the item with the most units",
        "aliases": ("category", "name", "units"),
        "from_data": True,
    },
    "3": {
        "rows": [
            ("Camperdown", "Hana Sato", 46.0, 1),
            ("Camperdown", "Lucas Rossi", 22.0, 2),
            ("Enmore", "Aisha Rahman", 98.5, 1),
            ("Enmore", "Zara Ali", 38.5, 2),
            ("Erskineville", "Mateo Garcia", 59.5, 1),
            ("Erskineville", "Noah Williams", 15.0, 2),
            ("Glebe", "Sam Lee", 54.5, 1),
            ("Glebe", "Oliver Nguyen", 46.0, 2),
            ("Marrickville", "Ethan Brown", 97.5, 1),
            ("Marrickville", "Sam Lee", 82.0, 2),
            ("Newtown", "Isla Chen", 107.5, 1),
            ("Newtown", "Mia Thompson", 52.5, 2),
            ("Stanmore", "Hamish Campbell", 90.0, 1),
            ("Stanmore", "Priya Natarajan", 84.0, 2),
        ],
        "columns": ("suburb", "name", "spend", "place"),
        # customers.suburb holds NULLs, so a no-suburb row passes the column test and reaches
        # the row-count nudge.
        "sources": ("SELECT suburb FROM customers", "SELECT name FROM customers", None, None),
        "ordered": False,
        "too_many": "keep the top two of each suburb (filter on the place in an outer query or CTE: a window's result can't go in its own WHERE), and leave out the customers with no suburb",
        "too_few": "keep the top two of each suburb: place 1 and place 2, ranked within each suburb (PARTITION BY suburb)",
        "wrong_rows": "a customer's spend is quantity times price over their order lines, and place counts down from the biggest spender in each suburb",
        "aliases": ("suburb", "name", "spend", "place"),
        "from_data": True,
    },
}

sqlcheck.main(TRENDS, "cafe.sql", QUESTIONS)
