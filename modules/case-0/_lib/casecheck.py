"""Case 0's check script: one script, two modes, picked by the first argument.

    casecheck.py rows <clue>     a clue lesson: runs query.sql on a fresh copy of the seed
                                 and compares the rows (any column order, any row order).
    casecheck.py accuse <goal>   one goal of the accusation: reads accusation.sql.

Adapted from modules/sql/01-asking/09-cafe-report/check.py. Cells are compared as text, the
way sql_rows does it: NULL is "NULL" and 16.0 matches 16. Wrong columns are found by their
values (where they came from), never by their names, so an alias never fails correct work.
Nudges are keyed on the wrong result and never print the right answer.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import itertools
import json
import os
import re
import sqlite3
import sys

SEED = os.path.join(os.environ.get("MODULE_DIR", "."), "_data", "boardpack.sql")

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


def has_sql(text):
    """True when text holds something besides spaces, -- comments and /* */ comments."""
    text = re.sub(r"/\*.*?(\*/|$)", " ", text, flags=re.DOTALL)
    for line in text.splitlines():
        s = line.strip()
        if s and not s.startswith("--"):
            return True
    return False


def strip_comments(text):
    text = re.sub(r"/\*.*?(\*/|$)", " ", text, flags=re.DOTALL)
    return "\n".join(line.split("--")[0] for line in text.splitlines())


def statements(text):
    """The real statements in text: pieces ending in ; (or the end), skipping empty ones."""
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


def read_work(name):
    path = os.path.join(os.environ["WORK_DIR"], name)
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            return f.read()
    except FileNotFoundError:
        return None


def seed_db():
    db = sqlite3.connect(":memory:")
    with open(SEED, encoding="utf-8") as f:
        db.executescript(f.read())
    return db


def run(sql, what):
    """(rows as tuples of text, number of columns), or None after a fail line."""
    db = seed_db()
    try:
        cur = db.execute(sql)
    except sqlite3.ProgrammingError as e:
        if "one statement" in str(e):
            fail(f"{what} should be one query, but there's more than one")
        else:
            fail(f"{what}: your query failed: {e}")
        return None
    except sqlite3.Error as e:
        fail(f"{what}: your query failed: {str(e).splitlines()[0]}")
        return None
    if cur.description is None:
        fail(f"{what} doesn't show anything: start it with SELECT")
        return None
    rows = [tuple(cell(v) for v in r) for r in cur.fetchall()]
    return rows, len(cur.description)


def column_sources(queries):
    """For each expected column, the set of values it may draw from (None: anything)."""
    db = seed_db()
    return [None if q is None else {cell(r[0]) for r in db.execute(q)} for q in queries]


def columns_fit(rows, ncols, sources):
    """True when some order of the learner's columns draws each from its expected source."""
    got = [{r[i] for r in rows} for i in range(ncols)]
    for p in itertools.permutations(range(ncols)):
        if all(sources[i] is None or got[p[i]] <= sources[i] for i in range(ncols)):
            return True
    return False


def same_rows(rows, want):
    """True when rows equal want as a multiset, under some order of the columns."""
    n = len(want[0])
    target = sorted(want)
    for p in itertools.permutations(range(n)):
        if sorted(tuple(r[i] for i in p) for r in rows) == target:
            return True
    return False


# ---------------------------------------------------------------------------------------
# Clue lessons: rows <clue>


def one_query(name):
    text = read_work(name)
    if text is None:
        fail(f"{name} doesn't exist yet: press Reset to get it back")
        return None
    found = statements(text)
    if not found:
        fail("write a query first")
        return None
    if len(found) > 1:
        fail(f"{name} should hold one query, but there's more than one: delete the extras")
        return None
    return found[0]


def clue_counted_twice():
    sql = one_query("query.sql")
    if sql is None:
        return
    got = run(sql, "query.sql")
    if got is None:
        return
    if not re.search(r"\bfrom\b", strip_comments(sql), re.IGNORECASE):
        fail("count from the data, don't type the numbers in: your query needs FROM board_pack_customers")
        return
    rows, ncols = got
    if len(rows) != 1:
        fail(f"your query returns {len(rows)} rows; the answer is one row of counts for the whole feed (no GROUP BY)")
        return
    vals = sorted(rows[0])
    if ncols == 1:
        v = rows[0][0]
        if v == "63":
            fail("that's COUNT(*), the number of rows. Add a second column that counts each customer only once")
        elif v == "45":
            fail("that counts each customer once. Keep COUNT(*) as well, so you can compare the two")
        elif v == "48":
            fail("count the feed, board_pack_customers, as the slide does")
        else:
            fail("keep COUNT(*) on board_pack_customers, and add a second column that counts each customer once")
        return
    if ncols != 2:
        fail(f"your query shows {ncols} columns; the answer has 2: COUNT(*) and a count of different customers")
        return
    if vals == sorted(["63", "45"]):
        return
    if "63" in vals and "5" in vals:
        fail("that second count is 5: it counts regions, not customers")
    elif vals == ["63", "63"]:
        fail("both columns count rows. The second should count each customer only once")
    elif "48" in vals:
        fail("count the feed, board_pack_customers, as the slide does")
    elif "63" in vals:
        fail("COUNT(*) is right. The second column should count different customers, once each")
    else:
        fail("keep COUNT(*) on board_pack_customers, and add a second column that counts each customer once")


