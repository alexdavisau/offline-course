"""Checks one goal of the bill-any-items project, named by the first argument.

Most goals run main.py on seven bills, swapping in all three lists at once, so the
bill has 1 to 6 items, adds up either side of $50 and $80, and has quantities of
4, 5, 9 and 10 (either side of the tag boundaries).
"""

import ast
import os
import re
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
goal = sys.argv[1]

FRIENDS = 4
STARTER = (["Pizza", "Garlic bread", "Lemonade"], [1850, 650, 425], [2, 1, 4])
# (name, price, quantity) for each item of each bill.
BILLS = [
    [("Steak", 4500, 1)],  # 4500: one item, no discount
    [("Soup", 1500, 2), ("Bread", 1000, 2)],  # 5000: the discount starts here
    [("Pizza", 1850, 2), ("Garlic bread", 650, 1), ("Lemonade", 425, 4)],  # 6050: the starter; qty 4 has no tag
    [("Wings", 1000, 3), ("Chips", 500, 2), ("Cola", 250, 10), ("Cake", 750, 2)],  # 8000: no free delivery; 10 is bulk
    [("Pasta", 1200, 5), ("Water", 100, 10), ("Juice", 500, 2), ("Gum", 10, 1)],  # 8010: free delivery; 5 is many
    [
        ("Pizza", 1850, 4),
        ("Salad", 900, 1),
        ("Soup", 700, 9),
        ("Bread", 400, 3),
        ("Wine", 2200, 1),
        ("Cake", 800, 1),
    ],  # 18800: six items; 9 is many, not bulk
    [("Water", 100, 10), ("Pasta", 1200, 5)],  # 7000: the tags follow the quantity, not the name
]
TAG = re.compile(r" \((bulk|many)\)$")
ITEM = re.compile(r"^\d+ x ")


def tag(qty):
    if qty >= 10:
        return " (bulk)"
    if qty >= 5:
        return " (many)"
    return ""


def receipt(bill):
    total = sum(p * q for _, p, q in bill)
    lines = [f"{q} x {n}: {p * q} cents{tag(q)}" for n, p, q in bill]
    discount = total // 10 if total >= 5000 else 0
    to_pay = total - discount
    lines.append(f"Total: ${total // 100} and {total % 100} cents")
    lines.append(f"Discount: {discount} cents" if discount else "Discount: none")
    lines.append(f"To pay: ${to_pay // 100} and {to_pay % 100} cents")
    if total > 8000:
        lines.append("Free delivery")
    lines.append(f"Each of {FRIENDS} friends pays ${to_pay // (FRIENDS * 100)}")
    lines.append(f"Left over: {to_pay % (FRIENDS * 100)} cents")
    return total, lines


def values(bill):
    return {"names": [n for n, _, _ in bill], "prices": [p for _, p, _ in bill], "quantities": [q for _, _, q in bill]}


def label(bill):
    total = sum(p * q for _, p, q in bill)
    return f"with {len(bill)} item{'s' if len(bill) != 1 else ''} adding up to {total} cents"


def printed(bill):
    out = checkkit.run_with(path, values(bill), label(bill))
    return [line.rstrip() for line in out.rstrip().splitlines()]


def q(line):
    return f'"{line}"'


def item_lines(want, got):
    return f"there should be {len(want)} item line{'s' if len(want) != 1 else ''}, but main.py printed {len(got)}"


def missing_lists():
    """The three lists the brief asks for that aren't set at the top of main.py."""
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    top = {t.id for n in tree.body if isinstance(n, ast.Assign) for t in n.targets if isinstance(t, ast.Name)}
    return [name for name in ("names", "prices", "quantities") if name not in top]


def compare_items(strip_tags):
    for bill in BILLS:
        _, want = receipt(bill)
        want = [line for line in want if ITEM.match(line)]
        got = [line for line in printed(bill) if ITEM.match(line)]
        if strip_tags:
            want = [TAG.sub("", line) for line in want]
            got = [TAG.sub("", line) for line in got]
        if got == want:
            continue
        head = label(bill)
        if len(got) < len(want):
            return [f"{head}, {item_lines(want, got)} — check that the loop goes over every position in the lists"]
        if len(got) > len(want):
            return [f"{head}, {item_lines(want, got)} — is the old code for item_1 to item_3 still there?"]
        for w, g in zip(want, got):
            if w != g:
                return [f"{head}, the item line {q(w)} is printed as {q(g)}"]
    return []


fails = []
checkkit.load_module(path)  # stops on a syntax error or crash, before any swap
missing = missing_lists()
if missing and goal != "lists":
    fails = [
        f"make the list{'s' if len(missing) > 1 else ''} {' and '.join([', '.join(missing[:-1]), missing[-1]] if len(missing) > 1 else missing)} near the top of main.py first (step 1 of the brief): "
        "this goal tries other bills by swapping them in"
    ]
elif goal == "lists":
    m = checkkit.load_module(path)
    names, prices, quantities = STARTER
    fails = checkkit.expect_values(m, {"names": names, "prices": prices, "quantities": quantities})
elif goal == "lines":
    fails = compare_items(strip_tags=True)
elif goal == "tags":
    fails = compare_items(strip_tags=False)
elif goal in ("total", "costs"):
    for bill in BILLS:
        m = checkkit.load_with(path, values(bill), label(bill))
        want = {"total": sum(p * q for _, p, q in bill)} if goal == "total" else {"costs": [p * q for _, p, q in bill]}
        msgs = checkkit.expect_values(m, want, exact_type=False)
        if msgs:
            fails = [f"{label(bill)}, {msgs[0]}"]
            break
elif goal == "rules":
    for bill in BILLS:
        total, want = receipt(bill)
        got = printed(bill)
        wanted = [line for line in want if line.startswith("Discount:")]
        found = [line for line in got if line.startswith("Discount:")]
        if found != wanted:
            fails = [
                f"{label(bill)}, print one line {q(wanted[0])}"
                + (f", not {q(found[0])}" if len(found) == 1 else f", but {len(found)} lines start with \"Discount:\"")
            ]
            break
        n = got.count("Free delivery")
        if total > 8000 and n != 1:
            fails = [
                f'{label(bill)}, print one "Free delivery" line: over $80 means total is more than 8000 cents, '
                "before the discount"
            ]
            break
        if total <= 8000 and n != 0:
            fails = [
                f'{label(bill)}, there should be no "Free delivery" line: '
                "it's only for totals over $80 (8000 cents), before the discount"
            ]
            break
elif goal == "receipt":
    for bill in BILLS:
        _, want = receipt(bill)
        got = printed(bill)
        if got == want:
            continue
        for i, line in enumerate(want):
            have = got[i] if i < len(got) else None
            if have != line:
                fails = [
                    f"{label(bill)}, receipt line {i + 1} should be {q(line)} but "
                    + ("is missing" if have is None else f"is {q(have)}")
                ]
                break
        else:
            fails = [f"{label(bill)}, the receipt should be {len(want)} lines, but {len(got)} were printed"]
        break
else:
    fails = [f"unknown goal {goal!r}"]
checkkit.report(fails)
