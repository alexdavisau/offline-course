"""Checks the derived-table lesson: query.sql is one query, graded whole by sqlcheck.main_query.

The answer is one number, the average number of order lines per loyalty-card customer who has
ordered, rounded to one decimal place. One number is easy to type in, so from_data re-runs the
query on a thinned copy of the seed (every second row deleted), where the answer becomes 3.2: a
typed-in number doesn't change and fails. Each typical wrong number has its own nudge, and no
message prints the answer. A derived table isn't required: ROUND(1.0 * COUNT(customer_id) /
COUNT(DISTINCT customer_id), 1) gives the same figure and passes.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

QUESTION = {
    # 112 customer order lines over 19 customers: 5.894736842105263, rounded 5.9.
    "rows": [(5.9,)],
    "columns": ("the average",),
    "sources": (None,),
    "ordered": False,
    "too_many": "the answer is one number: count the lines per customer in the inner query, then average those counts in the outer one",
    "too_few": "the answer is one row: average the per-customer counts over the derived table",
    "wrong_rows": "count each customer's order lines in the inner query, then take the average of those counts, rounded to one decimal place",
    "from_data": True,
    "nudges": {
        "6.2": "walk-ins became a group of their own: leave out the orders with no customer",
        "5": "dividing one whole number by another drops the remainder (see Arithmetic in a query): use AVG, or start with 1.0 *",
        "5.6": "divide by the customers who have ordered, not by all 20",
        "5.894736842105263": "round it to one decimal place",
        "6": "that's rounded to a whole number: round to one decimal place, ROUND(..., 1)",
    },
}

sqlcheck.main_query("query.sql", "cafe.sql", QUESTION)
