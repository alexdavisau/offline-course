"""Checks one question of the cafe-report project, named by the first argument (q1, q2, q3).

report.sql holds three queries, each under its "-- Question N" comment line. This finds
the query for one question, runs it on a fresh copy of the café data, and compares the
rows with the answer. Cells are compared as text, the way sql_rows does it: NULL is
"NULL", and 16.0 matches 16. Columns may come in any order, since the questions don't
fix it. Rows must be in order only where the question asks for an order.

Prints one {"fail": "..."} line per problem (none means the goal is met) and always exits 0.
"""

import itertools
import json
import os
import re
import sqlite3
import sys

REPORT = "report.sql"
MARKER = re.compile(r"^\s*--\s*question\s*([1-3])\b", re.IGNORECASE)

# For each question: the rows, whether their order matters, and nudges for wrong answers.
QUESTIONS = {
    "1": {
        "rows": [
            ("Blueberry muffin", 5),
            ("Nan's banana bread", 6.5),
            ("Almond croissant", 7),
            ("Ham and cheese croissant", 8.5),
            ("Bacon and egg roll", 12.5),
            ("Avocado toast", 16),
        ],
        "columns": ("name", "price"),
        "sources": ("SELECT name FROM items", "SELECT price FROM items"),
        "ordered": True,
        "too_many": "keep only the food items with WHERE",
        "too_few": "there are 6 food items: check the text in your WHERE",
        "order": "cheapest first",
    },
    "2": {
        "rows": [
            ("Fresh orange juice", 6.5),
            ("Lemon lime bitters", 6),
            ("Nan's banana bread", 6.5),
            ("Blueberry muffin", 5),
        ],
        "columns": ("name", "price"),
        "sources": ("SELECT name FROM items", "SELECT price FROM items"),
        "ordered": False,
        "too_many": "\"less than $7\" leaves out $7 itself, and AND is worked out before OR, so brackets may help",
        "too_few": "check each condition in your WHERE, and that 'cold drinks' is spelt exactly",
    },
    "3": {
        "rows": [
            (124, "2026-03-15 14:48"),
            (123, "2026-03-15 14:09"),
            (122, "2026-03-15 12:41"),
            (121, "2026-03-15 11:26"),
            (120, "2026-03-15 10:24"),
        ],
        "columns": ("order_id", "ordered_at"),
        "sources": ("SELECT order_id FROM orders", "SELECT ordered_at FROM orders"),
        "ordered": True,
        "too_many": "keep just five with LIMIT",
        "too_few": "the question asks for five",
        "order": "newest first",
        "wrong_rows": "sort newest first, then keep five",
    },
}

failures = []


def fail(msg):
    failures.append(msg)


def report():
    for msg in failures:
        print(json.dumps({"fail": msg}))
    sys.exit(0)


def cell(v):
    if v is None:
        return "NULL"
    if isinstance(v, float) and v.is_integer():
        return str(int(v))
    return str(v)


def show(row):
    return "(" + ", ".join(row) + ")"


def sections(text):
    """{question number: the text under its marker line}, for every marker found."""
    found = {}
    current = None
    for line in text.splitlines():
        m = MARKER.match(line)
        if m:
            current = m.group(1)
            found.setdefault(current, [])
        elif current is not None:
            found[current].append(line)
    return {n: "\n".join(lines) for n, lines in found.items()}


def has_sql(text):
    """True when text holds something besides spaces, -- comments and /* */ comments."""
    text = re.sub(r"/\*.*?(\*/|$)", " ", text, flags=re.DOTALL)
    for line in text.splitlines():
        s = line.strip()
        if s and not s.startswith("--"):
            return True
    return False


def statements(text):
    """The real statements in text: pieces ending in ; (or the end), skipping empty ones like ;;"""
    out = []
    buf = ""
    for piece in text.split(";"):
        buf += piece + ";"
        if sqlite3.complete_statement(buf):
            if has_sql(buf.replace(";", " ")):
                out.append(buf)
            buf = ""
    if has_sql(buf.rstrip(";").replace(";", " ")):
        out.append(buf.rstrip(";"))
    return out


