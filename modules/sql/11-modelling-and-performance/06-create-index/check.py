"""Checks the create-index lesson: script.sql is run whole on a fresh copy of the café data by
sqlcheck.main_state, then the indexes on orders are looked at, and the plan for the lesson's
query is asked for.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

# How many indexes on orders start with customer_id.
STARTS_WITH_CUSTOMER = """
SELECT COUNT(*)
FROM pragma_index_list('orders') AS l, pragma_index_info(l.name) AS ii
WHERE ii.seqno = 0 AND lower(ii.name) = 'customer_id'
"""

GOALS = {
    "q1": {
        "tests": [
            {
                "rows": "SELECT COUNT(*) FROM orders",
                "want": [(124,)],
                "fail": "orders should still have its 124 rows: an index adds nothing to a table and takes nothing away",
            },
            {
                "rows": "SELECT COUNT(*) FROM pragma_index_list('orders')",
                "want": [(0,)],
                "negate": True,
                "fail": "orders has no index yet: CREATE INDEX name ON orders (column)",
            },
            {
                "rows": STARTS_WITH_CUSTOMER,
                "want": [(0,)],
                "negate": True,
                "fail": "the index needs customer_id as its column (its first column, if it has more than one): "
                "the query looks orders up by customer_id",
            },
            {
                "plan": "SELECT order_id, item_id, quantity, ordered_at FROM orders WHERE customer_id = 7",
                "match": r"SEARCH orders USING (COVERING )?INDEX",
                "fail": "SQLite still reads every order for this query: the index needs to be on orders (customer_id)",
            },
        ]
    }
}

sqlcheck.main_state("script.sql", "cafe.sql", GOALS)
