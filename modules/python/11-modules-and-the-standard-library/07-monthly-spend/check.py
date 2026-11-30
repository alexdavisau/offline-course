"""Checks one goal of the monthly-spend project, named by the first argument.

Each goal runs main.py with data_file pointing at the check's own JSON files, summary_file at
a new file, and offset_hours swapped in.
"""

import json
import os
import sys
import tempfile
from collections import Counter
from datetime import datetime, timedelta, timezone

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
goal = sys.argv[1]


def bill(when, place, cents):
    return {"when": when, "place": place, "cents": cents}


STARTER = [
    bill("2026-03-02T21:15:00+00:00", "Bakery", 1250), bill("2026-03-09T01:40:00+00:00", "Grocer", 8735),
    bill("2026-03-15T22:05:00+00:00", "Bakery", 960), bill("2026-03-31T18:30:00+00:00", "Cinema", 3800),
    bill("2026-04-11T03:00:00+00:00", "Bakery", 1430), bill("2026-04-30T23:10:00+00:00", "Grocer", 6020),
]
THREE = [
    bill("2026-06-30T20:00:00+00:00", "Pool", 900), bill("2026-07-01T02:00:00+00:00", "Fuel", 6450),
    bill("2026-07-14T09:30:00+00:00", "Pool", 900), bill("2026-07-31T21:00:00+00:00", "Florist", 3500),
    bill("2026-08-01T03:30:00+00:00", "Pool", 900), bill("2026-08-20T11:11:00+00:00", "Hardware", 12999),
    bill("2026-08-31T13:59:00+00:00", "Pool", 905),
]
ONE = [bill("2026-01-01T00:30:00+00:00", "Fireworks", 2000)]


def summary(bills, offset):
    zone = timezone(timedelta(hours=offset))
    months = {}
    for b in bills:
        m = datetime.fromisoformat(b["when"]).astimezone(zone).strftime("%Y-%m")
        months[m] = months.get(m, 0) + b["cents"]
    place, visits = Counter(b["place"] for b in bills).most_common(1)[0]
    lines = [f"{m}: ${months[m] / 100:.2f}" for m in sorted(months)]
    lines.append(f"Most visited: {place} ({visits} visits)")
    return lines, {"offset_hours": offset, "months": months, "most_visited": place}


if goal == "months":
    cases = [(STARTER, 10, "the starting bills"), (THREE, 10, "a log over three months")]
elif goal == "offset":
    cases = [(STARTER, -5, "the starting bills"), (STARTER, 0, "the starting bills"), (THREE, 5.5, "a log over three months"),
             (THREE, -5, "a log over three months"), (ONE, -5, "a single bill just after midnight UTC on New Year's Day")]
else:
    cases = [(STARTER, 10, "the starting bills"), (THREE, -5, "a log over three months")]


def q(text):
    return f'"{text}"'


fails = []
with tempfile.TemporaryDirectory() as tmp:
    for i, (bills, offset, what) in enumerate(cases):
        src = os.path.join(tmp, f"spending{i}.json")
        out = os.path.join(tmp, f"summary{i}.json")
        with open(src, "w", encoding="utf-8") as f:
            json.dump(bills, f)
        head = f"with {what} and offset_hours = {offset}"
        printed = checkkit.run_with(path, {"data_file": src, "summary_file": out, "offset_hours": offset}, head)
        got = [x.rstrip() for x in printed.rstrip().splitlines()]
        lines, data = summary(bills, offset)
        n = len(lines) - 1
        if goal in ("months", "offset"):
            if got[:n] != lines[:n]:
                fails = [f"{head}, the month lines are " + (" then ".join(q(x) for x in got[:n]) or "missing")
                         + ", which isn't right — " + ("each bill's month in that zone, oldest first, with two decimal places"
                                                       if goal == "offset" else "one line per month, oldest first, with its total in dollars")]
        elif goal == "place":
            have = got[-1] if got else None
            if have != lines[n]:
                fails = [f"{head}, the last line is " + (q(have) if have is not None else "missing") + ", which isn't the most visited place and its count"]
        elif goal == "summary":
            if not os.path.exists(out):
                fails = [f"{head}, no summary file was written: open summary_file with \"w\" and json.dump to it"]
            else:
                try:
                    with open(out, encoding="utf-8") as f:
                        back = json.load(f)
                except ValueError:
                    fails = [f"{head}, the summary file isn't JSON: write it with json.dump"]
                else:
                    if not isinstance(back, dict) or set(back) != set(data):
                        keys = sorted(back) if isinstance(back, dict) else type(back).__name__
                        fails = [f"{head}, the summary has {keys!r}: it should be an object of just offset_hours, months and most_visited"]
                    elif back != data:
                        wrong = next(k for k in sorted(data) if back[k] != data[k])
                        fails = [f"{head}, the summary's {wrong} is {back[wrong]!r}, which isn't right"]
        else:
            fails = [f"unknown goal {goal!r}"]
        if fails:
            break
checkkit.report(fails)
