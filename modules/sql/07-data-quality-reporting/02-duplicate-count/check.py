"""Checks the duplicate-count lesson: query.sql is one query, graded whole by sqlcheck.main_query.

The answer is a single number, so sql_rows would print it in its "missing row" line. sqlcheck
never prints the answer; instead each typical wrong number has its own nudge.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

KEY = "the key is the customer and the kind together: join the two columns into one with || and a separator, and count the different values of that"

QUESTION = {
    # 15 rows, 14 different (customer, kind) pairs: customer 12's home address is stored twice.
    "rows": [(1,)],
    "columns": ("the surplus",),
    "sources": (None,),
    "ordered": False,
    "too_many": "the answer is one number for the whole table: leave out GROUP BY",
    "too_few": "the answer is one row: work it out over the whole addresses table",
    "wrong_rows": "take the number of rows and subtract the number of different customer-and-kind keys",
    "require": [(r"\bfrom\b", "work it out from the data, don't type the number in")],
    "nudges": {
        "4": "customers may have several addresses of different kinds, so the customer alone isn't the key: " + KEY,
        "15": "that's the number of rows: subtract the number of different keys",
        "14": "that's the number of different keys: subtract it from the number of rows",
        "11": "that's the number of different customers, and the customer alone isn't the key: " + KEY,
        "0": "0 would mean no repeats at all. address_id is unique by design, so it can't show them: " + KEY,
    },
}

sqlcheck.main_query("query.sql", "cafe.sql", QUESTION)
