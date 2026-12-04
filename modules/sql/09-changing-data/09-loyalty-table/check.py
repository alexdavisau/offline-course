"""Checks one goal of the loyalty-table project, named by the first argument.

loyalty.sql is run whole on a fresh copy of the café data by sqlcheck.main_state (statement by
statement, as Run does), then the loyalty table it left is tested. Every goal except the table's
rules also runs the file again with two new customers added beforehand: 21 (with an email, one
order of 6 avocado toasts, $96: 960 points, gold) and 22 (no email, one flat white). Statements
that work their rows out from the data follow them; rows typed in don't.

Prints one {"fail": "..."} line per problem (none means the goal is met) and always exits 0.
"""

import os
import re
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

# Members after every step: customers who have ordered and have an email (10 points a dollar).
MEMBERS = [
    (1, 525, "silver"),
    (2, 460, "bronze"),
    (3, 820, "silver"),
    (5, 350, "bronze"),
    (6, 840, "silver"),
    (7, 220, "bronze"),
    (8, 800, "silver"),
    (9, 150, "bronze"),
    (10, 545, "silver"),
    (12, 975, "gold"),
    (13, 385, "bronze"),
    (14, 430, "bronze"),
    (15, 190, "bronze"),
    (16, 900, "gold"),
    (17, 1075, "gold"),
    (19, 460, "bronze"),
]

NEW_CUSTOMERS = (
    "INSERT INTO customers (customer_id, name, suburb, email, joined) VALUES"
    " (21, 'Kiri Walsh', 'Annandale', 'kiri.w@example.com', '2026-03-10'),"
    " (22, 'Remy Okafor', 'Glebe', NULL, '2026-03-11');"
    "INSERT INTO orders (customer_id, item_id, quantity, ordered_at, paid_by) VALUES"
    " (21, 15, 6, '2026-03-15 15:30', 'card'),"
    " (22, 1, 1, '2026-03-15 15:40', 'card');"
)

TYPED = "the check adds two new customers with orders first, and your table must follow them"

# A member with no orders gets NULL points from step 3, which the NOT NULL rule refuses: Tom
# Davies (customer 20) when step 2 loads every customer. A walk-in's NULL customer_id, put into
# an INTEGER PRIMARY KEY, takes the next free number, which then clashes with a real customer's.
ERRORS = [
    (
        r"NOT NULL constraint failed: loyalty\.points",
        "a member with no orders gets no points, and the table refuses that. Load only customers "
        "who have ordered (take them from orders), leaving out the walk-in orders, which have no customer_id",
    ),
    (
        r"UNIQUE constraint failed: loyalty\.customer_id",
        "two rows got the same customer_id. Load one row per customer (DISTINCT, or GROUP BY), and "
        "leave out the walk-in orders: a NULL key is given the next free number, which clashes later",
    ),
]

INSERT = "INSERT INTO loyalty (customer_id, points, tier) VALUES "

# Members with an email: the ones step 5 keeps. The points and tiers goals look only at them, so
# they hold whether or not step 5 has been written yet.
WITH_EMAIL = " WHERE customer_id IN (SELECT customer_id FROM customers WHERE email IS NOT NULL)"