def clue_empty_inbox():
    sql = one_query("query.sql")
    if sql is None:
        return
    got = run(sql, "query.sql")
    if got is None:
        return
    rows, ncols = got
    columns = "the inbox, its status, when it was last opened and the count of runs"
    if ncols != 4:
        fail(f"your query shows {ncols} columns; keep the starter's four: {columns}")
        return
    sources = column_sources([
        "SELECT notify_to FROM monitors",
        "SELECT status FROM mailboxes",
        "SELECT last_opened FROM mailboxes",
        None,
    ])
    if not columns_fit(rows, 4, sources):
        fail(f"keep the starter's four columns: {columns}")
        return
    if not rows:
        fail("your query returns no rows. In monitor_runs, result is either 'pass' or 'fail', in small letters")
        return
    if len(rows) > 1:
        fail(f"your query returns {len(rows)} rows: keep only the monitor that's failing")
        return
    want = [("crm-migration@bellbird.example", "no owner", "2026-05-14", "30")]
    if same_rows(rows, want):
        return
    if "data-alerts@bellbird.example" in rows[0]:
        fail("that's still the healthy monitor: its runs pass. Change the query to look at the one whose runs fail")
    else:
        fail("that isn't the failing monitor's row yet: filter on the runs that fail")


CLUES = {"counted-twice": clue_counted_twice, "empty-inbox": clue_empty_inbox}


# ---------------------------------------------------------------------------------------
# The accusation: accuse <goal>

ACCUSATION = "accusation.sql"

# goal: (label as written in the starter, does the value pass?, [(wrong pattern, nudge)], fallback)
LABELS = {
    "deprecated": (
        "deprecated table",
        lambda v: re.search(r"customers[\s_]*v1", v),
        [
            (r"board[\s_]*pack", "that's the feed. Which table feeding it is marked deprecated? (clue 1)"),
            (r"address", "addresses is current. Look for the table marked deprecated (clue 1)"),
            (r"customers", "customers is the current list, the one the pack should use"),
        ],
        "that's not the deprecated table under the board pack: follow the lineage up from the slide (clue 1)",
    ),
    "frozen": (
        "column that stopped updating",
        lambda v: "status" in v,
        [
            (r"refresh", "last_refreshed is right up to date, which is why the table looked healthy"),
            (r"closed", "customers_v1 has no closed_on. Which of its columns says whether a customer is active?"),
        ],
        "which column of customers_v1 still says 'active' for customers billing has closed? (clue 2)",
    ),
    "doubling": (
        "table that doubled customers",
        lambda v: "address" in v,
        [
            (r"board[\s_]*pack", "that's where the doubling shows. Which table brought the extra rows? (clue 3)"),
            (r"customers", "customers_v1 adds closed customers, not doubles. Which table brought the extra rows? (clue 3)"),
        ],
        "which table, joined in, gave some customers two rows? (clue 3)",
    ),
    "inbox": (
        "inbox the alerts went to",
        lambda v: "crm" in v,
        [
            (r"data[\s_-]*alerts", "that inbox is read, and it gets the healthy monitor's alerts"),
        ],
        "where does the failing monitor send its alerts? (clue 4)",
    ),
    "owner": (
        "owner who was never told",
        lambda v: re.search(OWNER, v),
        [
            (r"data engineer", "the data engineer got both notices"),
            (r"billing", "the billing systems analyst sent the addresses notice, and got it"),
            (r"operations", "the customer operations lead got the customers_v1 notice"),
            (r"junior", "the junior analyst asked the question. Who owns the slide? (clue 5)"),
        ],
        "who owns the board pack slide, and are they on the notices list? (clue 5)",
    ),
}

# Who owns the board pack: either pack-side role, or the owner named by what they own.
# The no-SQL accusation (02-without-sql/06-the-accusation) uses the same pattern.
OWNER = r"reporting|finance\s+lead|(pack|slide)('s|\u2019s)?\s+owner|owner\s+of\s+the\s+(board\s+)?(pack|slide)"

COUNT_MARKER = re.compile(r"^\s*--\s*corrected\s+count\b", re.IGNORECASE)
STRETCH_MARKER = re.compile(r"^\s*--\s*stretch\b", re.IGNORECASE)


