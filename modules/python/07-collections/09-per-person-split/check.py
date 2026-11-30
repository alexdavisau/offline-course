"""Checks one goal of the per-person-split project, named by the first argument.

Every goal runs main.py with other lists swapped in for orders. Each order is
(person, item, price in cents, quantity), and no two orders cost the same.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
goal = sys.argv[1]

STARTER = [("Mia", "Pizza", 1850, 1), ("Sam", "Lemonade", 425, 2), ("Mia", "Garlic bread", 650, 1),
           ("Ava", "Pasta", 1700, 1), ("Sam", "Tiramisu", 1200, 1), ("Ava", "Tap water", 0, 2)]
ORDER_LISTS = [
    STARTER,
    [("Zoe", "Soup", 1500, 1), ("Abe", "Bread", 400, 5), ("Zoe", "Tea", 0, 1)],
    [("Kim", "Tap water", 0, 3)],
    [("Lou", "Curry", 2000, 2), ("Ben", "Rice", 300, 4), ("Cy", "Naan", 450, 2), ("Ben", "Lassi", 550, 1),
     ("Dot", "Dahl", 1800, 1), ("Cy", "Curry", 2000, 1)],
]


def label(orders):
    if orders == STARTER:
        return "with the starting orders"
    return "with the orders " + ", ".join(f"{p} {i}" for p, i, _, _ in orders)


def work_out(orders):
    owes = {}
    for person, _, price, qty in orders:
        owes[person] = owes.get(person, 0) + price * qty
    lines = [f"{p} owes ${c // 100} and {c % 100} cents" for p, c in sorted(owes.items())]
    lines.append(f"People: {len(owes)}")
    person, item, _, _ = max(orders, key=lambda o: o[2] * o[3])
    lines.append(f"Dearest order: {item} for {person}")
    return owes, lines


def q(line):
    return f'"{line}"'


fails = []
for orders in ORDER_LISTS:
    head = label(orders)
    owes, want = work_out(orders)
    n = len(owes)
    if goal == "owes":
        m = checkkit.load_with(path, {"orders": orders}, head)
        if not hasattr(m, "owes"):
            fails = ["owes isn't defined in main.py: make it a dict before the printing starts"]
        elif not isinstance(m.owes, dict):
            fails = [f"owes should be a dict, but it's {m.owes!r}"]
        elif set(m.owes) != set(owes):
            missing = sorted(set(owes) - set(m.owes))
            if missing:
                fails = [f"{head}, owes has no entry for {missing[0]} — everyone who ordered needs one, even at 0"]
            else:
                fails = [f"{head}, owes has the keys {sorted(m.owes)!r}, which aren't just the people who ordered"]
        else:
            for person in sorted(owes):
                msg = checkkit.expect_equal(m.owes[person], owes[person], f"{head}, owes[{person!r}]")
                if msg:
                    fails = [msg + " — add up price times quantity for each of their orders"]
                    break
    else:
        got = [line.rstrip() for line in checkkit.run_with(path, {"orders": orders}, head).rstrip().splitlines()]
        if goal == "lines":
            if got[:n] != want[:n]:
                fails = [f"{head}, the first {n} line{'s' if n > 1 else ''} should be one per person, A to Z, but they're "
                         + (" then ".join(q(x) for x in got[:n]) or "nothing")]
        elif goal == "people":
            have = got[n] if len(got) > n else None
            if have != want[n]:
                fails = [f"{head}, the line after the people's lines should be the people count, but it's "
                         + (q(have) if have is not None else "missing")]
        elif goal == "dearest":
            have = got[n + 1] if len(got) > n + 1 else None
            if have != want[n + 1]:
                fails = [f"{head}, the last line should name the dearest order, but it's "
                         + (q(have) if have is not None else "missing")]
        else:
            fails = [f"unknown goal {goal!r}"]
    if fails:
        break
checkkit.report(fails)
