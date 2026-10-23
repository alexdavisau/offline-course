"""The trainer's SQL runner, inside the server's sandbox (Plan 2c Task 5).

    python /runner/sqlrun.py rows|run [--echo] [--secs N]

Reads /job/seed.sql and /job/query.sql exactly as written (every \r kept),
loads the seed into a fresh, hardened in-memory SQLite database and runs the
query as the local app's rusqlite code does (src/check/sql.rs `native_rows`,
src/check/sqlrun.rs `native_run`):

- rows: the query's first statement, as rusqlite's `prepare` takes it (any
  text after it is ignored), for a sql_rows check;
- run:  the script cut into chunks as the sqlite3 CLI reads it, each chunk's
  statements in turn, stopping at the first error, for the SQL Run button.

It prints one JSON object per line, each flushed as it is made, so what was
printed before the sandbox's own deadline stops it is kept:

    {"start": n}                       statement n begins (0: the seed)
    {"echo": "<chunk>"}                an input chunk (run mode, --echo)
    {"columns": [...], "rows": [...]}  a statement's result
    {"ok": true}                       the end, or:
    {"ok": false, "stage": "seed"|"query", "kind": ..., "msg": ..., "statement": n}

and exits 0. A cell is exact: null; {"i": "<int>"}; {"r": "<u64 bit pattern
of the double>"}; {"t": "<base64 of the text's bytes>"}; {"x": "<base64 of the
blob's bytes>"} (run mode sends a blob's bytes as {"t": ...}, which Run shows as
text).
The kinds are "input" (preparing or starting the statement failed), "other"
(stepping it failed), "multiple", "params" (msg: how many parameters it
needs), "dot" (msg: the CLI command), "too_long" and "too_many_rows". The
Rust side (src/sandbox/sql.rs) words the messages, so both engines say the
same thing.
"""

import base64
import json
import re
import sqlite3
import struct
import sys
import time

ROW_CAP = 10_000
LENGTH_LIMIT = 1 << 20
SQL_LENGTH_LIMIT = 256 * 1024
# VM steps between deadline checks.
PROGRESS_STEPS = 1000

PARAMS = re.compile(r"The current statement uses (\d+), and there are 0 supplied")


class Stop(Exception):
    def __init__(self, kind, msg, statement, stage="query"):
        super().__init__(msg)
        self.kind, self.msg, self.statement, self.stage = kind, msg, statement, stage


class Text(bytes):
    """A TEXT value's bytes, told apart from a BLOB's (plain bytes)."""


def cell(v, blob_bytes):
    if v is None:
        return None
    if isinstance(v, int):
        return {"i": str(v)}
    if isinstance(v, float):
        return {"r": str(struct.unpack("<Q", struct.pack("<d", v))[0])}
    b64 = base64.b64encode(v).decode("ascii")
    if isinstance(v, Text) or blob_bytes:
        return {"t": b64}
    return {"x": b64}


def is_space(c):
    return c in " \t\n\v\f\r"


def all_whitespace(z):
    """The CLI's _all_whitespace: only whitespace and complete comments."""
    i, n = 0, len(z)
    while i < n:
        if is_space(z[i]):
            i += 1
        elif z.startswith("/*", i):
            end = z.find("*/", i + 2)
            if end < 0:
                return False
            i = end + 2
        elif z.startswith("--", i):
            end = z.find("\n", i)
            i = n if end < 0 else end
        else:
            return False
    return True


def chunks(script):
    """src/check/sqlrun.rs `chunks`: the script as the CLI reads it."""
    out, pending = [], ""
    lines = script.split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    for line in lines:
        if not pending:
            if all_whitespace(line) or line.startswith("#"):
                out.append((line, "blank"))
                continue
            if line.startswith("."):
                out.append((line, "dot"))
                continue
            pending = line.lstrip(" \t\n\v\f\r")
        else:
            pending += "\n" + line
        if ";" in line and sqlite3.complete_statement(pending):
            out.append((pending, "sql"))
            pending = ""
    if pending and not all_whitespace(pending):
        out.append((pending, "sql"))
    return out


def blank(sql):
    """Nothing but whitespace, ';' and comments (an unclosed /* runs to the
    end), so SQLite prepares no statement from it."""
    i, n = 0, len(sql)
    while i < n:
        if is_space(sql[i]) or sql[i] == ";":
            i += 1
        elif sql.startswith("/*", i):
            end = sql.find("*/", i + 2)
            i = n if end < 0 else end + 2
        elif sql.startswith("--", i):
            end = sql.find("\n", i)
            i = n if end < 0 else end
        else:
            return False
    return True


