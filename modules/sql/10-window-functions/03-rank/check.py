"""Checks the rank lesson: query.sql is one query, graded whole by sqlcheck.main_query.

The rows are the 11 customers with 6 or more order lines, ranked by their count with RANK, so
the ties share a place and the next place skips. DENSE_RANK and ROW_NUMBER each give a row that
has its own nudge.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

RANK_NOT_DENSE = "tied customers share a place, and the next place skips past them, as RANK does (DENSE_RANK doesn't skip)"
NOT_ROW_NUMBER = "customers with the same number of order lines should share a place: RANK gives ties the same number, ROW_NUMBER doesn't"

QUESTION = {
    "rows": [
        (12, "Ethan Brown", 10, 1),
        (4, "Aisha Rahman", 10, 1),
        (17, "Isla Chen", 8, 3),
        (10, "Sam Lee", 7, 4),
        (6, "Priya Natarajan", 7, 4),
        (3, "Sam Lee", 7, 4),
        (19, "Hana Sato", 6, 7),
        (18, "Mateo Garcia", 6, 7),
        (16, "Hamish Campbell", 6, 7),
        (8, "Grace Kim", 6, 7),
        (2, "Oliver Nguyen", 6, 7),
    ],
    "columns": ("customer_id", "name", "order_lines", "place"),
    "sources": ("SELECT customer_id FROM customers", "SELECT name FROM customers", None, None),
    "ordered": False,
    "too_many": "keep only the customers with 6 or more order lines (6 itself counts), one row each",
    "too_few": "keep every customer with 6 or more order lines (6 itself counts), grouping by customer_id: two customers share a name",
    "wrong_rows": "place 1 is the customer with the most order lines, and tied customers share a place",
    "nudges": {
        (17, "Isla Chen", 8, 2): RANK_NOT_DENSE,
        (10, "Sam Lee", 7, 3): RANK_NOT_DENSE,
        (12, "Ethan Brown", 10, 2): NOT_ROW_NUMBER,
        (4, "Aisha Rahman", 10, 2): NOT_ROW_NUMBER,
        (12, "Ethan Brown", 10, 10): "place 1 is the most order lines: put DESC in the OVER brackets",
        (4, "Aisha Rahman", 10, 10): "place 1 is the most order lines: put DESC in the OVER brackets",
    },
}

sqlcheck.main_query("query.sql", "cafe.sql", QUESTION)
