"""The case check engine: one script, two modes, picked by the first argument.

    casecheck.py rows <clue>     a clue lesson: runs query.sql on a fresh copy of the seed
                                 and compares the rows (any column order, any row order).
    casecheck.py accuse <goal>   one goal of the accusation: reads accusation.sql.

This file is the same in every case module: tests/lib_copies.rs keeps the copies
byte-identical, so change it in all of them at once. What differs per case lives next to it,
in clues.py:

    SEED      the seed's file name in _data/
    CLUES     {clue: a spec (a dict, see rows_clue) or a function that calls fail()}
    LABELS    {goal: (label as written in the starter, accepted pattern or function,
                      [(wrong pattern, nudge)], fallback nudge)}
    GOALS     {goal: function(text of accusation.sql)}, for goals that run a query.
              Just before one accepts a value, it calls from_data(), so a right number
              typed in (SELECT 752 FROM t LIMIT 1) fails.

Adapted from modules/sql/01-asking/09-cafe-report/check.py and kept in step with
modules/sql/_lib/sqlcheck.py. Cells are compared as text, the way sql_rows does it: NULL is
"NULL", 16.0 matches 16, and a number typed as text ("99.10") matches the number (99.1). The
text 'NULL' is not a NULL: it is "'NULL'", so a nudge keyed "NULL" fires only on a real NULL. A
blob is "x'<hex>'", so it matches only the same bytes; text that would read as either tag (the
text NULL, or text starting with ' or x') is quoted, quotes doubled.
Columns may come in any order and are found by their values, so an alias never fails correct
work; but a header that names one of the clue's columns must label that column
(label_problem), so swapped aliases fail. Nudges are keyed on the wrong result and never
print the right answer.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import itertools
import json
import os
import re
import sqlite3
import sys

sys.dont_write_bytecode = True

ACCUSATION = "accusation.sql"
COUNT_MARKER = re.compile(r"^\s*--\s*corrected\s+count\b", re.IGNORECASE)
STRETCH_MARKER = re.compile(r"^\s*--\s*stretch\b", re.IGNORECASE)
NUMBER = re.compile(r"-?\d+(\.\d+)?")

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
    if isinstance(v, str) and (v == "NULL" or v.startswith(("'", "x'"))):
        # Quoted, quotes doubled: text can never look like a NULL ("NULL") or a blob ("x'..'").
        return "'" + v.replace("'", "''") + "'"
    if isinstance(v, (bytes, bytearray, memoryview)):
        return "x'" + bytes(v).hex() + "'"
    if isinstance(v, str) and NUMBER.fullmatch(v):
        v = float(v)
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
    import clues

    db = sqlite3.connect(":memory:")
    path = os.path.join(os.environ.get("MODULE_DIR", "."), "_data", clues.SEED)
    with open(path, encoding="utf-8") as f:
        db.executescript(f.read())
    return db


def has_from(sql):
    return re.search(r"\bfrom\b", strip_comments(sql), re.IGNORECASE) is not None


def error_text(e, sql):
    """SQLite's message, one line. "misuse of aggregate" also comes from a nested aggregate
    (SUM(COUNT(*))), so the HAVING nudge is only added when the query has a WHERE."""
    msg = str(e).splitlines()[0]
    if msg.startswith("misuse of aggregate") and re.search(r"\bwhere\b", strip_comments(sql), re.IGNORECASE):
        msg += " — aggregates go in HAVING, not WHERE"
    return msg


def run(sql, what):
    """(rows as tuples of text, the column headers), or None after a fail line."""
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
        fail(f"{what}: your query failed: {error_text(e, sql)}")
        return None
    if cur.description is None:
        fail(f"{what} doesn't show anything: start it with SELECT")
        return None
    rows = [tuple(cell(v) for v in r) for r in cur.fetchall()]
    return rows, [d[0] for d in cur.description]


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


def fits(rows, want):
    """Every column order under which rows equal want as a multiset. p[i] is the learner's
    column that holds want's column i. Empty when the shape or the values differ."""
    want = [tuple(cell(v) for v in r) for r in want]
    n = len(want[0])
    if len(rows) != len(want) or any(len(r) != n for r in rows):
        return []
    target = sorted(want)
    return [p for p in itertools.permutations(range(n))
            if sorted(tuple(r[i] for i in p) for r in rows) == target]


