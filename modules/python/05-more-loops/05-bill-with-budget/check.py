"""Checks one goal of the bill-with-budget project, named by the first argument.

Most goals run main.py on six bills, swapping in the three lists and the budget at
once: free items in different places, a bill that stops part-way, one that adds up to
exactly its budget, and to-pay amounts either side of a whole number of $20 shares.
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

MAX_SHARE = 2000
STARTER = [("Pizza", 1850, 2), ("Tap water", 0, 4), ("Garlic bread", 650, 1), ("Lemonade", 425, 4), ("Tiramisu", 1200, 1), ("Mints", 50, 3)]
# (items, budget). Each item is (name, price, quantity).
BILLS = [
    (STARTER, 7000),  # the starter: Tiramisu would go over, Mints would still fit
    (STARTER, 7250),  # Tiramisu takes it to exactly the budget, so it's in; Mints isn't
    ([("Tap water", 0, 2), ("Steak", 4500, 1), ("Bread roll", 0, 3)], 10000),  # free first and last; 3 friends
    ([("Soup", 1500, 2), ("Banquet", 9000, 1), ("Bread", 400, 2)], 5000),  # stops at the second item
    ([("Curry", 2000, 2)], 9000),  # 4000 to pay is exactly two $20 shares
    ([("Wings", 1000, 3), ("Water jug", 0, 2), ("Cola", 250, 10), ("Cake", 750, 2), ("Chips", 500, 5)], 10000),
    # 9500: free delivery, bulk and many tags, 5 friends
]
ITEM = re.compile(r"^\d+ x ")
FREE_LINE = re.compile(r": 0 cents( \(|$)")


def tag(qty):
    if qty >= 10:
        return " (bulk)"
    if qty >= 5:
        return " (many)"
    return ""


def work_out(items, budget):
    """(lines, costs, total, friends): the receipt the brief asks for, for one bill."""
    lines, costs, total = [], [], 0
    for name, price, qty in items:
        if price == 0:
            continue
        cost = price * qty
        if total + cost > budget:
            lines.append(f"Over budget: {name} and anything after it left off (items kept: {len(costs)})")
            break
        costs.append(cost)
        total += cost
        lines.append(f"{qty} x {name}: {cost} cents{tag(qty)}")
    discount = total // 10 if total >= 5000 else 0
    to_pay = total - discount
    friends = 1
    while to_pay > friends * MAX_SHARE:
        friends += 1
    lines.append(f"Total: ${total // 100} and {total % 100} cents")
    lines.append(f"Discount: {discount} cents" if discount else "Discount: none")
    lines.append(f"To pay: ${to_pay // 100} and {to_pay % 100} cents")
    if total > 8000:
        lines.append("Free delivery")
    lines.append(f"Each of {friends} friends pays ${to_pay // (friends * 100)}")
    lines.append(f"Left over: {to_pay % (friends * 100)} cents")
    return lines, costs, total, friends


def values(items, budget):
    return {
        "names": [n for n, _, _ in items],
        "prices": [p for _, p, _ in items],
        "quantities": [q for _, _, q in items],
        "budget": budget,
    }


def label(items, budget):
    what = "the starting items" if items == STARTER else "the items " + ", ".join(n for n, _, _ in items)
    return f"with {what} and a budget of {budget} cents"


def printed(items, budget):
    out = checkkit.run_with(path, values(items, budget), label(items, budget))
    return [line.rstrip() for line in out.rstrip().splitlines()]


def q(line):
    return f'"{line}"'


def friends_set_in_while():
    """True if some while loop's body changes friends (friends = ... or friends += ...)."""
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    for loop in ast.walk(tree):
        if isinstance(loop, ast.While):
            for n in ast.walk(loop):
                if isinstance(n, ast.Assign):
                    targets = n.targets
                elif isinstance(n, ast.AugAssign):
                    targets = [n.target]
                else:
                    continue
                if any(isinstance(t, ast.Name) and t.id == "friends" for t in targets):
                    return True
    return False


def missing_names():
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    top = {t.id for n in tree.body if isinstance(n, ast.Assign) for t in n.targets if isinstance(t, ast.Name)}
    return [name for name in ("names", "prices", "quantities", "budget") if name not in top]


fails = []
# has_node stops here with the usual message on a syntax error, and its answer is used by
# the while goal. Then one plain run, so a loop that never ends fails in 3 s, not 15.
has_while = checkkit.has_node(path, "While")
checkkit.run_script(path, timeout=3)
missing = missing_names()
if missing:
    fails = [f"main.py should set {' and '.join(missing)} near the top, as the starter did — put that line back"]
