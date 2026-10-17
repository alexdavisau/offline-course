"""Checks the count-distinct lesson: query.sql is one query, graded whole by sqlcheck.main_query.

The answer is a single row of two counts, so sql_rows would print it in its "missing row" line.
sqlcheck never prints the answer; instead each typical wrong pair has its own nudge, keyed in
both column orders (the columns may come in either order).

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402


def both(a, b, message):
    """The nudge keyed on (a, b) and on (b, a)."""
    return {(a, b): message, (b, a): message}


QUESTION = {
    "rows": [(14, 10)],
    "columns": ("rows_returned", "customers"),
    "sources": (None, None),
    "ordered": False,
    "too_many": "count over the whole join, so the result is one row: leave out GROUP BY",
    "too_few": "the result should be one row holding the two counts",
    "wrong_rows": "the first number counts the rows the inner join returns, the second counts different customers by their key",
    "require": [(r"\bfrom\b", "count from the data, don't type the numbers in")],
    "nudges": {
        **both("14", "14", "both numbers are the same, but the second should count each customer once, however many addresses they have: put DISTINCT inside COUNT"),
        **both("14", "9", "two of the customers with addresses are both called Sam Lee: count the key, not the name"),
        **both("24", "20", "this has counted customers with no address too: the task is an inner join, about customers who have one"),
        **both("15", "11", "this counts the addresses table on its own: join it to customers, so an address whose customer doesn't exist drops out"),
    },
}

sqlcheck.main_query("query.sql", "cafe.sql", QUESTION)
