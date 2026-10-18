"""Checks the freshness lesson: query.sql is one query, graded whole by sqlcheck.main_query.

The answer is a single number, which a learner could type in. sqlcheck's from_data re-runs the
query on a thinned seed, so a typed-in number fails. Each typical wrong number has its own nudge,
and no message prints the answer. A query that uses
today's real date ('now') fails whatever it returns: its answer changes every day.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

QUESTION = {
    # The newest joined date is 2026-03-01: 15 days before 2026-03-16.
    "rows": [(15,)],
    "columns": ("the age in days",),
    "sources": (None,),
    "ordered": False,
    "too_many": "the answer is one number for the whole table: leave out GROUP BY",
    "too_few": "the answer is one row: work it out over the whole customers table",
    "wrong_rows": "subtract the day number of the newest joined date from the day number of '2026-03-16'",
    # A typed-in number fails: the answer must change when half the rows are gone.
    "from_data": True,
    "forbid": [(r"\bnow\b", "your answer depends on today's real date, so it changes every day: use the fixed date '2026-03-16'")],
    "nudges": {
        "-15": "that's a negative age: subtract the newest date from '2026-03-16', not '2026-03-16' from the newest date",
        "395": "that's the age of the oldest customer's joining date: the newest row has the latest date",
        "0": "subtracting dates as text doesn't count the days between them: turn each date into a day number with julianday first",
    },
}

sqlcheck.main_query("query.sql", "cafe.sql", QUESTION)
