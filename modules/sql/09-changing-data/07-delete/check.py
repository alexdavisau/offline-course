"""Checks the delete lesson: script.sql is run whole on a fresh copy of the café data by
sqlcheck.main_state, then orders is read. Then it runs again with one more practice line added
beforehand (08:15 on 2 March), which must go too: a DELETE by order_id doesn't follow.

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
                # 122 lines from 09:00 on 2 March onwards, with these ids summed: nothing later went.
                "rows": "SELECT COUNT(*), SUM(order_id) FROM orders WHERE ordered_at >= '2026-03-02 09:00'",
                "want": [(122, 7747)],
                "fail": "only the practice lines should go, the ones rung up before 9:00 on 2 March 2026: real sales after that must stay (check the DELETE has a WHERE, and what it picks)",
            },
            {
                "rows": "SELECT COUNT(*) FROM orders WHERE ordered_at < '2026-03-02 09:00'",
                "want": [(0,)],
                "fail": "some practice lines are still there: delete every order line rung up before 9:00 on 2 March 2026",
            },
        ],
        "also": [
            {
                "before": "INSERT INTO orders (order_id, customer_id, item_id, quantity, ordered_at, paid_by) VALUES (900, NULL, 1, 1, '2026-03-02 08:15', 'card')",
                "tests": [
                    {"rows": "SELECT COUNT(*) FROM orders WHERE ordered_at < '2026-03-02 09:00'", "want": [(0,)]},
                    {"rows": "SELECT COUNT(*) FROM orders", "want": [(122,)]},
                ],
                "fail": "delete the lines by when they were rung up, rather than by their order_id: the check adds another practice line, and it must go too",
            }
        ],
    }
}

sqlcheck.main_state("script.sql", "cafe.sql", GOALS)
