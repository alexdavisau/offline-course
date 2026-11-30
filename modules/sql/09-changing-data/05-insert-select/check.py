"""Checks the insert-select lesson: script.sql is run whole on a fresh copy of the café data by
sqlcheck.main_state, then regulars is read. Then it runs again with one more order line for
customer 19 (6 lines before, 7 after), who must then be in regulars: rows typed in with VALUES
don't move with the data.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

GOALS = {
    "q1": {
        "tests": [
            {
                "rows": "SELECT COUNT(*) FROM regulars",
                "want": [(6,)],
                "fail": "regulars should hold one row for each customer with 7 or more order lines (7 itself counts): check the HAVING, and group by customer",
            },
            {
                "rows": "SELECT customer_id, name, order_lines FROM regulars",
                "want": [
                    (3, "Sam Lee", 7),
                    (4, "Aisha Rahman", 10),
                    (6, "Priya Natarajan", 7),
                    (10, "Sam Lee", 7),
                    (12, "Ethan Brown", 10),
                    (17, "Isla Chen", 8),
                ],
                "fail": "regulars has the wrong rows: order_lines counts each customer's order lines (rows of orders), and two customers share a name, so group by customer_id",
            },
        ],
        "also": [
            {
                "before": "INSERT INTO orders (customer_id, item_id, quantity, ordered_at, paid_by) VALUES (19, 1, 1, '2026-03-15 15:30', 'card')",
                "tests": [{"rows": "SELECT name, order_lines FROM regulars WHERE customer_id = 19", "want": [("Hana Sato", 7)]}],
                "fail": "fill regulars from the orders with INSERT ... SELECT, rather than typing the rows in: the check adds an order line and your rows must follow it",
            }
        ],
    }
}

sqlcheck.main_state("script.sql", "cafe.sql", GOALS)
