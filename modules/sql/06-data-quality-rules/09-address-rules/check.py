"""Checks one question of the address-rules project, named by the first argument (q1 to q4).

rules.sql holds four queries, each under its "-- Question N" comment line. The shared
sqlcheck helper (modules/sql/_lib/sqlcheck.py) finds the query for one question, runs it on a
fresh copy of the café data, and compares the rows with the answer. Here is only what is
particular to this project: the questions, the column names they ask for, and the nudges.
Question 4 is the stretch goal (optional = true in lesson.md).

Prints one {"fail": "..."} line per problem (none means the goal is met) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

RULES = "rules.sql"

QUESTIONS = {
    "1": {
        # 9 is outside the range, 12 is the wrong shape, 14 has no postcode.
        "rows": [(9, "3000"), (12, "20500"), (14, None)],
        "columns": ("address_id", "postcode"),
        "sources": ("SELECT address_id FROM addresses", "SELECT postcode FROM addresses"),
        "ordered": False,
        "too_many": "the range includes both ends, '2000' and '2999', so a postcode on an end is good: NOT BETWEEN gets the ends right",
        "too_few": "a postcode can break this rule three ways, so join three tests with OR: missing, not exactly four digits, or outside the range. NOT BETWEEN and NOT GLOB skip a missing postcode, so test for it too",
        "wrong_rows": "keep the addresses whose postcode is missing, isn't exactly four digits, or is outside '2000' to '2999'",
        "aliases": ("address_id", "postcode"),
        "from_data": True,
    },
    "2": {
        "rows": [("Ethan Brown", "home", 2)],
        "columns": ("name", "kind", "copies"),
        "sources": ("SELECT name FROM customers", "SELECT kind FROM addresses", None),
        "ordered": False,
        "too_many": "keep only the groups with more than one row, group by the customer's key and the kind together (two different customers can share a name), and check the JOIN has an ON matching each address to its customer",
        "too_few": "each customer and kind that appear together more than once needs a row: group by the customer's key and the kind, joined to customers for the name",
        "wrong_rows": "group by the customer's key and the kind together, and count the rows in each group",
        "aliases": ("name", "kind", "copies"),
        "from_data": True,
    },
    "3": {
        # 11's customer doesn't exist; 6 is a home address in another suburb.
        "rows": [(6, 7), (11, 25)],
        "columns": ("address_id", "customer_id"),
        "sources": ("SELECT address_id FROM addresses", "SELECT customer_id FROM addresses"),
        "ordered": False,
        "too_many": "only a home address has to match the customer's suburb: test the kind in WHERE, beside the suburb test, and check the JOIN has an ON matching each address to its customer",
        "too_few": "an address can break this rule two ways, so join the tests with OR: its customer doesn't exist, or it's a home address in a different suburb. An inner join drops the address with no customer, so keep every address with LEFT JOIN",
        "wrong_rows": "keep the addresses whose customer doesn't exist, and the home addresses whose suburb differs from the customer's",
        "aliases": ("address_id", "customer_id"),
        "from_data": True,
        # The rows are ids, not counts: the rows wording, like the other three questions.
        "from_data_message": sqlcheck.FROM_DATA_ROWS,
    },
    "4": {
        "rows": [("holiday",)],
        "columns": ("kind",),
        "sources": ("SELECT kind FROM addresses",),
        "ordered": False,
        "too_many": "show each kind once, and only the kinds that aren't home, work or postal",
        "too_few": "the allowed kinds are home, work and postal: show the kinds in use that aren't one of them",
        "wrong_rows": "the allowed kinds are home, work and postal: show the kinds in use that aren't one of them",
        "aliases": ("kind",),
        "from_data": True,
    },
}

sqlcheck.main(RULES, "cafe.sql", QUESTIONS)
