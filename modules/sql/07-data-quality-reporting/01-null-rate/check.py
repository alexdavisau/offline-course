"""Checks the null-rate lesson: query.sql is one query, graded whole by sqlcheck.main_query.

The answer is a single number, which a learner could type in. sqlcheck's from_data re-runs the
query on a thinned seed, so a typed-in number fails. Each typical wrong number has its own nudge,
and no message prints the answer.
Keys are matched like result cells, so "85" also catches 85.0 and the text '85.0'.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

QUESTION = {
    # 3 of the 20 customers have no email.
    "rows": [(15,)],
    "columns": ("the percentage",),
    "sources": (None,),
    "ordered": False,
    "too_many": "the answer is one number for the whole table: leave out GROUP BY",
    "too_few": "the answer is one row: work it out over the whole customers table",
    "wrong_rows": "divide the number of customers with no email by the number of customers, and multiply by 100.0",
    # A typed-in number fails: the answer must change when half the rows are gone.
    "from_data": True,
    "nudges": {
        "3": "that's how many customers have no email, a count: divide it by the number of customers and multiply by 100.0 for a percentage",
        "0.15": "that's a fraction of 1: multiply by 100.0 for a percentage",
        "0": "dividing one whole number by another drops the remainder: start with 100.0 so the sum keeps its decimals",
        "85": "that's the completeness rate, the share that do have an email: the rule's bad rows are the ones with none",
        "100": "100 means every customer counted as missing. COUNT counts every value that isn't NULL, and a comparison is never NULL (false counts too), so COUNT(email IS NULL) counts every row; and a WHERE email IS NULL leaves COUNT(*) only the missing ones. Count the missing ones with SUM(email IS NULL), over the whole table",
        "17": "that's how many customers do have an email: the percentage needs the ones with none, divided by all of them",
        "20": "that's every customer: the percentage needs the ones with no email, divided by all of them",
    },
}

sqlcheck.main_query("query.sql", "cafe.sql", QUESTION)
