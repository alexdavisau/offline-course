"""Checks the create-table lesson: script.sql is run whole on a fresh copy of the café data by
sqlcheck.main_state, then the table it made is looked at through pragma_table_info.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402


def column(name, kind, key=False):
    """A probe that finds one row when suppliers has that column with that type."""
    pk = " AND pk = 1" if key else ""
    return f"SELECT 1 FROM pragma_table_info('suppliers') WHERE lower(name) = '{name}' AND upper(type) = '{kind}'{pk}"

GOALS = {
    "q1": {
        "tests": [
            {
                "rows": "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table' AND lower(name) = 'suppliers'",
                "want": [(1,)],
                "fail": "there's no table called suppliers yet: CREATE TABLE suppliers (...), with its columns in the brackets",
            },
            {
                "rows": "SELECT lower(name) FROM pragma_table_info('suppliers')",
                "want": [("supplier_id",), ("name",), ("phone",), ("delivery_fee",)],
                "fail": "suppliers should have exactly four columns: supplier_id, name, phone and delivery_fee (check the spelling)",
            },
            {
                "rows": column("supplier_id", "INTEGER", key=True),
                "want": [(1,)],
                "fail": "make supplier_id the key: give it the type INTEGER PRIMARY KEY",
            },
            {
                "rows": column("phone", "TEXT"),
                "want": [(1,)],
                "fail": "a phone number is text: it starts with 0, and nobody does sums with it",
            },
            {
                "rows": column("delivery_fee", "REAL"),
                "want": [(1,)],
                "fail": "delivery_fee holds dollars and cents, so it needs the type for numbers with a decimal point",
            },
            {
                "rows": column("name", "TEXT"),
                "want": [(1,)],
                "fail": "a supplier's name is words: give name the type TEXT",
            },
        ]
    }
}

sqlcheck.main_state("script.sql", "cafe.sql", GOALS)