GOALS = {
    "table": {
        "errors": ERRORS,
        "tests": [
            {
                "rows": "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table' AND lower(name) = 'loyalty'",
                "want": [(1,)],
                "fail": "there's no table called loyalty yet: make it in step 1",
            },
            {
                "accepts": INSERT + "(99, 0, 'bronze')",
                "fail": "loyalty refused a good row (99, 0, 'bronze'): check its columns are customer_id, points and tier",
            },
            {
                "rejects": INSERT + "(98, 0, 'bronze'), (98, 5, 'bronze')",
                "fail": "loyalty took two rows for the same customer: make customer_id the key",
            },
            {
                "rejects": INSERT + "(97, NULL, 'bronze')",
                "fail": "loyalty took a row with no points: points must always be there",
            },
            {
                "rejects": INSERT + "(96, -10, 'bronze')",
                "fail": "loyalty took negative points: points can never go below 0",
            },
            {
                "rejects": INSERT + "(95, 0, NULL)",
                "fail": "loyalty took a row with no tier: tier must always be there",
            },
        ],
    },
    "loaded": {
        "errors": ERRORS,
        "tests": [
            {
                "rows": "SELECT COUNT(*) FROM loyalty WHERE customer_id IS NULL",
                "want": [(0,)],
                "fail": "loyalty has a member with no customer_id: walk-in orders have no customer, so leave them out of step 2 (WHERE customer_id IS NOT NULL)",
            },
            {
                "rows": "SELECT COUNT(*) FROM loyalty WHERE customer_id NOT IN (SELECT customer_id FROM customers)",
                "want": [(0,)],
                "fail": "loyalty has a row whose customer_id isn't a customer: walk-in orders have no customer_id, so leave them out of step 2",
            },
            {
                "rows": "SELECT COUNT(*) FROM loyalty WHERE customer_id NOT IN (SELECT customer_id FROM orders WHERE customer_id IS NOT NULL)",
                "want": [(0,)],
                "fail": "only customers who have ordered something are members: load step 2 from orders, not from all of customers",
            },
            {
                "rows": "SELECT customer_id FROM loyalty WHERE customer_id IN (SELECT customer_id FROM customers WHERE email IS NOT NULL)",
                "want": [(m[0],) for m in MEMBERS],
                "fail": "every customer who has ordered should be loaded in step 2, once each",
            },
        ],
        "also": [
            {
                "before": NEW_CUSTOMERS,
                "tests": [{"rows": "SELECT COUNT(*) FROM loyalty WHERE customer_id = 21", "want": [(1,)]}],
                "fail": "load the members from the orders with INSERT ... SELECT, rather than typing them in: " + TYPED,
            }
        ],
    },
    "points": {
        "errors": ERRORS,
        "tests": [
            {
                "rows": "SELECT customer_id, points FROM loyalty" + WITH_EMAIL,
                "want": [(m[0], m[1]) for m in MEMBERS],
                "fail": "each member's points should be 10 for every dollar they've spent, a line's cost being quantity times price (only their own orders count)",
            },
        ],
        "also": [
            {
                "before": NEW_CUSTOMERS,
                "tests": [{"rows": "SELECT points FROM loyalty WHERE customer_id = 21", "want": [(960,)]}],
                "fail": "work the points out from the orders, rather than typing them in: " + TYPED,
            }
        ],
    },
    "tiers": {
        "errors": ERRORS,
        "tests": [
            {
                "rows": "SELECT COUNT(*) FROM loyalty WHERE tier NOT IN ('bronze', 'silver', 'gold')",
                "want": [(0,)],
                "fail": "every tier should be bronze, silver or gold, spelt in lower case",
            },
            {
                "rows": "SELECT COUNT(*) FROM loyalty WHERE points = 900 AND tier <> 'gold'",
                "want": [(0,)],
                "fail": "gold starts at 900 points, so a member on exactly 900 is gold: check >= rather than >",
            },
            {
                "rows": "SELECT customer_id, tier FROM loyalty" + WITH_EMAIL,
                "want": [(m[0], m[2]) for m in MEMBERS],
                "fail": "check the tiers: gold for 900 points or more, silver for 500 to 899, bronze below 500 (set them after the points are awarded)",
            },
        ],
        "also": [
            {
                "before": NEW_CUSTOMERS,
                "tests": [{"rows": "SELECT tier FROM loyalty WHERE customer_id = 21", "want": [("gold",)]}],
                "fail": "set the tiers from the points, rather than member by member: " + TYPED,
            }
        ],
    },
    "removed": {
        "errors": ERRORS,
        "tests": [
            {
                "rows": "SELECT COUNT(*) FROM loyalty WHERE customer_id IN (SELECT customer_id FROM customers WHERE email IS NULL)",
                "want": [(0,)],
                "fail": "members with no email on file are still in loyalty: delete them in step 5",
            },
            {
                "rows": "SELECT COUNT(*) FROM loyalty",
                "want": [(len(MEMBERS),)],
                "fail": "only the members with no email should go: every member with an email on file stays",
            },
        ],
        "also": [
            {
                "before": NEW_CUSTOMERS,
                "tests": [{"rows": "SELECT COUNT(*) FROM loyalty WHERE customer_id = 22", "want": [(0,)]}],
                "fail": "pick the members to delete by their missing email, rather than by id: " + TYPED,
            }
        ],
    },
}

WITH_CHANGE = re.compile(r"\b(insert|replace)\s+(?:or\s+\w+\s+)?into\b|\b(update)\s+(?:or\s+\w+\s+)?\w+\s+set\b|\b(delete)\s+from\b", re.IGNORECASE)
BEGIN = re.compile(r"^\s*begin\b", re.IGNORECASE)
END = re.compile(r"^\s*(commit|end)\b", re.IGNORECASE)
OUTSIDE = "the transaction should hold steps 2 to 5: put BEGIN before step 2's INSERT and COMMIT after step 5's DELETE"


def change_kind(sql):
    """The kind of change a statement makes to rows (insert, update, delete or replace, with a
    WITH ... in front included), or None. Words inside quotes don't count."""
    code = sqlcheck.code_and_literals(sql)[0].strip()
    first = re.match(r"(\w+)", code)
    if not first:
        return None
    word = first.group(1).lower()
    # REPLACE INTO adds rows, as INSERT does (INSERT OR REPLACE is an insert too).
    if word in ("insert", "replace"):
        return "insert"
    if word in ("update", "delete"):
        return word
    if word == "with":
        # The statement after the WITH: a function such as replace(...) in a
        # SELECT isn't a change.
        found = WITH_CHANGE.search(code)
        if not found:
            return None
        kind = next(g for g in found.groups() if g).lower()
        return "insert" if kind == "replace" else kind
    return None


def transaction_failure(text):
    """The fail line for the stretch goal, or None: one BEGIN ... COMMIT (or END) that holds every
    INSERT, UPDATE and DELETE in the file, step 2's INSERT and step 5's DELETE among them. A change
    left outside it, or the steps split over two transactions, doesn't count."""
    inside, seen_begin, outside = False, False, False
    blocks, current = [], None
    for sql in sqlcheck.statements(text):
        code = sqlcheck.code_and_literals(sql)[0]
        if BEGIN.match(code):
            inside, seen_begin, current = True, True, set()
        elif END.match(code) and inside:
            if current:
                blocks.append(current)
            inside, current = False, None
        else:
            kind = change_kind(sql)
            if kind and inside:
                current.add(kind)
            elif kind:
                outside = True
    if not seen_begin:
        return "start a transaction with BEGIN before step 2"
    if inside:
        return "finish the transaction with COMMIT after step 5"
    if len(blocks) > 1:
        return "steps 2 to 5 should be in one transaction, not several: one BEGIN before step 2 and one COMMIT after step 5"
    if outside or not blocks or not {"insert", "delete"} <= blocks[0]:
        return OUTSIDE
    return None


if len(sys.argv) > 1 and sys.argv[1] == "transaction":
    text, failure = sqlcheck.read_work("loyalty.sql")
    if text is not None:
        failure = sqlcheck.state_goal({"tests": []}, text, sqlcheck.read_seed("cafe.sql")) or transaction_failure(text)
    sqlcheck.finish(failure)

sqlcheck.main_state("loyalty.sql", "cafe.sql", GOALS)
