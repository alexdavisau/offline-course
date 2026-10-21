"""Helpers for SQL project checks that grade several queries in one file. Standard library only.

A project keeps its queries in one file (say report.sql), each under a "-- Question N" comment
line. Its check.py is a table of questions plus one call:

    sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
    import sqlcheck
    sqlcheck.main(REPORT, "cafe.sql", QUESTIONS)

and is run with run = ["sh", "-c", "exec python3 \\"$LESSON_DIR/check.py\\" q1"] (q2, q3, ...).

Each question is a dict:
    rows      the expected rows (tuples)
    columns   the expected column names, for the "should show a and b" message
    sources   one SELECT per column; the learner's column must draw its values from it
              (None for a column that may hold anything, such as a count)
    ordered   True when the row order is part of the answer
    too_many  nudge when there are too many rows        too_few  nudge when there are too few
    order     (ordered) how the question words the order, for "right rows, wrong order"
    wrong_rows  (optional) appended to the "shows a row that isn't part of the answer" message
    aliases   (optional) column names the learner must use, any case, any order
    require   (optional) [(regex, message)]: the query text (comments removed) must match each.
              A function of that text, returning True for a match, may stand in for the regex
    forbid    (optional) [(regex, message)]: the query text (comments removed) must match none
    nudges    (optional) {row: message}: row is a learner row's cells, a tuple (or a bare cell
              for a one-cell row), text or numbers; "85.0", 85.0 and 85 are the same key, and
              the key matches the row in any column order. When the rows are wrong and the
              result has that row, the message replaces wrong_rows
    labels    (main_query only) {label: (number, nudge)}: see below
    from_data (optional) True: once the answer is right, the query is run again on a thinned
              copy of the seed (every second row of every table deleted), and it fails with
              FROM_DATA if its result doesn't change. A real count or rate changes; a typed-in
              one doesn't, FROM or not (SELECT 15 FROM t LIMIT 1, SELECT 15 AS "from").
              {"thin": "<condition>", "each_row": True} picks the rows to delete instead
              (DELETE ... WHERE <condition>, in every table) and fails when any one row of the
              result is unchanged, row by row in result order, so one typed-in row among
              counted ones fails too. Choose a thinning that changes every right figure
    from_data_message  (optional) replaces the from_data failure. Without it, an answer of
              numbers only says FROM_DATA and one with any text or NULL cell says FROM_DATA_ROWS
    scaled    (optional) {"change": "<SQL>", "column": i, "message": "..."}: once the answer is
              right, the query is run again on the seed with change applied (say
              "UPDATE items SET price = price * 10"), and it fails with message unless the
              question's column i still holds the same values as in rows (as a set). For a
              filter on a figure the data gives, such as "above the average": a threshold worked
              out in the query moves with the data, a typed-in one doesn't. Choose a change that
              keeps the right rows the same

A single query that fills its whole file is graded with main_query instead of main:

    sqlcheck.main_query("query.sql", "cafe.sql", QUESTION)

run with the goal q1. It takes the same dict and gives the same messages, with "your query" in
place of "Question N". With `labels`, the query returns rows of (label, number) and the goals are
q1:<label> (that label's row, once, with its number) and q1:shape (two columns, each label once,
nothing else). Neither prints the figure.

Cells are compared as text, the way sql_rows does it: NULL (None) is "NULL", 16.0 matches 16,
and text that is plainly a decimal ("15.0", from printf) matches the number. Text digits ("20")
match the number 20 too. The text 'NULL' is not a NULL: it is "'NULL'" and shows as ('NULL'),
and a wrong answer holding it where the answer has a None gets TEXT_NULL in place of
wrong_rows. A blob is "x'<hex>'", so it matches only the same bytes (text that would read as
a tag is quoted). In rows, write a NULL as None; in a nudges key, "NULL" means a NULL, and
it also fires on the text 'NULL' there, as does a source column that can hold a NULL.
Columns may come in any order and are found by their values, so an alias never fails correct
work (unless the question asks for one with `aliases`). A header that matches one of `columns`
must label that column: "AS units" on the order count fails, whatever order the columns are in.
Nudges are keyed on the wrong result and never print the right answer.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import itertools
import json
import os
import re
import sqlite3
import sys

sys.dont_write_bytecode = True


# The label a whole-file query (main_query) is graded under, in place of "Question N".
WHOLE = "your query"

# The failure for a right answer that doesn't depend on the data (from_data): FROM_DATA when
# every expected cell is a number, FROM_DATA_ROWS when any is text or NULL (ids with postcodes,
# labels, names). A question's own from_data_message replaces either.
FROM_DATA = "count from the data, don't type the numbers in"
FROM_DATA_ROWS = "query the data, don't type the rows in"


# The nudge for the text 'NULL' where the answer has a real NULL: the same sentence as
# sql_rows' TEXT_NULL_NUDGE (src/check/sql.rs).
TEXT_NULL = "that's the text 'NULL', not a missing value: leave a missing value as NULL (no COALESCE or IFNULL to 'NULL')"

# Text that is plainly a decimal number, such as printf('%.1f', ...) output.
DECIMAL_TEXT = re.compile(r"-?\d+\.\d+")


def cell(v):
    """A value as the text it is compared by. Text that is plainly a decimal ("15.0", "20.50")
    counts as that number, the way sql_rows does it; other text (a postcode such as "0800")
    stays as it is. NULL is "NULL", a blob is "x'<hex>'", and text that would read as either
    (the text NULL, or text starting with ' or x') is quoted: the text 'NULL' is "'NULL'"."""
    if v is None:
        return "NULL"
    if isinstance(v, str) and (v == "NULL" or v.startswith(("'", "x'"))):
        # Quoted, quotes doubled: text can never look like a NULL ("NULL") or a blob ("x'..'").
        return "'" + v.replace("'", "''") + "'"
    if isinstance(v, (bytes, bytearray, memoryview)):
        return "x'" + bytes(v).hex() + "'"
    if isinstance(v, str) and DECIMAL_TEXT.fullmatch(v):
        v = float(v)
    if isinstance(v, float) and v.is_integer():
        return str(int(v))
    return str(v)


def norm(text):
    """A cell's text with an integral number written without ".0" ("85.0" -> "85"); anything else as is."""
    try:
        v = float(text)
    except ValueError:
        return text
    return str(int(v)) if v.is_integer() else text


