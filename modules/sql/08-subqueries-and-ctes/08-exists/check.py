"""Checks the exists lesson: query.sql is one query, graded whole by sqlcheck.main_query.

The rows are the six customers who have never paid cash, Tom Davies (who has never ordered)
included. Any correct query passes: NOT EXISTS, LEFT JOIN ... IS NULL with the cash test in ON,
and NOT IN with the NULLs left out of its list. The nudges carry the lesson: a bare NOT IN returns
no rows, because one cash order is a walk-in with a NULL customer_id.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

QUESTION = {
    "rows": [
        (5, "Jack O'Brien"),
        (7, "Lucas Rossi"),
        (9, "Noah Williams"),
        (10, "Sam Lee"),
        (13, "Zara Ali"),
        (20, "Tom Davies"),
    ],
    "columns": ("customer_id", "name"),
    "sources": ("SELECT customer_id FROM customers", "SELECT name FROM customers"),
    "ordered": False,
    "too_many": "keep customers with no cash order at all, including any who never ordered: a customer who has paid by card can have paid cash too",
    "too_few": (
        "keep every customer with no cash order, including customers who never ordered. "
        "If you used NOT IN: one cash order is a walk-in, with no customer_id, and a NULL in the list "
        "makes NOT IN unknown for everyone, so use NOT EXISTS. If you used NOT EXISTS, tie its inner query "
        "to each customer (o.customer_id = c.customer_id); with a LEFT JOIN, put the cash test in its ON"
    ),
    "wrong_rows": "keep the customers for whom no cash order exists",
}

sqlcheck.main_query("query.sql", "cafe.sql", QUESTION)