def statements(sql):
    """The text's statements, as rusqlite's Batch prepares them one by one:
    each ends at the first ';' after which SQLite calls the text complete;
    what's left at the end is the last. Empty ones are dropped."""
    out, start, i = [], 0, 0
    while True:
        j = sql.find(";", i)
        if j < 0:
            break
        if sqlite3.complete_statement(sql[start : j + 1]):
            out.append(sql[start : j + 1])
            start = j + 1
        i = j + 1
    out.append(sql[start:])
    return [s for s in out if not blank(s)]


class Runner:
    def __init__(self, secs):
        self.deadline = time.monotonic() + secs
        self.db = sqlite3.connect(":memory:", isolation_level=None)
        self.db.text_factory = Text
        self.db.setlimit(sqlite3.SQLITE_LIMIT_ATTACHED, 0)
        self.db.setlimit(sqlite3.SQLITE_LIMIT_LENGTH, LENGTH_LIMIT)
        self.db.setlimit(sqlite3.SQLITE_LIMIT_SQL_LENGTH, SQL_LENGTH_LIMIT)
        self.db.set_progress_handler(self.progress, PROGRESS_STEPS)

    def late(self):
        return time.monotonic() >= self.deadline

    def progress(self):
        return 1 if self.late() else 0

    def stop(self, e, kind, statement, stage="query"):
        if self.late():
            return Stop("too_long", "", statement, stage)
        msg = str(e)
        if isinstance(e, sqlite3.ProgrammingError):
            if msg.startswith("You can only execute one statement at a time"):
                return Stop("multiple", "", statement, stage)
            m = PARAMS.search(msg)
            if m:
                return Stop("params", m.group(1), statement, stage)
        return Stop(kind, msg, statement, stage)

    def seed(self, sql):
        emit({"start": 0})
        try:
            self.db.executescript(sql)
        except sqlite3.Error as e:
            raise self.stop(e, "other", 0, "seed")

    def execute(self, sql, n, blob_bytes):
        """Runs statement n and prints its set, or raises Stop."""
        emit({"start": n})
        try:
            cur = self.db.execute(sql)
        except sqlite3.Error as e:
            raise self.stop(e, "input", n)
        columns = [d[0] for d in cur.description or ()]
        rows = []
        try:
            for row in cur:
                if len(rows) == ROW_CAP:
                    raise Stop("too_long" if self.late() else "too_many_rows", "", n)
                rows.append([cell(v, blob_bytes) for v in row])
        except sqlite3.Error as e:
            raise self.stop(e, "other", n)
        emit({"columns": columns, "rows": rows})

    def rows(self, query):
        first = statements(query)[:1]
        if first:
            self.execute(first[0], 1, False)
        else:
            emit({"columns": [], "rows": []})

    def run(self, script, echo):
        n = 0
        for text, kind in chunks(script):
            if echo:
                emit({"echo": text})
            if kind == "blank":
                continue
            if kind == "dot":
                words = text.split()
                raise Stop("dot", words[0] if words else ".", n + 1)
            for sql in statements(text):
                self.execute(sql, n + 1, True)
                n += 1


def emit(obj):
    sys.stdout.write(json.dumps(obj, separators=(",", ":")) + "\n")
    sys.stdout.flush()


def read(path):
    """The file's text exactly: no newline translation (\r\n and a lone \r
    reach SQLite as written, as the local app passes them)."""
    with open(path, "rb") as f:
        return f.read().decode("utf-8")


def main(argv):
    mode, echo, secs = argv[0], "--echo" in argv, 5.0
    if "--secs" in argv:
        secs = float(argv[argv.index("--secs") + 1])
    seed, query = read("/job/seed.sql"), read("/job/query.sql")
    r = Runner(secs)
    try:
        r.seed(seed)
        if mode == "rows":
            r.rows(query)
        else:
            r.run(query, echo)
        emit({"ok": True})
    except Stop as s:
        emit(
            {
                "ok": False,
                "stage": s.stage,
                "kind": s.kind,
                "msg": s.msg,
                "statement": s.statement,
            }
        )


if __name__ == "__main__":
    main(sys.argv[1:])