def show(row):
    return "(" + ", ".join(row) + ")"


def sections(text, marker):
    """{question number: the text under its marker line}, for every marker found."""
    found = {}
    current = None
    for line in text.splitlines():
        m = marker.match(line)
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


def strip_comments(text):
    """text without /* */ and -- comments (a -- inside a string literal is cut too)."""
    text = re.sub(r"/\*.*?(\*/|$)", " ", text, flags=re.DOTALL)
    return "\n".join(line.split("--")[0] for line in text.splitlines())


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


def columns_fit(rows, ncols, sources):
    """True when some order of the learner's columns draws each from its source (None: anything)."""
    got = [{r[i] for r in rows} for i in range(ncols)]
    for p in itertools.permutations(range(ncols)):
        if all(sources[i] is None or got[p[i]] <= sources[i] for i in range(ncols)):
            return True
    return False


def execute(label, text, seed_sql, no_query, too_many):
    """Run the one query in text against the seed. (None, db, names, rows) or (fail, None, None, None)."""
    if not has_sql(text):
        return no_query, None, None, None
    found = statements(text)
    if len(found) > 1:
        return too_many, None, None, None
    if not found:
        return no_query, None, None, None
    sql = found[0]

    db = sqlite3.connect(":memory:")
    db.executescript(seed_sql)
    try:
        cur = db.execute(sql)
    except sqlite3.ProgrammingError as e:
        if "one statement" in str(e):
            return too_many, None, None, None
        return f"{failed_prefix(label)}: {e}", None, None, None
    except sqlite3.Error as e:
        return f"{failed_prefix(label)}: {error_message(e, sql)}", None, None, None
    if cur.description is None:
        return no_query, None, None, None
    names = [d[0] for d in cur.description]
    return None, db, names, [tuple(cell(v) for v in r) for r in cur.fetchall()]


def failed_prefix(label):
    """The start of a failed-query message: "Question 1: your query failed", or just "your query
    failed" for a whole-file query, whose label is already "your query"."""
    return "your query failed" if label == WHOLE else f"{label}: your query failed"


def text_matches(pattern, text):
    """True when text matches pattern: a regex (any case), or a function taking the text."""
    if callable(pattern):
        return bool(pattern(text))
    return re.search(pattern, text, re.IGNORECASE) is not None


def text_problem(label, q, sql):
    """A fail message when the query text lacks something in q["require"] or has something in q["forbid"]."""
    for pattern, message in q.get("require", ()):
        if not text_matches(pattern, strip_comments(sql)):
            return f"{label}: {message}"
    for pattern, message in q.get("forbid", ()):
        if text_matches(pattern, strip_comments(sql)):
            return f"{label}: {message}"
    return None


