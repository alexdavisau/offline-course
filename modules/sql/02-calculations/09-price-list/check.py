"""Checks one question of the price-list project, named by the first argument (q1, q2, q3).

pack.sql holds three queries, each under its "-- Question N" comment line. The shared
sqlcheck helper (modules/sql/_lib/sqlcheck.py) finds the query for one question, runs it on a
fresh copy of the café data, and compares the rows with the answer. Here is only what is
particular to this project: the questions, the column names they ask for, and the nudges.

Prints one {"fail": "..."} line per problem (none means the goal is met) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

PACK = "pack.sql"

# (name, price, band) for every item, from the café data.
ITEMS = [
    ("Flat white", 5, "standard"),
    ("Long black", 4.5, "budget"),
    ("Cappuccino", 5, "standard"),
    ("Latte", 5, "standard"),
    ("Mocha", 5.5, "standard"),
    ("Piccolo", 4, "budget"),
    ("English breakfast", 4.5, "budget"),
    ("Peppermint tea", 4.5, "budget"),
    ("Chai latte", 5.5, "standard"),
    ("Iced coffee", 7, "standard"),
    ("Fresh orange juice", 6.5, "standard"),
    ("Lemon lime bitters", 6, "standard"),
    ("Nan's banana bread", 6.5, "standard"),
    ("Ham and cheese croissant", 8.5, "standard"),
    ("Avocado toast", 16, "premium"),
    ("Bacon and egg roll", 12.5, "premium"),
    ("Almond croissant", 7, "standard"),
    ("Blueberry muffin", 5, "standard"),
    ("Matcha latte", 6, "standard"),
]

GST = {
    4: 4.4, 4.5: 4.95, 5: 5.5, 5.5: 6.05, 6: 6.6, 6.5: 7.15,
    7: 7.7, 8.5: 9.35, 12.5: 13.75, 16: 17.6,
}

QUESTIONS = {
    "1": {
        "rows": [(name, price, GST[price]) for name, price, _ in ITEMS],
        "columns": ("item", "price", "price_with_gst"),
        "sources": ("SELECT name FROM items", "SELECT price FROM items", None),
        "ordered": False,
        "too_many": "show each item once, with no WHERE",
        "too_few": "every item on the menu belongs in the price list, so leave out the WHERE",
        "wrong_rows": "price_with_gst is the price plus 10%, rounded to 2 decimal places",
        "aliases": ("item", "price_with_gst"),
    },
    "2": {
        "rows": [(name, band) for name, _, band in ITEMS],
        "columns": ("item", "band"),
        "sources": ("SELECT name FROM items", None),
        "ordered": False,
        "too_many": "show each item once, with no WHERE",
        "too_few": "every item gets a band, so leave out the WHERE",
        "wrong_rows": "check the edges: $5 is standard and $10 would be premium, and the bands are in small letters",
        "aliases": ("item", "band"),
    },
    "3": {
        "rows": [
            ("coffee", "budget"),
            ("coffee", "standard"),
            ("tea", "budget"),
            ("tea", "standard"),
            ("cold drinks", "standard"),
            ("food", "standard"),
            ("food", "premium"),
        ],
        "columns": ("category", "band"),
        "sources": ("SELECT category FROM items", None),
        "ordered": False,
        "too_many": "each pair of category and band should appear only once",
        "too_few": "every category needs each band it has: check the band edges",
        "wrong_rows": "use the same bands as question 2",
        "aliases": ("band",),
    },
}

sqlcheck.main(PACK, "cafe.sql", QUESTIONS)
