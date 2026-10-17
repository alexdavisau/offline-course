"""Checks one question of the contact-sheet project, named by the first argument (q1, q2, q3).

sheet.sql holds three queries, each under its "-- Question N" comment line. The shared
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

SHEET = "sheet.sql"

QUESTIONS = {
    "1": {
        "rows": [
            ("Mia Thompson", "mia.t@example.com"),
            ("Oliver Nguyen", "oliver.nguyen@example.net"),
            ("Sam Lee", "sam.lee@example.com"),
            ("Aisha Rahman", "no email"),
            ("Jack O'Brien", "jack.ob@example.com"),
            ("Priya Natarajan", "priya.n@example.com"),
            ("Lucas Rossi", "lucas.rossi@example.net"),
            ("Grace Kim", "grace.kim@example.com"),
            ("Noah Williams", "noah.w@example.com"),
            ("Sam Lee", "samlee88@example.net"),
            ("Chloe Martin", "no email"),
            ("Ethan Brown", "ethan.brown@example.com"),
            ("Zara Ali", "zara.ali@example.com"),
            ("Leo Fischer", "leo.f@example.net"),
            ("Ruby Walker", "ruby.walker@example.com"),
            ("Hamish Campbell", "hamish.c@example.com"),
            ("Isla Chen", "isla.chen@example.net"),
            ("Mateo Garcia", "no email"),
            ("Hana Sato", "hana.sato@example.com"),
            ("Tom Davies", "tom.davies@example.net"),
        ],
        "columns": ("name", "contact"),
        "sources": ("SELECT name FROM customers", None),
        "ordered": False,
        "too_many": "show each customer once",
        "too_few": "every customer should appear, including the ones with no email",
        "wrong_rows": "contact is the email in small letters, or 'no email' where it is NULL",
        "aliases": ("contact",),
    },
    "2": {
        "rows": [
            (1, "2026-03-02", "walk-in x4"),
            (2, "2026-03-02", "walk-in x3"),
            (16, "2026-03-04", "walk-in x1"),
            (22, "2026-03-04", "walk-in x1"),
            (31, "2026-03-05", "walk-in x1"),
            (40, "2026-03-06", "walk-in x1"),
            (62, "2026-03-09", "walk-in x3"),
            (69, "2026-03-10", "walk-in x3"),
            (81, "2026-03-11", "walk-in x1"),
            (88, "2026-03-11", "walk-in x1"),
            (116, "2026-03-15", "walk-in x3"),
            (124, "2026-03-15", "walk-in x2"),
        ],
        "columns": ("order_id", "day", "note"),
        "sources": ("SELECT order_id FROM orders", None, None),
        "ordered": False,
        "too_many": "keep only the orders with no customer",
        "too_few": "a missing value is tested with IS NULL, not = NULL",
        "wrong_rows": "day is the date only, and note is 'walk-in x' followed by the quantity",
        "aliases": ("day", "note"),
    },
    "3": {
        "rows": [
            ("Ruby Walker", "unknown", "2025-12-06"),
            ("Hamish Campbell", "Stanmore", "2026-01-12"),
            ("Isla Chen", "Newtown", "2026-01-28"),
            ("Mateo Garcia", "Erskineville", "2026-02-09"),
            ("Hana Sato", "Camperdown", "2026-02-23"),
        ],
        "columns": ("name", "suburb", "joined"),
        "sources": ("SELECT name FROM customers", None, "SELECT joined FROM customers"),
        "ordered": False,
        "too_many": "keep only the members who joined from 1 December 2025 to 28 February 2026",
        "too_few": "both end days are included: check the edges of your date range",
        "wrong_rows": "show 'unknown' where the suburb isn't recorded",
        "aliases": ("suburb",),
    },
}

sqlcheck.main(SHEET, "cafe.sql", QUESTIONS)