def column_word(n):
    return "column" if n == 1 else "columns"


def check_question(n, q, text, seed_sql, report, keys):
    """The fail message for question n of the report text, or None when it passes."""
    label = f"Question {n}"
    marker = re.compile(r"^\s*--\s*question\s*([" + keys + r"])\b", re.IGNORECASE)
    parts = sections(text, marker)
    if n not in parts:
        return f'the "-- {label}" line is missing from {report}: put it back, with your query under it'
    no_query = f"{label} has no query yet: write it under the \"-- {label}\" line"
    many = f"{label} should be one query, but there's more than one under it"
    return grade(label, q, parts[n], seed_sql, no_query, many)


def check_whole(q, text, seed_sql):
    """The fail message for a file that is one query, or None when it passes."""
    return grade(WHOLE, q, text, seed_sql, "write a query first", "your query should be one query, but there's more than one")


def grade(label, q, text, seed_sql, no_query, many):
    """Grade the one query in text against question dict q: the engine behind every entry point."""
    failure, db, names, actual = execute(label, text, seed_sql, no_query, many)
    if failure:
        return failure
    want = [tuple(cell(v) for v in r) for r in q["rows"]]

    failure = text_problem(label, q, statements(text)[0])
    if failure:
        return failure

    cols = len(want[0])
    if len(names) != cols:
        shows = "it shows" if label == WHOLE else "your query shows"
        return f"{label} should show {cols} {column_word(cols)}, but {shows} {len(names)}"
    # Columns before rows, judged by values (headers may be aliased): each of the learner's
    # columns must draw its values from the table column the question asks for, in some
    # column order. An empty result fits trivially and falls through to the row advice.
    perms = list(itertools.permutations(range(cols)))
    sources = [None if s is None else {cell(r[0]) for r in db.execute(s)} for s in q["sources"]]
    # The text 'NULL' stands in a column that may hold a NULL, so a COALESCE(x, 'NULL') answer
    # reaches the row advice (and TEXT_NULL, or a nudge keyed on its NULL) instead of being
    # told its columns are wrong.
    if not columns_fit([as_null(r) for r in actual], cols, sources):
        return f"{label} should show {' and '.join(q['columns'])}: check which columns you chose"
    if len(actual) != len(want):
        nudge = q["too_many"] if len(actual) > len(want) else q["too_few"]
        word = "row" if len(actual) == 1 else "rows"
        return f"{label} returned {len(actual)} {word}, expected {len(want)}: {nudge}"

    # Any column order passes: try each order of the learner's columns. p[i] is the learner's
    # column that holds the question's column i.
    fits = [p for p in perms if same([tuple(r[p[i]] for i in range(cols)) for r in actual], want, q["ordered"])]
    if fits:
        return (
            label_problem(label, names, q, fits)
            or alias_problem(label, names, q)
            or data_problem(label, q, text, seed_sql)
            or scale_problem(label, q, text, seed_sql, fits)
        )
    for p in perms:
        moved = [tuple(r[i] for i in p) for r in actual]
        if sorted(moved) == sorted(want):
            return f"{label} has the right rows in the wrong order: {q['order']}"
    # Wrong rows: name the first one that shouldn't be there, in the learner's column order. A
    # row listed in q["nudges"] is named first, with its own nudge instead of wrong_rows.
    wanted = {tuple(sorted(r)) for r in want}
    extra = [r for r in actual if tuple(sorted(r)) not in wanted]
    nudges = {nudge_key(k): v for k, v in q.get("nudges", {}).items()}
    for r in extra:
        key = tuple(sorted(as_null(r)))
        if key in nudges:
            return f"{label} shows the row {show(r)}, which isn't part of the answer: {nudges[key]}"
    text_null = any(c == "'NULL'" for r in actual for c in r) and any(c is None for r in q["rows"] for c in r)
    for r in extra:
        msg = f"{label} shows the row {show(r)}, which isn't part of the answer"
        if text_null:
            msg += f": {TEXT_NULL}"
        elif "wrong_rows" in q:
            msg += f": {q['wrong_rows']}"
        return msg
    return f"{label} doesn't show the right rows: check which columns you chose"


def as_null(row):
    """row with the text 'NULL' read as a NULL: for matching sources and nudge keys only, never
    for the answer itself."""
    return tuple("NULL" if c == "'NULL'" else c for c in row)


def nudge_key(k):
    """A nudges key as the sorted text cells it matches, so it fires in any column order. A key
    is a tuple of cells or one bare cell (text or a number). "NULL" (or None) in a key is a NULL."""
    cells = k if isinstance(k, tuple) else (k,)
    return tuple(sorted("NULL" if c == "NULL" else norm(cell(c)) for c in cells))


