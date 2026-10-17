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
    require   (optional) [(regex, message)]: the query text (comments removed) must match each

Cells are compared as text, the way sql_rows does it: NULL is "NULL", and 16.0 matches 16.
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


def cell(v):
    if v is None:
        return "NULL"
    if isinstance(v, float) and v.is_integer():
        return str(int(v))
    return str(v)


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


def check_question(n, q, text, seed_sql, report, keys):
    """The fail message for question n of the report text, or None when it passes."""
    label = f"Question {n}"
    marker = re.compile(r"^\s*--\s*question\s*([" + keys + r"])\b", re.IGNORECASE)
    parts = sections(text, marker)
    if n not in parts:
        return f'the "-- {label}" line is missing from {report}: put it back, with your query under it'
    sql = parts[n]
    no_query = f"{label} has no query yet: write it under the \"-- {label}\" line"
    if not has_sql(sql):
        return no_query

    found = statements(sql)
    if len(found) > 1:
        return f"{label} should be one query, but there's more than one under it"
    if not found:
        return no_query
    sql = found[0]

    db = sqlite3.connect(":memory:")
    db.executescript(seed_sql)
    try:
        cur = db.execute(sql)
    except sqlite3.ProgrammingError as e:
        if "one statement" in str(e):
            return f"{label} should be one query, but there's more than one under it"
        return f"{label}: your query failed: {e}"
    except sqlite3.Error as e:
        return f"{label}: your query failed: {error_message(e, sql)}"
    if cur.description is None:
        return no_query
    names = [d[0] for d in cur.description]
    actual = [tuple(cell(v) for v in r) for r in cur.fetchall()]
    want = [tuple(cell(v) for v in r) for r in q["rows"]]

    for pattern, message in q.get("require", ()):
        if not re.search(pattern, strip_comments(sql), re.IGNORECASE):
            return f"{label}: {message}"

    cols = len(want[0])
    if len(names) != cols:
        return f"{label} should show {cols} columns, but your query shows {len(names)}"
    # Columns before rows, judged by values (headers may be aliased): each of the learner's
    # columns must draw its values from the table column the question asks for, in some
    # column order. An empty result fits trivially and falls through to the row advice.
    perms = list(itertools.permutations(range(cols)))
    sources = [None if s is None else {cell(r[0]) for r in db.execute(s)} for s in q["sources"]]
    if not columns_fit(actual, cols, sources):
        return f"{label} should show {' and '.join(q['columns'])}: check which columns you chose"
    if len(actual) != len(want):
        nudge = q["too_many"] if len(actual) > len(want) else q["too_few"]
        word = "row" if len(actual) == 1 else "rows"
        return f"{label} returned {len(actual)} {word}, expected {len(want)}: {nudge}"

    # Any column order passes: try each order of the learner's columns. p[i] is the learner's
    # column that holds the question's column i.
    fits = [p for p in perms if same([tuple(r[p[i]] for i in range(cols)) for r in actual], want, q["ordered"])]
    if fits:
        return label_problem(label, names, q, fits) or alias_problem(label, names, q)
    for p in perms:
        moved = [tuple(r[i] for i in p) for r in actual]
        if sorted(moved) == sorted(want):
            return f"{label} has the right rows in the wrong order: {q['order']}"
    # Wrong rows: name the first one that shouldn't be there, in the learner's column order.
    wanted = {tuple(sorted(r)) for r in want}
    for r in actual:
        if tuple(sorted(r)) not in wanted:
            msg = f"{label} shows the row {show(r)}, which isn't part of the answer"
            if "wrong_rows" in q:
                msg += f": {q['wrong_rows']}"
            return msg
    return f"{label} doesn't show the right rows: check which columns you chose"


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


def main(report, seed, questions):
    """Run the check named by the first argument (q1, q2, ...) and print its fail line."""
    keys = "".join(questions)
    goal = sys.argv[1] if len(sys.argv) > 1 else ""
    failure = None
    if len(goal) == 2 and goal[0] == "q" and goal[1] in questions:
        n = goal[1]
        q = questions[n]
        path = os.path.join(os.environ["WORK_DIR"], report)
        try:
            with open(path, encoding="utf-8", errors="replace") as f:
                text = f.read()
        except FileNotFoundError:
            failure = f"{report} doesn't exist yet"
        else:
            with open(os.path.join(os.environ["MODULE_DIR"], "_data", seed), encoding="utf-8") as f:
                failure = check_question(n, q, text, f.read(), report, keys)
    else:
        failure = f"unknown goal '{goal}'"
    if failure:
        print(json.dumps({"fail": failure}))
    sys.exit(0)
