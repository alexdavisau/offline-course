"""Checks the duplicate-count lesson: query.sql is one query, graded whole by sqlcheck.main_query.

The answer is a single number, which a learner could type in. sqlcheck's from_data re-runs the
query on a thinned seed, so a typed-in number fails. Each typical wrong number has its own nudge,
and no message prints the answer.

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
    # A typed-in number fails: the answer must change when half the rows are gone.
    "from_data": True,
    "nudges": {
        "4": "one column alone isn't the key, and + adds numbers rather than joining text: " + KEY,
        "15": "that's the number of rows: subtract the number of different keys",
        "14": "that's the number of different keys: subtract it from the number of rows",
        "11": "one column alone isn't the key, and the surplus is all the rows minus the different keys: " + KEY,
        "0": "0 would mean no repeats at all. address_id is unique by design, so it can't show them: " + KEY,
    },
}

sqlcheck.main_query("query.sql", "cafe.sql", QUESTION)
