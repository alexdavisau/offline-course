"""Checks the stack-results lesson: query.sql is one query, graded whole by sqlcheck.main_query.

The rows are three (label, count) pairs. sqlcheck is used rather than sql_rows for two reasons:
it never prints the expected rows, and from_data makes a typed-in count fail. The thinning
deletes addresses 13 to 15 (and rows 13 on of every table), which changes all three counts
(postcode missing 1 -> 0, not a home address 4 -> 3, future date 1 -> 0), and each row is
compared on its own, so one typed-in row among counted ones fails too.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

SHAPE = "one row per rule: three SELECTs with UNION ALL between them, and one ; at the very end"
HOME = "that counts the home addresses: the rule's bad rows are the addresses whose kind isn't home"

QUESTION = {
    "rows": [("postcode missing", 1), ("not a home address", 4), ("future date", 1)],
    "columns": ("rule", "bad_rows"),
    "sources": (None, None),
    "ordered": False,
    "too_many": SHAPE,
    "too_few": SHAPE,
    "wrong_rows": "check each label is spelt exactly as the task gives it, capitals and spaces included, and each count's WHERE",
    "aliases": ("rule", "bad_rows"),
    "from_data": {"thin": "rowid > 12", "each_row": True},
    "nudges": {
        ("not a home address", "11"): HOME,
        ("11", "not a home address"): HOME,
    },
}

sqlcheck.main_query("query.sql", "cafe.sql", QUESTION)