def thinned(seed_sql, condition="rowid % 2 = 0"):
    """A database holding the seed with the rows matching condition deleted from every table
    (by default every second row, by rowid)."""
    db = sqlite3.connect(":memory:")
    db.executescript(seed_sql)
    for (t,) in db.execute("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'").fetchall():
        db.execute(f'DELETE FROM "{t}" WHERE {condition}')
    return db


def same_when_thinned(sql, seed_sql, pick=sorted, condition="rowid % 2 = 0"):
    """True when sql gives the same result (after pick) on the full seed and on the thinned seed.
    A query that fails on the thinned data is taken as depending on it."""
    full = sqlite3.connect(":memory:")
    full.executescript(seed_sql)
    try:
        a = [tuple(cell(v) for v in r) for r in full.execute(sql).fetchall()]
        b = [tuple(cell(v) for v in r) for r in thinned(seed_sql, condition).execute(sql).fetchall()]
    except sqlite3.Error:
        return False
    return pick(a) == pick(b)


def any_row_unchanged(sql, seed_sql, condition):
    """True when some row of sql's result is the same, in the same place, on the thinned seed."""
    full = sqlite3.connect(":memory:")
    full.executescript(seed_sql)
    try:
        a = [tuple(cell(v) for v in r) for r in full.execute(sql).fetchall()]
        b = [tuple(cell(v) for v in r) for r in thinned(seed_sql, condition).execute(sql).fetchall()]
    except sqlite3.Error:
        return False
    return any(x == y for x, y in zip(a, b))


def data_problem(label, q, text, seed_sql):
    """FROM_DATA when q asks for from_data and the query's result ignores the data, else None."""
    how = q.get("from_data")
    if not how:
        return None
    sql = statements(text)[0]
    if isinstance(how, dict):
        condition = how.get("thin", "rowid % 2 = 0")
        ignores = any_row_unchanged(sql, seed_sql, condition) if how.get("each_row") else same_when_thinned(sql, seed_sql, condition=condition)
    else:
        ignores = same_when_thinned(sql, seed_sql)
    return f"{label}: {from_data_message(q)}" if ignores else None


def scale_problem(label, q, text, seed_sql, fits):
    """q["scaled"]'s message when the query, run on the seed with its change applied, no longer
    gives the expected values in the question's key column, else None. fits: the column orders
    under which the rows match (p[i] = the learner's column for the question's column i). A query
    that fails on the changed data counts as not scaling."""
    how = q.get("scaled")
    if not how:
        return None
    col = how["column"]
    want = {cell(r[col]) for r in q["rows"]}
    db = sqlite3.connect(":memory:")
    db.executescript(seed_sql)
    try:
        db.executescript(how["change"])
        rows = [tuple(cell(v) for v in r) for r in db.execute(statements(text)[0]).fetchall()]
    except sqlite3.Error:
        rows = None
    if rows is not None and any({r[p[col]] for r in rows} == want for p in fits):
        return None
    return f"{label}: {how['message']}"


def from_data_message(q):
    """The from_data failure for question q: its own from_data_message, else FROM_DATA when every
    expected cell is a number (int or float, not bool), else FROM_DATA_ROWS. A labels question
    (no rows) holds numbers."""
    if "from_data_message" in q:
        return q["from_data_message"]
    cells = [c for r in q.get("rows", ()) for c in r]
    numeric = all(isinstance(c, (int, float)) and not isinstance(c, bool) for c in cells)
    return FROM_DATA if numeric else FROM_DATA_ROWS


