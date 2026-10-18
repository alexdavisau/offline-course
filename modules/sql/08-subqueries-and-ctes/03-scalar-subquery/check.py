"""Checks the scalar-subquery lesson: query.sql is one query, graded whole by sqlcheck.main_query.

The rows are the five items dearer than the average menu price. The lesson is about working the
average out in the query, so the query text must hold a subquery, "(SELECT": a typed-in average
(price > 6.55) gives the right rows and fails. A CTE, or a join to a derived table, also has
"(SELECT" and passes.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

QUESTION = {
    # The average price is 6.5526...; no price equals it, so > and >= give the same rows.
    "rows": [
        ("Iced coffee", 7.0),
        ("Ham and cheese croissant", 8.5),
        ("Avocado toast", 16.0),
        ("Bacon and egg roll", 12.5),
        ("Almond croissant", 7.0),
    ],
    "columns": ("name", "price"),
    "sources": ("SELECT name FROM items", "SELECT price FROM items"),
    "ordered": False,
    "too_many": "keep only the items whose price is more than the average price of the whole menu",
    "too_few": "keep every item whose price is more than the average price of the whole menu, of every category",
    "wrong_rows": "compare each item's price with the average price of the whole menu",
    "require": [(r"\(\s*select\b", "work the average out in the query with a subquery rather than typing it in")],
}

sqlcheck.main_query("query.sql", "cafe.sql", QUESTION)