elif goal == "while":
    if not (has_while and friends_set_in_while()):
        fails = [
            "find friends with a while loop: start with friends = 1, then add 1 to friends "
            "while to_pay is more than friends * max_share"
        ]
elif goal == "free":
    for items, budget in BILLS:
        got = printed(items, budget)
        if not any(ITEM.match(line) for line in got):
            fails = [f"{label(items, budget)}, print a line for each item that isn't free, as before"]
            break
        for name, price, _ in items:
            shown = [line for line in got if ITEM.match(line) and line.split(": ")[0].split(" x ", 1)[1] == name]
            if price == 0 and shown:
                fails = [f"{label(items, budget)}, {name} is free, so it should have no line: skip it with continue"]
                break
        if fails:
            break
elif goal == "budget":
    for items, budget in BILLS:
        want, _, _, _ = work_out(items, budget)
        got = printed(items, budget)
        want_over = [line for line in want if line.startswith("Over budget:")]
        got_over = [line for line in got if line.startswith("Over budget:")]
        want_items = [line for line in want if ITEM.match(line)]
        got_items = [line for line in got if ITEM.match(line) and " x " in line]
        head = label(items, budget)
        if got_over != want_over:
            if not want_over:
                fails = [f"{head}, everything fits, so there should be no \"Over budget\" line"]
            elif not got_over:
                fails = [f"{head}, print {q(want_over[0])}: that item would take the total over the budget"]
            else:
                fails = [f"{head}, the line should be {q(want_over[0])}, not {q(got_over[0])}"]
            break
        paid = [line for line in got_items if not FREE_LINE.search(line)]
        if paid != want_items:
            extra = [line for line in paid if line not in want_items]
            if extra:
                fails = [
                    f"{head}, {q(extra[0])} shouldn't be on the bill: once an item goes over the budget, "
                    "stop the loop with break, so nothing after it is added"
                ]
            elif len(paid) < len(want_items) and any(p == 0 for _, p, _ in items):
                fails = [
                    f"{head}, the bill should go on to {q(want_items[len(paid)])}: skip a free item with continue, "
                    "which moves on to the next item (break would end the loop there)"
                ]
            else:
                fails = [f"{head}, the items on the bill should be {' then '.join(q(x) for x in want_items)}"]
            break
elif goal == "totals":
    for items, budget in BILLS:
        _, costs, total, _ = work_out(items, budget)
        m = checkkit.load_with(path, values(items, budget), label(items, budget))
        msgs = checkkit.expect_values(m, {"total": total, "costs": costs}, exact_type=False)
        if msgs:
            fails = [f"{label(items, budget)}, {msgs[0]}"]
            break
elif goal == "friends":
    for items, budget in BILLS:
        want, _, total, friends = work_out(items, budget)
        m = checkkit.load_with(path, values(items, budget), label(items, budget))
        msgs = checkkit.expect_values(m, {"friends": friends}, exact_type=False)
        if msgs:
            to_pay = total - (total // 10 if total >= 5000 else 0)
            fails = [
                f"{label(items, budget)}, {msgs[0]}: the bill should come to {to_pay} cents to pay; find the fewest "
                f"friends so nobody pays more than {MAX_SHARE} cents"
            ]
            break
        got = printed(items, budget)
        for start in ("Each of", "Left over:"):
            w = [line for line in want if line.startswith(start)]
            g = [line for line in got if line.startswith(start)]
            if g != w:
                fails = [f"{label(items, budget)}, the {q(start)} line should be {q(w[0])}" + (f", not {q(g[0])}" if g else "")]
                break
        if fails:
            break
elif goal == "receipt":
    for items, budget in BILLS:
        want, _, _, _ = work_out(items, budget)
        got = printed(items, budget)
        if got == want:
            continue
        for i, line in enumerate(want):
            have = got[i] if i < len(got) else None
            if have != line:
                fails = [
                    f"{label(items, budget)}, receipt line {i + 1} should be {q(line)} but "
                    + ("is missing" if have is None else f"is {q(have)}")
                ]
                break
        else:
            fails = [f"{label(items, budget)}, the receipt should be {len(want)} lines, but {len(got)} were printed"]
        break
else:
    fails = [f"unknown goal {goal!r}"]
checkkit.report(fails)
