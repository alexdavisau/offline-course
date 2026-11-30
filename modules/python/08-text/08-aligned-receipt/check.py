"""Checks one goal of the aligned-receipt project, named by the first argument.

Every goal runs main.py with other lists swapped in for lines. Spaces at the ends of
lines and blank lines at the end are ignored.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
goal = sys.argv[1]

STARTER = ["pizza margherita,1850,2", "  garlic bread ,650,1", "lemonade,425,4", "tiramisu,1200,1"]
LISTS = [
    STARTER,
    ["sticky date pudding with cream,1450,2", "TAP WATER,0,3"],
    ["\tbeef pie ,725,3\n"],
    ["banquet for ten,99500,1", "corkage,1500,2", "cake,4800,1", "candles,50,12", "coffee,450,10"],
]
RULE = "-" * 30


def items(lines):
    out = []
    for line in lines:
        name, price, qty = line.split(",")
        out.append((name.strip().title()[:16], int(qty), int(price) * int(qty)))
    return out


def receipt(lines):
    rows = items(lines)
    total = sum(cost for _, _, cost in rows)
    return (
        [f"{'Item':<16}{'Qty':>5}{'Cost':>9}", RULE]
        + [f"{n:<16}{q:>5}{c / 100:>9.2f}" for n, q, c in rows]
        + [RULE, f"{'Total':<21}{total / 100:>9.2f}"]
    )


def q(text):
    return f'"{text}"'


fails = []
for lines in LISTS:
    head = "with the starting lines" if lines == STARTER else f"with lines = {lines!r}"
    want = receipt(lines)
    got = [x.rstrip() for x in checkkit.run_with(path, {"lines": lines}, head).rstrip().splitlines()]
    rows = items(lines)
    n = len(rows)
    item_lines = got[2:2 + n]
    if len(item_lines) < n:
        fails = [f"{head}, the receipt has {len(got)} lines, which isn't enough for the header, a rule, {n} item{'s' if n > 1 else ''}, a rule and the total"]
        break
    if goal == "names":
        for (name, _, _), line in zip(rows, item_lines):
            if line[:16] != f"{name:<16}" or line[16:17] not in ("", " "):
                fails = [f"{head}, the item line {q(line)} doesn't start with the tidied name, padded to 16 — strip, title-case, and cut to 16 characters"]
                break
    elif goal == "costs":
        for (_, _, cost), line in zip(rows, item_lines):
            shown = line.split()[-1] if line.split() else ""
            if shown != f"{cost / 100:.2f}":
                fails = [f"{head}, the item line {q(line)} doesn't end with its cost in dollars, two decimal places"]
                break
    elif goal == "columns":
        for line, right in zip(item_lines, want[2:2 + n]):
            if line != right:
                fails = [f"{head}, the item line {q(line)} isn't laid out right — name in 16, quantity in 5, cost in 9"]
                break
        if not fails:
            wide = [x for x in got if len(x) != 30]
            if wide:
                fails = [f"{head}, the line {q(wide[0])} is {len(wide[0])} characters wide, not 30"]
    elif goal == "frame":
        checks = [(0, "the header"), (1, "the first rule"), (2 + n, "the second rule"), (3 + n, "the total line")]
        for i, what in checks:
            have = got[i] if i < len(got) else None
            if have != want[i]:
                fails = [f"{head}, {what} is " + (q(have) if have is not None else "missing") + ", which isn't right"]
                break
        if not fails and len(got) != len(want):
            fails = [f"{head}, the receipt should end with the total line, but {len(got) - len(want)} more line(s) follow it"]
    else:
        fails = [f"unknown goal {goal!r}"]
    if fails:
        break
checkkit.report(fails)
