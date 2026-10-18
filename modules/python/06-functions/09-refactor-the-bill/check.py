"""Checks one goal of the refactor-the-bill project, named by the first argument.

The function goals call format_line, apply_discount and fewest_friends with new
arguments. The receipt goal runs main.py on bill-with-budget's six bills (the table is
copied here, not imported) and needs the receipt unchanged, line for line
(spaces at the ends of lines and blank lines at the end are ignored, as in bill-with-budget).
"""

import ast
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
goal = sys.argv[1]

FUNCTIONS = {
    "format_line": ["quantity", "name", "cost"],
    "apply_discount": ["total"],
    "fewest_friends": ["to_pay", "max_share"],
}
MAX_SHARE = 2000
STARTER = [("Pizza", 1850, 2), ("Tap water", 0, 4), ("Garlic bread", 650, 1), ("Lemonade", 425, 4), ("Tiramisu", 1200, 1), ("Mints", 50, 3)]
# (items, budget). Each item is (name, price, quantity). The same six bills as bill-with-budget.
BILLS = [
    (STARTER, 7000),  # the starter: Tiramisu would go over, Mints would still fit
    (STARTER, 7250),  # Tiramisu takes it to exactly the budget, so it's in; Mints isn't
    ([("Tap water", 0, 2), ("Steak", 4500, 1), ("Bread roll", 0, 3)], 10000),  # free first and last; 3 friends
    ([("Soup", 1500, 2), ("Banquet", 9000, 1), ("Bread", 400, 2)], 5000),  # stops at the second item
    ([("Curry", 2000, 2)], 9000),  # 4000 to pay is exactly two $20 shares
    ([("Wings", 1000, 3), ("Water jug", 0, 2), ("Cola", 250, 10), ("Cake", 750, 2), ("Chips", 500, 5)], 10000),
    # 9500: free delivery, bulk and many tags, 5 friends
]


def tag(qty):
    if qty >= 10:
        return " (bulk)"
    if qty >= 5:
        return " (many)"
    return ""


def work_out(items, budget):
    """The receipt lines bill-with-budget prints for one bill."""
    lines, kept, total = [], 0, 0
    for name, price, qty in items:
        if price == 0:
            continue
        cost = price * qty
        if total + cost > budget:
            lines.append(f"Over budget: {name} and anything after it left off (items kept: {kept})")
            break
        kept += 1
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
    return lines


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


def q(line):
    return f'"{line}"'


def shape(name):
    """A fail message if the def is missing or takes the wrong parameters, else None."""
    params = checkkit.function_params(path, name)
    want = FUNCTIONS[name]
    if params is None:
        return f"define {name} with def, at the left edge of main.py, above the code that uses it"
    got = [p for p, _ in params]
    if len(got) != len(want):
        s = "" if len(want) == 1 else "s"
        return f"{name} should take {len(want)} parameter{s}: {', '.join(want)}"
    if sorted(got) == sorted(want) and got != want:
        return f"{name}'s parameters should be in this order: {', '.join(want)}"
    return None


def calling(m, name, cases):
    """Call name on each (args, want) pair. Returns a fail message or None; the expected value is never shown."""
    for args, want in cases:
        shown = f"{name}({', '.join(repr(a) for a in args)})"
        value, printed = checkkit.call(m, name, args)
        if value is None:
            if printed.strip():
                return f"{name} printed its result but gave back None: return it instead, and print it where you call it"
            return f"{shown} gave back None: end {name} with return"
        msg = checkkit.expect_equal(value, want, shown)
        if msg:
            return msg
    return None


def while_inside(name):
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    defs = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == name]
    return bool(defs) and any(isinstance(n, ast.While) for n in ast.walk(defs[-1]))


