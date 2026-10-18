"""Checks one question of the monthly-pack project, named by the first argument (q1, q2, q3).

pack.sql holds three queries, each under its "-- Question N" comment line. The shared sqlcheck
helper (modules/sql/_lib/sqlcheck.py) finds the query for one question, runs it on a fresh copy of
the café data, and compares the rows with the answer. Any correct query passes: the Try it asks
for readable CTEs, and the check never requires WITH.

Every question uses from_data: once the rows are right, the query is run again with every second
row of every table deleted, and a result that doesn't change fails. All three right results
change on the thinned seed (checked when the project was written), so typed-in rows fail.

Prints one {"fail": "..."} line per problem (none means the goal is met) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

PACK = "pack.sql"

NOT_IN = (
    "if you used NOT IN: five food order lines are walk-ins, with no customer_id, and a NULL in "
    "the list makes NOT IN unknown for everyone, so use NOT EXISTS. If you used NOT EXISTS, tie "
    "its inner query to each customer (o.customer_id = c.customer_id)"
)

# A comparison with a number literal, either way round (sales > 143.2, 143.2 < sales), also when
# the number is wrapped or signed (> (143.2), > +143.2, > (SELECT 143.2), (143.2) < sales) or is
# the low end of a BETWEEN. No correct Q2 compares with a number: the average must come from the
# data, in a subquery or a CTE. LIMIT 5 and ROUND(sales, 1) aren't comparisons, so they pass.
NUMBER = r"[+-]?\d+(?:\.\d+)?"
TYPED_AVERAGE = (
    r"(?:[<>]=?|\bbetween\b)[\s(+]*(?:select\b[\s(+]*)?-?\d"
    rf"|(?<![\w.]){NUMBER}\s*[<>]"
    rf"|\(\s*(?:select\s+)?{NUMBER}\s*\)\s*[<>]"
)

QUESTIONS = {
    "1": {
        # No ties: each suburb's top spend belongs to one customer. Glebe's Sam Lee is customer 10.
        "rows": [
            ("Camperdown", "Hana Sato", 46.0),
            ("Enmore", "Aisha Rahman", 98.5),
            ("Erskineville", "Mateo Garcia", 59.5),
            ("Glebe", "Sam Lee", 54.5),
            ("Marrickville", "Ethan Brown", 97.5),
            ("Newtown", "Isla Chen", 107.5),
            ("Stanmore", "Hamish Campbell", 90.0),
        ],
        "columns": ("suburb", "name", "spend"),
        # customers.suburb holds NULLs, so a no-suburb row passes the column test and reaches
        # the row-count nudge.
        "sources": ("SELECT suburb FROM customers", "SELECT name FROM customers", None),
        "ordered": False,
        "too_many": "keep one row per suburb, its top spender. Two customers have no suburb: a missing suburb isn't a suburb, so leave them out",
        "too_few": "every suburb with a customer who has ordered needs its top spender: find each suburb's top spend first, then the customer who has it",
        "wrong_rows": "a line's cost is quantity times price; find each suburb's top spend first, then the customer who has it",
        "aliases": ("suburb", "name", "spend"),
        "from_data": True,
    },
    "2": {
        # The average of the seven suburb totals is 143.214...; Glebe (143.5) is the edge row.
        "rows": [
            ("Newtown", 226.0),
            ("Marrickville", 179.5),
            ("Stanmore", 174.0),
            ("Glebe", 143.5),
        ],
        "columns": ("suburb", "sales"),
        "sources": ("SELECT suburb FROM customers", None),
        "ordered": False,
        "too_many": "compare each suburb's total with the average of the suburb totals, not with the average customer",
        "too_few": "keep every suburb whose total is more than the average of the suburb totals: check that each total adds quantity times price over all its customers' lines",
        "wrong_rows": "a suburb's sales are the total of quantity times price over the order lines of the customers who live there",
        "aliases": ("suburb", "sales"),
        # from_data alone misses a typed-in average: the suburb totals change on the thinned
        # seed, so "sales > 143.2" changes too. The comparison itself must not be a number.
        "forbid": [(TYPED_AVERAGE, "work the average of the suburb totals out in the query, with a subquery or a CTE, rather than typing a number in")],
        "from_data": True,
    },
    "3": {
        "rows": [
            (5, "Jack O'Brien"),
            (10, "Sam Lee"),
            (13, "Zara Ali"),
            (15, "Ruby Walker"),
        ],
        "columns": ("customer_id", "name"),
        "sources": ("SELECT customer_id FROM customers", "SELECT name FROM customers"),
        "ordered": False,
        "too_many": "only customers who have ordered something count here, and one food order rules a customer out (the category is spelt 'food', in lower case)",
        "too_few": NOT_IN,
        "wrong_rows": "keep the customers who have an order, but no order for an item whose category is 'food'",
        "aliases": ("customer_id", "name"),
        "from_data": True,
    },
}

sqlcheck.main(PACK, "cafe.sql", QUESTIONS)