def label_value(text, label):
    """The text after '-- <label>:' on its line, with quotes and spaces stripped; None if missing."""
    words = r"\s+".join(map(re.escape, label.split()))
    pat = re.compile(r"^\s*--\s*" + words + r"\s*:(.*)$", re.IGNORECASE)
    for line in text.splitlines():
        m = pat.match(line)
        if m:
            return m.group(1).strip().strip("'\"`.;, \t").strip()
    return None


def section(text, start, stop):
    """The lines after the start marker, up to the stop marker (or the end); None if no marker."""
    out = None
    for line in text.splitlines():
        if out is None:
            if start.match(line):
                out = []
        elif stop is not None and stop.match(line):
            break
        else:
            out.append(line)
    return None if out is None else "\n".join(out)


def accuse_label(goal, text):
    label, ok, nudges, fallback = LABELS[goal]
    v = label_value(text, label)
    if v is None:
        fail(f'the "-- {label}:" line is missing from {ACCUSATION}: put it back (press Reset to see it)')
        return
    if not v:
        fail(f'fill in the {label} after the colon on the "-- {label}:" line')
        return
    low = v.lower()
    if ok(low):
        return
    for pattern, nudge in nudges:
        if re.search(pattern, low):
            fail(nudge)
            return
    fail(fallback)


def accuse_count(text):
    part = section(text, COUNT_MARKER, STRETCH_MARKER)
    if part is None:
        fail(f'the "-- Corrected count" line is missing from {ACCUSATION}: put it back, with your query under it')
        return
    found = statements(part)
    if not found:
        fail('write the corrected count as a query under the "-- Corrected count" lines')
        return
    sql = found[-1]
    if not re.search(r"\bfrom\b", strip_comments(sql), re.IGNORECASE):
        fail("calculate it from the data, don't type it in: your query needs a FROM")
        return
    got = run(sql, "The corrected count")
    if got is None:
        return
    rows, ncols = got
    if len(rows) != 1 or ncols != 1:
        fail(f"the corrected count should be one number, but your query shows {len(rows)} rows and {ncols} columns")
        return
    v = rows[0][0]
    nudges = {
        "40": None,
        "63": "that's the board pack's own number",
        "45": "the doubles are gone, but five closed accounts still count (clue 2)",
        "54": "right table, but the join to addresses still doubles some customers (clue 3)",
        "48": "that includes closed accounts. Count only the active ones",
        "0": "nothing matched. Status values are in small letters: 'active' and 'closed'",
    }
    if v in nudges:
        if nudges[v]:
            fail(f"your count is {v}: {nudges[v]}")
        return
    fail(f"your count is {v}, which isn't the true number of active customers yet")


def accuse_region(text):
    part = section(text, STRETCH_MARKER, None)
    if part is None or not statements(part):
        fail('not tried yet: write a query under the "-- Stretch" lines')
        return
    found = statements(part)
    got = run(found[-1], "The stretch query")
    if got is None:
        return
    rows, ncols = got
    if ncols != 2:
        fail(f"show two columns, the region and its count; your query shows {ncols}")
        return
    if not columns_fit(rows, 2, column_sources(["SELECT region FROM addresses", None])):
        fail("show two columns: the region and how many active customers it has")
        return
    want = [("Central Coast", "13"), ("Hunter", "10"), ("Illawarra", "9"), ("Blue Mountains", "8")]
    if same_rows(rows, want):
        return
    flat = {c for r in rows for c in r}
    if same_rows(rows, [("Central Coast", "17"), ("Hunter", "16"), ("Illawarra", "14"),
                        ("Blue Mountains", "13"), ("Sydney", "3")]):
        fail("those are the board pack's numbers")
    elif "Sydney" in flat:
        fail("Sydney comes from postal addresses, and Bellbird doesn't supply it: count supply addresses only")
    else:
        fail("not yet: count only the customers billing says are active, once each, by their supply address")


def accuse(goal):
    if goal not in LABELS and goal not in ("count", "region"):
        fail(f"unknown goal '{goal}'")
        return
    text = read_work(ACCUSATION)
    if text is None:
        fail(f"{ACCUSATION} doesn't exist yet: press Reset to get it back")
        return
    if goal == "count":
        accuse_count(text)
    elif goal == "region":
        accuse_region(text)
    else:
        accuse_label(goal, text)


mode = sys.argv[1] if len(sys.argv) > 1 else ""
arg = sys.argv[2] if len(sys.argv) > 2 else ""
if mode == "rows" and arg in CLUES:
    CLUES[arg]()
elif mode == "accuse":
    accuse(arg)
else:
    fail(f"unknown check '{mode} {arg}'")
report()
