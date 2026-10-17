"""Checks the null-rate lesson: query.sql is one query, graded whole by sqlcheck.main_query.

The answer is a single number, so sql_rows would print it in its "missing row" line. sqlcheck
never prints the answer; instead each typical wrong number has its own nudge. Keys are matched
like result cells, so "85" also catches 85.0.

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
    "require": [(r"\bfrom\b", "work it out from the data, don't type the number in")],
    "nudges": {
        "3": "that's how many customers have no email, a count: divide it by the number of customers and multiply by 100.0 for a percentage",
        "0.15": "that's a fraction of 1: multiply by 100.0 for a percentage",
        "0": "dividing one whole number by another drops the remainder: start with 100.0 so the sum keeps its decimals",
        "85": "that's the percentage of customers who do have an email: the rule's bad rows are the ones with none",
        "100": "a WHERE keeps only the customers with no email, so COUNT(*) no longer counts every customer: count the missing ones inside the SELECT with SUM(email IS NULL)",
        "17": "that's how many customers do have an email: the percentage needs the ones with none, divided by all of them",
        "20": "that's every customer: the percentage needs the ones with no email, divided by all of them",
    },
}

sqlcheck.main_query("query.sql", "cafe.sql", QUESTION)