def label_goal(q, which, text, seed_sql, no_query="write a query first", many="your query should be one query, but there's more than one"):
    """The fail message for goal q1:<which> of a labelled query (which = "shape" or a label).
    no_query and many replace the messages for an empty text and for more than one statement."""
    labels = q["labels"]
    if q.get("require") or q.get("forbid") or q.get("scaled"):
        raise ValueError("a labels question can't use require, forbid or scaled: they would be ignored")
    failure, _, names, rows = execute(WHOLE, text, seed_sql, no_query, many)
    if failure:
        return failure
    if which == "shape":
        if len(names) != 2:
            return f"your query should show 2 columns (a label and its number), but it shows {len(names)}"
        seen = [r[0] for r in rows]
        for name in labels:
            count = seen.count(name)
            if count == 0:
                return f"no row labelled '{name}': each row's first column is its label, spelt exactly"
            if count > 1:
                return f"the label '{name}' appears {count} times: each label should have one row"
        for r in rows:
            if r[0] not in labels:
                return f"your query has a row labelled '{r[0]}', which isn't one of the labels asked for"
        return None
    want, nudge = labels[which]
    if len(names) < 2:
        return f"your query should show 2 columns (a label and its number), but it shows {len(names)}"
    found = [r for r in rows if r[0] == which]
    if not found:
        return f"no row labelled '{which}': each row's first column is its label, spelt exactly"
    if len(found) > 1:
        return f"more than one row is labelled '{which}': each label should have one row"
    if norm(found[0][1]) != norm(cell(want)):
        return f"the {which} row should be a different number — {nudge}"
    if q.get("from_data"):
        def value(rows):
            return [norm(r[1]) for r in rows if len(r) > 1 and r[0] == which]

        if same_when_thinned(statements(text)[0], seed_sql, value):
            return f"the {which} row: {from_data_message(q)}"
    return None


def error_message(e, sql):
    """SQLite's message, one line, with a nudge for an aggregate used in WHERE. "misuse of
    aggregate" also comes from a nested aggregate (SUM(COUNT(*))), so the nudge is only added
    when the query has a WHERE."""
    msg = str(e).splitlines()[0]
    if msg.startswith("misuse of aggregate") and re.search(r"\bwhere\b", strip_comments(sql), re.IGNORECASE):
        msg += " — aggregates go in HAVING, not WHERE"
    return msg


def label_problem(label, names, q, fits):
    """A fail message when a header names a question column but holds another column's values.

    fits: the column orders under which the rows match (p[i] = the learner's column for the
    question's column i). The query passes if one of them puts every such header on its own
    column, so identical columns may take either name.
    """
    wanted = [c.lower() for c in q["columns"]]
    have = [n.lower() for n in names]
    first = None
    for p in fits:
        holder = {learner: i for i, learner in enumerate(p)}
        wrong = [j for j, n in enumerate(have) if n in wanted and p[wanted.index(n)] != j]
        if not wrong:
            return None
        if first is None:
            j = wrong[0]
            first = (names[j], q["columns"][holder[j]])
    named, holds = first
    owner = holds + ("'" if holds.endswith("s") else "'s")
    return f"{label}: the column named {named} holds {owner} values — check which column each AS names"


def alias_problem(label, names, q):
    """A fail message when the question asks for column names the query doesn't use."""
    wanted = q.get("aliases")
    if not wanted:
        return None
    have = {name.lower() for name in names}
    missing = [a for a in wanted if a.lower() not in have]
    if missing:
        return f"{label} gives the right rows, but name the column{'s' if len(missing) > 1 else ''} {' and '.join(missing)} with AS"
    return None


def read_work(report):
    """(text, None) for the learner's file, or (None, the fail message) when it isn't there."""
    try:
        with open(os.path.join(os.environ["WORK_DIR"], report), encoding="utf-8", errors="replace") as f:
            return f.read(), None
    except FileNotFoundError:
        return None, f"{report} doesn't exist yet"


def read_seed(seed):
    with open(os.path.join(os.environ["MODULE_DIR"], "_data", seed), encoding="utf-8") as f:
        return f.read()


def finish(failure):
    if failure:
        print(json.dumps({"fail": failure}))
    sys.exit(0)


def main(report, seed, questions):
    """Run the check named by the first argument (q1, q2, ...) and print its fail line."""
    keys = "".join(questions)
    goal = sys.argv[1] if len(sys.argv) > 1 else ""
    failure = None
    if len(goal) == 2 and goal[0] == "q" and goal[1] in questions:
        text, failure = read_work(report)
        if text is not None:
            failure = check_question(goal[1], questions[goal[1]], text, read_seed(seed), report, keys)
    else:
        failure = f"unknown goal '{goal}'"
    finish(failure)


def main_query(query_file, seed, q):
    """Grade the whole of query_file as one query. The goal is q1 (rows, as in main), or, when q
    has "labels", q1:<label> for one row and q1:shape for the label set."""
    goal = sys.argv[1] if len(sys.argv) > 1 else ""
    head, _, which = goal.partition(":")
    labels = q.get("labels", {})
    known = ("shape", *labels) if labels else ()
    if head != "q1" or (which and which not in known) or (not which and "rows" not in q):
        finish(f"unknown goal '{goal}'")
    text, failure = read_work(query_file)
    if text is not None:
        failure = label_goal(q, which, text, read_seed(seed)) if which else check_whole(q, text, read_seed(seed))
    finish(failure)
