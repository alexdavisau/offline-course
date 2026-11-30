"""Checks the update lesson: script.sql is run whole on a fresh copy of the café data by
sqlcheck.main_state, then items is read. Then it runs again with the Piccolo's price changed
beforehand (4.0 to 3.0), and the Piccolo must come out at 3.5: prices typed in don't follow.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

OTHERS = [
    ("English breakfast", 4.5),
    ("Peppermint tea", 4.5),
    ("Chai latte", 5.5),
    ("Iced coffee", 7.0),
    ("Fresh orange juice", 6.5),
    ("Lemon lime bitters", 6.0),
    ("Nan's banana bread", 6.5),
    ("Ham and cheese croissant", 8.5),
    ("Avocado toast", 16.0),
    ("Bacon and egg roll", 12.5),
    ("Almond croissant", 7.0),
    ("Blueberry muffin", 5.0),
    ("Matcha latte", 6.0),
]

GOALS = {
    "q1": {
        "tests": [
            {
                "rows": "SELECT COUNT(*) FROM items",
                "want": [(19,)],
                "fail": "items should still have its 19 rows: UPDATE changes values, it doesn't add or remove rows",
            },
            {
                "rows": "SELECT name, price FROM items WHERE category <> 'coffee'",
                "want": OTHERS,
                "fail": "only the coffees should change: give the UPDATE a WHERE that picks the coffee category",
            },
            {
                "rows": "SELECT name, price FROM items WHERE category = 'coffee'",
                "want": [
                    ("Flat white", 5.5),
                    ("Long black", 5.0),
                    ("Cappuccino", 5.5),
                    ("Latte", 5.5),
                    ("Mocha", 6.0),
                    ("Piccolo", 4.5),
                ],
                "fail": "each coffee should cost 50 cents more than it did: prices are in dollars, so add 0.5 to each price",
            },
        ],
        "also": [
            {
                "before": "UPDATE items SET price = 3.0 WHERE name = 'Piccolo'",
                "tests": [{"rows": "SELECT price FROM items WHERE name = 'Piccolo'", "want": [(3.5,)]}],
                "fail": "work each new price out from the old one (price + 0.5), rather than typing the new prices in: the check changes a price first, and yours must follow it",
            }
        ],
    }
}

sqlcheck.main_state("script.sql", "cafe.sql", GOALS)