def same(actual, want, ordered):
    return actual == want if ordered else sorted(actual) == sorted(want)


def check(n):
    q = QUESTIONS[n]
    label = f"Question {n}"
    path = os.path.join(os.environ["WORK_DIR"], REPORT)
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            text = f.read()
    except FileNotFoundError:
        fail(f"{REPORT} doesn't exist yet")
        return
    parts = sections(text)
    if n not in parts:
        fail(f'the "-- {label}" line is missing from {REPORT}: put it back, with your query under it')
        return
    sql = parts[n]
    if not has_sql(sql):
        fail(f"{label} has no query yet: write it under the \"-- {label}\" line")
        return

    found = statements(sql)
    if len(found) > 1:
        fail(f"{label} should be one query, but there's more than one under it")
        return
    if not found:
        fail(f"{label} has no query yet: write it under the \"-- {label}\" line")
        return
    sql = found[0]

    db = sqlite3.connect(":memory:")
    with open(os.path.join(os.environ["MODULE_DIR"], "_data", "cafe.sql"), encoding="utf-8") as f:
        db.executescript(f.read())
    try:
        cur = db.execute(sql)
    except sqlite3.ProgrammingError as e:
        if "one statement" in str(e):
            fail(f"{label} should be one query, but there's more than one under it")
        else:
            fail(f"{label}: your query failed: {e}")
        return
    except sqlite3.Error as e:
        fail(f"{label}: your query failed: {str(e).splitlines()[0]}")
        return
    if cur.description is None:
        fail(f"{label} has no query yet: write it under the \"-- {label}\" line")
        return
    actual = [tuple(cell(v) for v in r) for r in cur.fetchall()]
    want = [tuple(cell(v) for v in r) for r in q["rows"]]

    cols = len(want[0])
    got_cols = len(cur.description)
    if got_cols != cols:
        fail(f"{label} should show {cols} columns, but your query shows {got_cols}")
        return
    # Columns before rows, judged by values (headers may be aliased): each of the learner's
    # columns must draw its values from the table column the question asks for, in some
    # column order. An empty result fits trivially and falls through to the row advice.
    perms = list(itertools.permutations(range(cols)))
    sources = [{cell(r[0]) for r in db.execute(s)} for s in q["sources"]]
    got = [{r[i] for r in actual} for i in range(cols)]
    if not any(all(got[p[i]] <= sources[i] for i in range(cols)) for p in perms):
        fail(f"{label} should show {' and '.join(q['columns'])}: check which columns you chose")
        return
    if len(actual) != len(want):
        nudge = q["too_many"] if len(actual) > len(want) else q["too_few"]
        word = "row" if len(actual) == 1 else "rows"
        fail(f"{label} returned {len(actual)} {word}, expected {len(want)}: {nudge}")
        return

    # Any column order passes: try each order of the learner's columns.
    for p in perms:
        moved = [tuple(r[i] for i in p) for r in actual]
        if same(moved, want, q["ordered"]):
            return
    for p in perms:
        moved = [tuple(r[i] for i in p) for r in actual]
        if sorted(moved) == sorted(want):
            fail(f"{label} has the right rows in the wrong order: {q['order']}")
            return
    # Wrong rows: name the first one that shouldn't be there, in the learner's column order.
    wanted = {tuple(sorted(r)) for r in want}
    for r in actual:
        if tuple(sorted(r)) not in wanted:
            msg = f"{label} shows the row {show(r)}, which isn't part of the answer"
            if "wrong_rows" in q:
                msg += f": {q['wrong_rows']}"
            fail(msg)
            return
    fail(f"{label} doesn't show the right rows: check which columns you chose")


goal = sys.argv[1] if len(sys.argv) > 1 else ""
if goal in ("q1", "q2", "q3"):
    check(goal[1])
else:
    fail(f"unknown goal '{goal}'")
report()
