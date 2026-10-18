"""Checks one goal of the split-the-bill project, named by the first argument."""

import ast
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
goal = sys.argv[1]

RECEIPT = [
    "2 x Pizza: 3700 cents",
    "1 x Garlic bread: 650 cents",
    "4 x Lemonade: 1700 cents",
    "Total: $60 and 50 cents",
    "Each of 4 friends pays $15",
    "Left over: 50 cents",
]


def fstrings_with_slots():
    """How many f-strings in main.py have at least one {} slot."""
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    return sum(
        1
        for n in ast.walk(tree)
        if isinstance(n, ast.JoinedStr) and any(isinstance(v, ast.FormattedValue) for v in n.values)
    )


m = checkkit.load_module(path)
fails = []
if goal == "items":
    fails = checkkit.expect_values(
        m,
        {
            "item_1": "Pizza",
            "price_1": 1850,
            "qty_1": 2,
            "item_2": "Garlic bread",
            "price_2": 650,
            "qty_2": 1,
            "item_3": "Lemonade",
            "price_3": 425,
            "qty_3": 4,
        },
    )
elif goal == "total":
    fails = checkkit.expect_computed(m, path, {"total": 6050}, exact_type=False)
elif goal == "split":
    fails = checkkit.expect_values(m, {"friends": 4})
    fails += checkkit.expect_computed(m, path, {"each": 15, "left_over": 50}, exact_type=False)
elif goal == "receipt":
    printed = [line.rstrip() for line in checkkit.run_script(path).rstrip().splitlines()]
    if printed != RECEIPT:
        for i, want in enumerate(RECEIPT):
            got = printed[i] if i < len(printed) else None
            if got != want:
                fails.append(
                    f"receipt line {i + 1} should be {want!r} but "
                    + ("is missing" if got is None else f"is {got!r}")
                )
                break
        else:
            fails.append(f"the receipt should be {len(RECEIPT)} lines, but {len(printed)} were printed")
elif goal == "fstrings":
    found = fstrings_with_slots()
    if found < len(RECEIPT):
        fails.append(
            f"found {found} f-string(s) with a {{}} slot; print each of the {len(RECEIPT)} receipt lines with one"
        )
else:
    fails = [f"unknown goal {goal!r}"]
checkkit.report(fails)