def same_rows(rows, want):
    """True when rows equal want as a multiset, under some order of the columns."""
    return bool(fits(rows, want))


def label_problem(names, columns, found):
    """A fail message when a header names one of the clue's columns but holds another's values.

    columns: the clue's column names, in want's order (None: no name to check). found: the
    orders from fits(). The query passes if one of them puts every such header on its own
    column, so identical columns may take either name.
    """
    wanted = [None if c is None else c.lower() for c in columns]
    have = [n.lower() for n in names]
    first = None
    for p in found:
        holder = {learner: i for i, learner in enumerate(p)}
        wrong = [j for j, n in enumerate(have) if n in wanted and p[wanted.index(n)] != j]
        if not wrong:
            return None
        if first is None:
            j = wrong[0]
            first = (names[j], columns[holder[j]] or "another column")
    named, holds = first
    owner = holds + ("'" if holds.endswith("s") else "'s")
    return f"the column named {named} holds {owner} values — check which column each AS names"


def rows_pass(rows, names, want, columns=None):
    """True when the rows are right; a mislabelled header has then been reported with fail().
    False when the values aren't right."""
    found = fits(rows, want)
    if not found:
        return False
    if columns:
        msg = label_problem(names, columns, found)
        if msg:
            fail(msg)
    return True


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


def rows_clue(spec):
    """A clue given as a table. Keys:

        rows      the expected rows; any row order and any column order passes
        columns   the column names, in rows' order: a header with one of these names must
                  label that column (None: a column with no name to check, such as a count)
        show      the columns in words, for "the answer has 2: <show>"
        text      (optional) [(regex, nudge)]: checked first, on the query with comments
                  removed, e.g. a placeholder left in the starter
        wrong     [(rows, or a function(rows, names) -> bool, nudge)], tried in order once
                  the rows aren't right and the width is
        rowcount  {number of rows: nudge}, when the width is right but the count isn't
        fallback  the nudge when nothing else fits
    """
    sql = one_query("query.sql")
    if sql is None:
        return
    got = run(sql, "query.sql")
    if got is None:
        return
    if not has_from(sql):
        fail("query the data, don't type the values in: your query needs a FROM")
        return
    for pattern, nudge in spec.get("text", ()):
        if re.search(pattern, strip_comments(sql), re.IGNORECASE):
            fail(nudge)
            return
    rows, names = got
    if rows_pass(rows, names, spec["rows"], spec.get("columns")):
        return
    width = len(spec["rows"][0])
    if len(names) != width:
        word = "column" if len(names) == 1 else "columns"
        fail(f"your query shows {len(names)} {word}; the answer has {width}: {spec['show']}")
        return
    for test, nudge in spec.get("wrong", ()):
        if test(rows, names) if callable(test) else same_rows(rows, test):
            fail(nudge)
            return
    nudge = spec.get("rowcount", {}).get(len(rows))
    if nudge and len(rows) != len(spec["rows"]):
        word = "row" if len(rows) == 1 else "rows"
        fail(f"your query returns {len(rows)} {word}: {nudge}")
        return
    fail(spec["fallback"])


# ---------------------------------------------------------------------------------------
# The accusation: accuse <goal>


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
    import clues

    label, ok, nudges, fallback = clues.LABELS[goal]
    v = label_value(text, label)
    if v is None:
        fail(f'the "-- {label}:" line is missing from {ACCUSATION}: put it back (press Reset to see it)')
        return
    if not v:
        fail(f'fill in the {label} after the colon on the "-- {label}:" line')
        return
    low = v.lower()
    if ok(low) if callable(ok) else re.search(ok, low):
        return
    for pattern, nudge in nudges:
        if re.search(pattern, low):
            fail(nudge)
            return
    fail(fallback)


