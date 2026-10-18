"""Case 1's own part of the checks: its seed, clue tables and accusation patterns.

The engine is casecheck.py (the same file in every case module); see its docstring for the
shape of SEED, CLUES, LABELS and GOALS, and rows_clue for the keys of a clue table.
Lessons run the engine:

    python3 "$MODULE_DIR/_lib/casecheck.py" rows as-of
    python3 "$MODULE_DIR/_lib/casecheck.py" accuse day

Verified against _data/dashboard.sql with /usr/bin/sqlite3 3.54.0.
"""

import re

from casecheck import COUNT_MARKER, STRETCH_MARKER, corrected_count, fail, from_data, section, stretch_result

SEED = "dashboard.sql"


def one_row_with(value):
    """A wrong-turn test: the result is one row, and one of its cells is value."""
    return lambda rows, names: len(rows) == 1 and value in rows[0]


# ---------------------------------------------------------------------------------------
# Clue lessons

CLUES = {
    # Clue 1. The tile's own query, with the day shown next to the pct.
    "as-of": {
        "rows": [("2026-10-19", 99.1)],
        "columns": ("day", "pct"),
        "show": "the day and the pct",
        "wrong": [
            (one_row_with("2026-10-15"), "that row has 99.1 too, but it isn't the one the tile picks. Sort the way the tile does, by day, newest first"),
            (one_row_with("1190"), "1190 is the deliveries count. Show the pct, as the tile does, and the day"),
        ],
        "rowcount": {3: "keep the tile's LIMIT 1: the tile shows one row"},
        "fallback": "keep the tile's ORDER BY and LIMIT, and show the day as well as the pct",
    },
    # Clue 2. How the load job's runs ended, and at what log level.
    "gave-up": {
        "rows": [("gave_up", "INFO", 16), ("success", "INFO", 6)],
        "columns": ("status", "log_level", None),
        "show": "the status, the log_level and the count",
        "wrong": [
            ([("gave_up", "INFO", 16)], "that's only the give-ups. Show the job's whole week: both outcomes"),
            (one_row_with("22"), "that puts all 22 runs in one group. Keep the groups by status, and show the log_level too"),
        ],
        "rowcount": {22: "that lists every run. Keep the COUNT(*) and the GROUP BY, so each group is one row"},
        "fallback": "keep the starter's count by status, and show the log_level too",
    },
    # Clue 3. When ontime_daily was last rebuilt, next to the newest day it has numbers for.
    "wrong-clock": {
        "rows": [("2026-10-22 14:00", "2026-10-19")],
        "columns": ("built_at", "day"),
        "show": "when ontime_daily was last rebuilt, and the newest day it has numbers for",
        "wrong": [
            (one_row_with("2026-10-19 22:00"), "that's when the warehouse table was loaded. Ask ontime_daily, the table the tile reads"),
            (one_row_with("2026-10-15"), "that's the oldest day in the table. You want the newest"),
        ],
        "rowcount": {3: "one row is enough: the latest rebuild and the newest day"},
        "fallback": "show two things from ontime_daily: when it was last rebuilt, and the newest day it has numbers for",
    },
    # Clue 4. Give-ups up to and including the first alert.
    "the-threshold": {
        "rows": [(12,)],
        "columns": None,
        "show": "the number of give-ups",
        "text": [
            (r"YYYY|HH:MM", "put the first alert's time in place of YYYY-MM-DD HH:MM, written the same way"),
            (r"(<|>|\bbetween|\band)\s*=?\s*'(?!\d{4}-\d\d-\d\d)", "write the time exactly the way alert_events does, like '2026-10-20 06:00'"),
        ],
        "wrong": [
            ([(11,)], "count the run that triggered the alert too"),
            ([(16,)], "that's every give-up this week. Count only up to the first alert"),
            ([(22,)], "that counts the runs that succeeded too. Keep status = 'gave_up'"),
            ([(18,)], "that counts the runs that succeeded too. Keep status = 'gave_up'"),
            ([(0,)], "nothing matched. Check that the status is written 'gave_up', in small letters"),
            ([(6,)], "that stops at the very start of the alert's day. Add the time of day too"),
        ],
        "fallback": "find when the first alert fired in alert_events, and count the give-ups up to and including that time",
    },
    # Clue 5. How many alerts had each outcome.
    "the-mute": {
        "rows": [("sent", 1), ("suppressed", 4)],
        "columns": ("outcome", None),
        "show": "each outcome and how many alerts had it",
        "wrong": [
            (one_row_with("5"), "that counts all five alerts together. Make one group per outcome"),
        ],
        "rowcount": {5: "that lists each alert. Count them by outcome instead"},
        "fallback": "count how many alerts had each outcome",
    },
}


# ---------------------------------------------------------------------------------------
# The accusation. The labels follow the clues, in order.

# Monday 19 October, however it's written: 2026-10-19, 19/10, 19 Oct, October 19th, Mon.
# The whole answer is words and the numbers 19, 10 and 2026, with Monday or 19 among them:
# so 19:00, and anything that also names the 15th, the 22nd or Thursday, fails. Words may
# not start with "thu". The no-SQL boxes (02-without-sql) use the same pattern.
DAY_WORD = r"(?:[a-su-z][a-z]*|t(?:[a-gi-z][a-z]*|h(?:[a-tv-z][a-z]*)?)?)"
DAY = r"\W*(?:(?:" + DAY_WORD + r"|19(?:st|th)?|10|2026)\W+)*(?:mon(?:day)?|19(?:st|th)?)(?:\W+(?:" + DAY_WORD + r"|19(?:st|th)?|10|2026))*\W*"
JOB = r"deliver\w*[\s_-]*load|\bload(ing)?\s+job"
CLOCK = r"built|rebuil|build[\s_-]*time(stamp)?|load(ed)?[\s_-]*time|last[\s_-]*run|run[\s_-]*time|\bran\b"
SETTING = r"\b12\b|twelve|threshold"
SILENCE = r"mut|suppress|snooz"