FORMAT_CASES = [
    ((4, "Lemonade", 1700), "4 x Lemonade: 1700 cents"),
    ((5, "Cola", 1250), "5 x Cola: 1250 cents (many)"),
    ((9, "Scone", 2700), "9 x Scone: 2700 cents (many)"),
    ((10, "Mints", 500), "10 x Mints: 500 cents (bulk)"),
]
DISCOUNT_CASES = [((4999,), 0), ((5000,), 500), ((6050,), 605), ((18800,), 1880)]
FRIENDS_CASES = [((1999,), 1), ((2000,), 1), ((2001,), 2), ((4000,), 2), ((5445,), 3), ((4000, 1500), 3), ((0,), 1)]

fails = []
# A syntax error stops here with the usual message; then one plain run, so a loop that
# never ends fails in 3 s, not after 15 s for every goal.
checkkit.has_node(path, "FunctionDef")
checkkit.run_script(path, timeout=3)

if goal == "format":
    msg = shape("format_line")
    if not msg:
        msg = calling(checkkit.load_module(path), "format_line", FORMAT_CASES)
    if msg and "isn't right" in msg:
        msg = msg.split(", which isn't right")[0] + ", which isn't the item's line — check the tag and the spacing"
    fails = [msg] if msg else []
elif goal == "discount":
    msg = shape("apply_discount") or calling(checkkit.load_module(path), "apply_discount", DISCOUNT_CASES)
    fails = [msg] if msg else []
elif goal == "friends":
    msg = shape("fewest_friends")
    if not msg:
        params = checkkit.function_params(path, "fewest_friends")
        default = params[1][1]
        if default is checkkit.NO_DEFAULT:
            msg = "give max_share a default in the def line, so fewest_friends(to_pay) works on its own"
        elif default is not checkkit.NOT_CONSTANT and (default != MAX_SHARE or isinstance(default, bool)):
            # A default that is a name (max_share=max_share) is judged by the calls below.
            msg = "max_share's default should be the most one friend pays, in cents, as in the brief"
        elif not while_inside("fewest_friends"):
            msg = "move the while loop into fewest_friends: the function finds the count, and the bill calls it"
        else:
            msg = calling(checkkit.load_module(path), "fewest_friends", FRIENDS_CASES)
            if msg and msg.startswith("fewest_friends(0) is 0"):
                msg = "fewest_friends(0) gave back 0, which isn't right — even an empty bill needs someone to pay it, so start the count as your while loop did before"
    fails = [msg] if msg else []
elif goal == "no-print":
    m = None
    samples = {"format_line": (4, "Lemonade", 1700), "apply_discount": (6050,), "fewest_friends": (5445, MAX_SHARE)}
    for name, args in samples.items():
        msg = shape(name)
        if msg:
            fails = [msg]
            break
        m = m or checkkit.load_module(path)
        _, printed = checkkit.call(m, name, args)
        if printed.strip():
            fails = [f"{name} prints when it's called: it should only return its result, and the bill prints it"]
            break
elif goal == "uses":
    for name in FUNCTIONS:
        msg = shape(name)
        if msg:
            fails = [msg]
            break
        if not checkkit.calls_name(path, name):
            fails = [f"the bill doesn't call {name} yet: use it in place of the code it replaces"]
            break
elif goal == "receipt":
    for items, budget in BILLS:
        want = work_out(items, budget)
        out = checkkit.run_with(path, values(items, budget), label(items, budget))
        got = [line.rstrip() for line in out.rstrip().splitlines()]
        if got == want:
            continue
        head = label(items, budget)
        for i, line in enumerate(want):
            have = got[i] if i < len(got) else None
            if have != line:
                if have is None:
                    fails = [f"{head}, the receipt stops after line {i}: it should have {len(want)} lines, as before"]
                else:
                    fails = [f"{head}, receipt line {i + 1} has changed: it's {q(have)} — it must print exactly as before"]
                break
        else:
            fails = [f"{head}, the receipt should be {len(want)} lines, as before, but {len(got)} were printed"]
        break
elif goal == "docstrings":
    for name in FUNCTIONS:
        doc = checkkit.docstring_of(path, name)
        if doc is None or not doc.strip():
            fails = [f"give {name} a docstring: a string in quotes as the first line inside its def"]
            break
else:
    fails = [f"unknown goal {goal!r}"]
checkkit.report(fails)
