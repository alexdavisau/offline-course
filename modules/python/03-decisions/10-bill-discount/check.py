"""Checks one goal of the bill-discount project, named by the first argument.

The receipt goals run main.py several times, each time with different prices and
quantities swapped in, so that the bill adds up to totals either side of $50 and $80.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
goal = sys.argv[1]

NAMES = ["Pizza", "Garlic bread", "Lemonade"]
FRIENDS = 4
# (price, qty) for each of the three items. Every total is a multiple of 10 cents,
# so total // 10 and total - total * 90 // 100 give the same discount.
BILLS = [
    [(1000, 2), (1000, 1), (500, 2)],  # 4000: well under $50
    [(1000, 2), (990, 1), (1000, 2)],  # 4990: just under $50
    [(1000, 2), (1000, 1), (1000, 2)],  # 5000: exactly $50
    [(1850, 2), (650, 1), (425, 4)],  # 6050: the starter's bill
    [(2000, 2), (2000, 1), (1000, 2)],  # 8000: exactly $80
    [(2000, 2), (2010, 1), (1000, 2)],  # 8010: just over $80, but under $80 after the discount
    [(1850, 4), (650, 1), (425, 4)],  # 9750: well over $80
]


def receipt(bill):
    """The receipt the brief asks for, for one bill."""
    lines = [f"{qty} x {name}: {price * qty} cents" for name, (price, qty) in zip(NAMES, bill)]
    total = sum(price * qty for price, qty in bill)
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


def printed_lines(bill, total):
    values = {}
    for i, (price, qty) in enumerate(bill, start=1):
        values[f"price_{i}"] = price
        values[f"qty_{i}"] = qty
    out = checkkit.run_with(path, values, label=f"when the items add up to {total} cents")
    return [line.rstrip() for line in out.rstrip().splitlines()]


def q(line):
    return f'"{line}"'


def check_lines(starts):
    """For each bill, the printed lines starting with each prefix must match the receipt's."""
    for bill in BILLS:
        total, want = receipt(bill)
        got = printed_lines(bill, total)
        for start in starts:
            wanted = [line for line in want if line.startswith(start)]
            found = [line for line in got if line.startswith(start)]
            if found != wanted:
                head = f"when the items add up to {total} cents, the {q(start)} line should be {q(wanted[0])}"
                if not found:
                    return [f"{head}, but there's no line starting {q(start)}"]
                if len(found) > 1:
                    return [f"{head}, but {len(found)} lines start with {q(start)}"]
                return [f"{head} but it is {q(found[0])}"]
    return []


fails = []
if goal == "items":
    m = checkkit.load_module(path)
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
    fails += checkkit.expect_computed(m, path, {"total": 6050}, exact_type=False)
elif goal == "discount":
    fails = check_lines(["Discount:"])
elif goal == "delivery":
    for bill in BILLS:
        total, _ = receipt(bill)
        n = printed_lines(bill, total).count("Free delivery")
        if total > 8000 and n != 1:
            fails = [
                f'when the items add up to {total} cents, print one "Free delivery" line: over $80 means '
                "total is more than 8000 cents, before the discount, so $80.10 counts"
            ]
            break
        if total <= 8000 and n != 0:
            fails = [
                f'when the items add up to {total} cents, there should be no "Free delivery" line: '
                "it's only for totals over $80 (8000 cents), before the discount"
            ]
            break
elif goal == "split":
    fails = check_lines(["To pay:", "Each of", "Left over:"])
elif goal == "receipt":
    for bill in BILLS:
        total, want = receipt(bill)
        got = printed_lines(bill, total)
        if got != want:
            for i, line in enumerate(want):
                have = got[i] if i < len(got) else None
                if have != line:
                    fails = [
                        f"when the items add up to {total} cents, receipt line {i + 1} should be {q(line)} but "
                        + ("is missing" if have is None else f"is {q(have)}")
                    ]
                    break
            else:
                fails = [
                    f"when the items add up to {total} cents, the receipt should be {len(want)} lines, "
                    f"but {len(got)} were printed"
                ]
            break
else:
    fails = [f"unknown goal {goal!r}"]
checkkit.report(fails)