LABELS = {
    "day": (
        "day the tile is really showing",
        lambda v: re.fullmatch(DAY, v) is not None,
        [
            (r"22|thu|today|now", "that's today, which is what the tile wants you to think (clue 1)"),
            (r"15", "that day has 99.1% too, but it isn't the one the tile picks (clue 1)"),
            (r"20|21|tue|wed", "the scanners went down on Tuesday. Which day is the tile's figure from? (clue 1)"),
        ],
        "which day's figure does the tile show? Look at how its query sorts (clue 1)",
    ),
    "job": (
        "job that gave up",
        JOB,
        [
            (r"build|ontime", "build_ontime_daily succeeded every hour: it rebuilt from what it had (clue 2)"),
            (r"depot|api", "the depot API went down, but which job gave up on it quietly? (clue 2)"),
        ],
        "which job's runs gave up this week? (clue 2)",
    ),
    "clock": (
        "what the freshness check measured",
        CLOCK,
        [
            (r"loaded", "loaded_at belongs to the warehouse table. Which column of ontime_daily did the check measure? (clue 3)"),
            (r"age", "age_hours is the check's answer. Which column did it work it out from? (clue 3)"),
            (r"\bday\b|data[\s_-]*time|as[\s_-]*of", "that's what it should have measured. What did it measure instead? (clue 3)"),
        ],
        "which column did the freshness check measure? (clue 3)",
    ),
    "setting": (
        "setting that delayed the alert",
        SETTING,
        [
            (r"mut|suppress", "that came after. What made the alert wait two days? (clue 4)"),
            (r"retr|\b3\b|three", "the retries are how the job gave up. What made the alert wait? (clue 4)"),
        ],
        "what made the alert wait for two days of give-ups? (clue 4)",
    ),
    "silence": (
        "what silenced the alert",
        SILENCE,
        [
            (r"thresh|\b12\b|twelve", "that delayed the alert. What happened once it was sent? (clue 5)"),
        ],
        "what happened to the alerts after the first one was sent? (clue 5)",
    ),
}


DAY_FIRST = re.compile(r"'\s*\d{1,2}[/.-]\d{1,2}[/.-]\d{2,4}")


def accuse_count(text):
    part = section(text, COUNT_MARKER, STRETCH_MARKER) or ""
    if DAY_FIRST.search(part):
        fail("write days the way depot_daily does, year first, like '2026-10-20'")
        return
    v = corrected_count(text)
    if v is None:
        return
    nudges = {
        "752": None,
        "763": "Monday was a normal day: start from Tuesday 20 October",
        "787": "that's the whole export. Start from Tuesday 20 October",
        "NULL": "the warehouse has nothing after Monday: use the depot's own figures, depot_daily",
        "2323": "that's the on-time count. You want the late ones",
        "3075": "that's every delivery from Tuesday to Thursday. You want the late ones",
        "523": "that leaves out Thursday. Count up to today",
        "566": "that starts on Wednesday. Include Tuesday 20 October too",
        "0": "nothing matched. Days are written like '2026-10-20'",
    }
    if v in nudges:
        if nudges[v]:
            fail(f"your count is {v}: {nudges[v]}")
        else:
            from_data(text, "count")
        return
    fail(f"your count is {v}, which isn't the number of late deliveries from Tuesday to Thursday yet")


TRUE_RATE = 100 * 2323 / 3075  # 75.54…


def accuse_rate(text):
    got = stretch_result(text)
    if got is None:
        return
    rows, names = got
    if len(rows) != 1 or len(names) != 1:
        fail(f"the on-time rate should be one number, but your query shows {len(rows)} rows and {len(names)} columns")
        return
    v = rows[0][0]
    try:
        x = float(v.strip().rstrip("%").strip())
    except ValueError:
        fail(f"your rate is {v}, which isn't a number yet")
        return
    # Rounded or not, as a percentage (75.5) or as a fraction (0.755).
    if abs(x - TRUE_RATE) < 0.05 or abs(x - TRUE_RATE / 100) < 0.0005:
        from_data(text, "stretch")
        return
    if x in (0, 75):
        fail(f"your rate is {v}: SQLite dropped the decimals, because a whole number divided by a whole number gives a whole number. Write 100.0, not 100")
    elif abs(x - (100 - TRUE_RATE)) < 0.05:
        fail(f"your rate is {v}: that's the share that was late. You want the share on time")
    elif abs(x - 99.1) < 0.05:
        fail(f"your rate is {v}: that's the tile's number")
    elif abs(x - 100 * 3502 / 4265) < 0.05:
        fail(f"your rate is {v}: Monday was a normal day. Start from Tuesday 20 October")
    elif abs(x - 100 * 5862 / 6649) < 0.05:
        fail(f"your rate is {v}: that's the whole export. Start from Tuesday 20 October")
    else:
        fail(f"your rate is {v}: work out on-time deliveries as a percentage of all deliveries, Tuesday to Thursday")


GOALS = {"count": accuse_count, "rate": accuse_rate}
