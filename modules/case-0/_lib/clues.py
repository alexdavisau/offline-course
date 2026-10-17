"""Case 0's own part of the checks: its seed, clue checks and accusation patterns.

The engine is casecheck.py (the same file in every case module); see its docstring for the
shape of SEED, CLUES, LABELS and GOALS. Lessons run the engine:

    python3 "$MODULE_DIR/_lib/casecheck.py" rows counted-twice
    python3 "$MODULE_DIR/_lib/casecheck.py" accuse deprecated
"""

import re

from casecheck import (
    column_sources,
    columns_fit,
    corrected_count,
    fail,
    from_data,
    has_from,
    one_query,
    rows_pass,
    run,
    same_rows,
    stretch_result,
)

SEED = "boardpack.sql"


# ---------------------------------------------------------------------------------------
# Clue lessons


def clue_counted_twice():
    sql = one_query("query.sql")
    if sql is None:
        return
    got = run(sql, "query.sql")
    if got is None:
        return
    if not has_from(sql):
        fail("count from the data, don't type the numbers in: your query needs FROM board_pack_customers")
        return
    rows, names = got
    ncols = len(names)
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
    # Both columns are counts with no column of their own to be named after, so headers
    # aren't checked here: the slide itself calls the row count "customers".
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
    rows, names = got
    ncols = len(names)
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
    if rows_pass(rows, names, want, ("notify_to", "status", "last_opened", None)):
        return
    if "data-alerts@bellbird.example" in rows[0]:
        fail("that's still the healthy monitor: its runs pass. Change the query to look at the one whose runs fail")
    else:
        fail("that isn't the failing monitor's row yet: filter on the runs that fail")


CLUES = {"counted-twice": clue_counted_twice, "empty-inbox": clue_empty_inbox}


# ---------------------------------------------------------------------------------------
# The accusation

# Who owns the board pack: either pack-side role, or the owner named by what they own.
# The no-SQL accusation (02-without-sql/06-the-accusation) uses the same pattern.
OWNER = r"reporting|finance\s+lead|(pack|slide)('s|’s)?\s+owner|owner\s+of\s+the\s+(board\s+)?(pack|slide)"

LABELS = {
    "deprecated": (
        "deprecated table",
        r"customers[\s_]*v1",
        [
            (r"board[\s_]*pack", "that's the feed. Which table feeding it is marked deprecated? (clue 1)"),
            (r"address", "addresses is current. Look for the table marked deprecated (clue 1)"),
            (r"customers", "customers is the current list, the one the pack should use"),
        ],
        "that's not the deprecated table under the board pack: follow the lineage up from the slide (clue 1)",
    ),
    "frozen": (
        "column that stopped updating",
        r"status",
        [
            (r"refresh", "last_refreshed is right up to date, which is why the table looked healthy"),
            (r"closed", "customers_v1 has no closed_on. Which of its columns says whether a customer is active?"),
        ],
        "which column of customers_v1 still says 'active' for customers billing has closed? (clue 2)",
    ),
    "doubling": (
        "table that doubled customers",
        r"address",
        [
            (r"board[\s_]*pack", "that's where the doubling shows. Which table brought the extra rows? (clue 3)"),
            (r"customers", "customers_v1 adds closed customers, not doubles. Which table brought the extra rows? (clue 3)"),
        ],
        "which table, joined in, gave some customers two rows? (clue 3)",
    ),
    "inbox": (
        "inbox the alerts went to",
        r"crm",
        [
            (r"data[\s_-]*alerts", "that inbox is read, and it gets the healthy monitor's alerts"),
        ],
        "where does the failing monitor send its alerts? (clue 4)",
    ),
    "owner": (
        "owner who was never told",
        OWNER,
        [
            (r"data engineer", "the data engineer got both notices"),
            (r"billing", "the billing systems analyst sent the addresses notice, and got it"),
            (r"operations", "the customer operations lead got the customers_v1 notice"),
            (r"junior", "the junior analyst asked the question. Who owns the slide? (clue 5)"),
        ],
        "who owns the board pack slide, and are they on the notices list? (clue 5)",
    ),
}


def accuse_count(text):
    v = corrected_count(text)
    if v is None:
        return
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
        else:
            from_data(text, "count")
        return
    fail(f"your count is {v}, which isn't the true number of active customers yet")


def accuse_region(text):
    got = stretch_result(text)
    if got is None:
        return
    rows, names = got
    if len(names) != 2:
        fail(f"show two columns, the region and its count; your query shows {len(names)}")
        return
    if not columns_fit(rows, 2, column_sources(["SELECT region FROM addresses", None])):
        fail("show two columns: the region and how many active customers it has")
        return
    want = [("Central Coast", "13"), ("Hunter", "10"), ("Illawarra", "9"), ("Blue Mountains", "8")]
    if rows_pass(rows, names, want, ("region", None)):
        from_data(text, "stretch")
        return
    flat = {c for r in rows for c in r}
    if same_rows(rows, [("Central Coast", "17"), ("Hunter", "16"), ("Illawarra", "14"),
                        ("Blue Mountains", "13"), ("Sydney", "3")]):
        fail("those are the board pack's numbers")
    elif "Sydney" in flat:
        fail("Sydney comes from postal addresses, and Bellbird doesn't supply it: count supply addresses only")
    else:
        fail("not yet: count only the customers billing says are active, once each, by their supply address")


GOALS = {"count": accuse_count, "region": accuse_region}
