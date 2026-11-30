"""Checks the insert lesson: script.sql is run whole on a fresh copy of the café data by
sqlcheck.main_state, then items is read: the 19 starting items unchanged, plus the two new ones.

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
                # The 19 starting items, checked by their totals: a changed or deleted one moves them.
                "rows": "SELECT COUNT(*), SUM(price), group_concat(name || category, '|') FROM (SELECT * FROM items WHERE item_id <= 19 ORDER BY item_id)",
                "want": [(
                    19,
                    124.5,
                    "Flat whitecoffee|Long blackcoffee|Cappuccinocoffee|Lattecoffee|Mochacoffee|Piccolocoffee|"
                    "English breakfasttea|Peppermint teatea|Chai lattetea|Iced coffeecold drinks|"
                    "Fresh orange juicecold drinks|Lemon lime bitterscold drinks|Nan's banana breadfood|"
                    "Ham and cheese croissantfood|Avocado toastfood|Bacon and egg rollfood|Almond croissantfood|"
                    "Blueberry muffinfood|Matcha lattetea",
                )],
                "fail": "the menu's first 19 items should stay as they were: add new rows without changing or removing any",
            },
            {
                "rows": "SELECT COUNT(*) FROM items WHERE item_id > 19",
                "want": [(2,)],
                "fail": "items should gain exactly two new rows, one for each new menu item",
            },
            {
                "rows": "SELECT name, category, price FROM items WHERE item_id > 19",
                "want": [("Iced tea", "cold drinks", 5.5), ("Lamington", "food", 4.5)],
                "fail": "check the two new rows: each name, category and price exactly as the Try it gives them, categories in lower case and prices in dollars",
            },
        ]
    }
}

sqlcheck.main_state("script.sql", "cafe.sql", GOALS)