def corrected_count(text):
    """The one value of the last query under '-- Corrected count', or None after a fail line."""
    part = section(text, COUNT_MARKER, STRETCH_MARKER)
    if part is None:
        fail(f'the "-- Corrected count" line is missing from {ACCUSATION}: put it back, with your query under it')
        return None
    found = statements(part)
    if not found:
        fail('write the corrected count as a query under the "-- Corrected count" lines')
        return None
    sql = found[-1]
    if not has_from(sql):
        fail("calculate it from the data, don't type it in: your query needs a FROM")
        return None
    got = run(sql, "The corrected count")
    if got is None:
        return None
    rows, names = got
    if len(rows) != 1 or len(names) != 1:
        fail(f"the corrected count should be one number, but your query shows {len(rows)} rows and {len(names)} columns")
        return None
    return rows[0][0]


def stretch_result(text):
    """(rows, headers) of the last query under '-- Stretch', or None after a fail line."""
    part = section(text, STRETCH_MARKER, None)
    found = [] if part is None else statements(part)
    if not found:
        fail('not tried yet: write a query under the "-- Stretch" lines')
        return None
    if not has_from(found[-1]):
        fail("calculate it from the data, don't type it in: your query needs a FROM")
        return None
    return run(found[-1], "The stretch query")


def thinned_db():
    """The seed with every second row of every table deleted."""
    db = seed_db()
    tables = db.execute("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
    for (t,) in tables.fetchall():
        try:
            db.execute(f'DELETE FROM "{t}" WHERE rowid % 2 = 0')
        except sqlite3.Error:
            pass  # a WITHOUT ROWID table: left whole
    return db


def from_data(text, which):
    """True when the last query under '-- Corrected count' (which="count") or '-- Stretch'
    (which="stretch") gives a different result once half the seed's rows are gone. A real
    count or rate changes; a typed-in value doesn't, FROM or not (SELECT 752 FROM t LIMIT 1,
    SELECT 752 AS "from"), so that fails here.

    GOALS call this only just before they accept a value: thinning also leaves NULL, 0 and
    some wrong rates (whole-number division) unchanged, and those keep their own nudges.
    """
    start, stop = (COUNT_MARKER, STRETCH_MARKER) if which == "count" else (STRETCH_MARKER, None)
    found = statements(section(text, start, stop) or "")
    if not found:
        return True
    sql = found[-1]
    try:
        full = sorted(tuple(cell(v) for v in r) for r in seed_db().execute(sql).fetchall())
        thin = sorted(tuple(cell(v) for v in r) for r in thinned_db().execute(sql).fetchall())
    except sqlite3.Error:
        return True
    if full != thin:
        return True
    fail("calculate it from the data, don't type it in: your query gives the same answer however many rows there are")
    return False


def accuse(goal):
    import clues

    if goal not in clues.LABELS and goal not in clues.GOALS:
        fail(f"unknown goal '{goal}'")
        return
    text = read_work(ACCUSATION)
    if text is None:
        fail(f"{ACCUSATION} doesn't exist yet: press Reset to get it back")
        return
    if goal in clues.GOALS:
        clues.GOALS[goal](text)
    else:
        accuse_label(goal, text)


def main():
    import clues

    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    arg = sys.argv[2] if len(sys.argv) > 2 else ""
    if mode == "rows" and arg in clues.CLUES:
        clue = clues.CLUES[arg]
        if callable(clue):
            clue()
        else:
            rows_clue(clue)
    elif mode == "accuse":
        accuse(arg)
    else:
        fail(f"unknown check '{mode} {arg}'")
    report()


if __name__ == "__main__":
    # Run as a script, this file is __main__. clues.py imports it as casecheck, so hand over
    # to that copy: then fail() and report() share one list of failures.
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import casecheck

    casecheck.main()
