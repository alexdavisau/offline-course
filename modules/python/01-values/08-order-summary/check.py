"""Checks one goal of the café order project, named by the first argument."""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
goal = sys.argv[1]

FACTS = {
    "item_1": "Flat white",
    "qty_1": 2,
    "price_1": 450,
    "item_2": "Banana bread",
    "qty_2": 1,
    "price_2": 600,
    "loyalty_card": True,
}


def summary(f):
    return [
        "Order summary",
        "Item 1:",
        f["item_1"],
        "Quantity 1:",
        f["qty_1"],
        "Price 1 in cents:",
        f["price_1"],
        "Item 2:",
        f["item_2"],
        "Quantity 2:",
        f["qty_2"],
        "Price 2 in cents:",
        f["price_2"],
        "Loyalty card used:",
        f["loyalty_card"],
    ]


def lines_for(f):
    return [str(v) for v in summary(f)]


def first_difference(printed, want):
    for i, line in enumerate(want):
        got = printed[i] if i < len(printed) else None
        if got != line:
            return f"line {i + 1} should be {line!r} but " + ("is missing" if got is None else f"is {got!r}")
    return f"the summary should be {len(want)} lines, but {len(printed)} were printed"


fails = []
if goal == "facts":
    m = checkkit.load_module(path)
    fails = checkkit.expect_values(m, FACTS)
elif goal == "summary":
    printed = [line.rstrip() for line in checkkit.run_script(path).rstrip().splitlines()]
    want = lines_for(FACTS)
    if printed != want:
        fails.append("summary " + first_difference(printed, want))
elif goal == "variables":
    other = {
        "item_1": "Mocha",
        "qty_1": 3,
        "price_1": 520,
        "item_2": "Scone",
        "qty_2": 4,
        "price_2": 375,
        "loyalty_card": False,
    }
    printed = checkkit.run_with(path, other, "with different values in the variables")
    got = [line.rstrip() for line in printed.rstrip().splitlines()]
    want = lines_for(other)
    if got != want:
        fails.append(
            "when the variables change, the summary should change with them; "
            "print each value with its variable instead of typing it out. "
            + first_difference(got, want)
        )
else:
    fails = [f"unknown goal {goal!r}"]
checkkit.report(fails)
