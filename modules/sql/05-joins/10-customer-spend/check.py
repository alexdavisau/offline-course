"""Checks one question of the customer-spend project, named by the first argument (q1, q2, q3).

spend.sql holds three queries, each under its "-- Question N" comment line. The shared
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

SPEND = "spend.sql"

# (name, spend) for each of the 19 customers who have ordered; the two Sam Lees are
# customer 3 (82.0) and customer 10 (54.5).
SPENDS = [
    ("Mia Thompson", 52.5),
    ("Oliver Nguyen", 46.0),
    ("Sam Lee", 82.0),
    ("Aisha Rahman", 98.5),
    ("Jack O'Brien", 35.0),
    ("Priya Natarajan", 84.0),
    ("Lucas Rossi", 22.0),
    ("Grace Kim", 80.0),
    ("Noah Williams", 15.0),
    ("Sam Lee", 54.5),
    ("Chloe Martin", 31.0),
    ("Ethan Brown", 97.5),
    ("Zara Ali", 38.5),
    ("Leo Fischer", 43.0),
    ("Ruby Walker", 19.0),
    ("Hamish Campbell", 90.0),
    ("Isla Chen", 107.5),
    ("Mateo Garcia", 59.5),
    ("Hana Sato", 46.0),
]

# The walk-in orders, grouped together as one row with no name, total 182.5.
WALK_INS = "walk-in orders have no customer, so leave them out"

QUESTIONS = {
    "1": {
        "rows": SPENDS,
        "columns": ("name", "spend"),
        # NULL is allowed in the name column so a walk-in row reaches the row-count nudge.
        "sources": ("SELECT name FROM customers UNION ALL SELECT NULL", None),
        "ordered": False,
        "too_many": "one row per customer who has ordered: leave out walk-in orders (no customer) and customers with no orders, so an inner join from orders is enough",
        "too_few": "every customer who has ordered needs a row: two customers share a name, so group by the key, and this question doesn't need addresses",
        "wrong_rows": "a line's cost is quantity times price: check each JOIN has an ON matching its key, and leave addresses out",
        "nudges": {("NULL", "182.5"): WALK_INS, ("182.5", "NULL"): WALK_INS},
        "aliases": ("name", "spend"),
    },
    "2": {
        "rows": [(20, "Tom Davies")],
        "columns": ("customer_id", "name"),
        "sources": ("SELECT customer_id FROM customers", "SELECT name FROM customers"),
        "ordered": False,
        "too_many": "keep only customers with no order at all",
        "too_few": "a customer who has never ordered has no partner in orders: keep every customer with LEFT JOIN, then the ones whose order side is empty",
        "wrong_rows": "keep only customers with no order at all",
        "aliases": ("customer_id", "name"),
    },
    "3": {
        "rows": [
            ("Camperdown", 1),
            ("Enmore", 1),
            ("Glebe", 3),
            ("Marrickville", 2),
            ("Newtown", 2),
        ],
        "columns": ("suburb", "members"),
        "sources": ("SELECT suburb FROM addresses", None),
        "ordered": False,
        "too_many": "only home addresses count, and only customers who exist in customers, and every JOIN needs an ON",
        "too_few": "every suburb with a home address of a real customer needs a row: kind is spelt 'home', in lower case",
        "wrong_rows": "count the different customers in each suburb, taking the suburb from the home address",
        "nudges": {
            ("Marrickville", "3"): "one customer's home address is stored twice, so count different customers, not rows",
            ("3", "Marrickville"): "one customer's home address is stored twice, so count different customers, not rows",
        },
        "aliases": ("suburb", "members"),
    },
}

sqlcheck.main(SPEND, "cafe.sql", QUESTIONS)
