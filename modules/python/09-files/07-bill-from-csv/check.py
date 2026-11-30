"""Checks one goal of the bill-from-csv project, named by the first argument.

Each goal runs main.py with orders_file pointing at the check's own CSV files and
receipt_file at a new file in a temporary folder, then reads that file back.
"""

import ast
import os
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
goal = sys.argv[1]

# (label, rows after the header: (name, price, quantity))
BILLS = [
    ("the starting orders.csv", [("Pizza", 1850, 2), ("Tap water", 0, 4), ("Garlic bread", 650, 1), ("Lemonade", 425, 4), ("Ham, cheese and pineapple", 1600, 1)]),
    ("a file whose total is exactly $50", [("Soup, pumpkin", 1500, 2), ("Bread, sourdough", 1000, 2)]),
    ("a file of free items only", [("Tap water", 0, 3), ("Bread roll", 0, 2)]),
    ("a file of eight items", [("Wings", 1000, 3), ("Water jug", 0, 2), ("Cola", 250, 10), ("Cake", 750, 2), ("Chips", 500, 5),
                               ("Dip", 300, 1), ("Salad", 1200, 1), ("Ice cream", 400, 6)]),
]


def csv_text(rows):
    def cell(v):
        v = str(v)
        return f'"{v}"' if "," in v else v
    return "name,price,quantity\n" + "".join(",".join(cell(v) for v in r) + "\n" for r in rows)


def tag(q):
    return " (bulk)" if q >= 10 else " (many)" if q >= 5 else ""


def receipt(rows):
    lines, total = [], 0
    for name, price, qty in rows:
        if price == 0:
            continue
        total += price * qty
        lines.append(f"{qty} x {name}: {price * qty} cents{tag(qty)}")
    discount = total // 10 if total >= 5000 else 0
    to_pay = total - discount
    lines.append(f"Total: ${total // 100} and {total % 100} cents")
    lines.append(f"Discount: {discount} cents" if discount else "Discount: none")
    lines.append(f"To pay: ${to_pay // 100} and {to_pay % 100} cents")
    return lines


def q(text):
    return f'"{text}"'


def opens_outside_with():
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    in_with = set()
    for n in ast.walk(tree):
        if isinstance(n, ast.With):
            for item in n.items:
                in_with.add(id(item.context_expr))
    calls = [n for n in ast.walk(tree) if isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id == "open"]
    return [c for c in calls if id(c) not in in_with]


fails = []
if goal == "with":
    checkkit.has_node(path, "For")  # stops on a syntax error with the usual line
    if not checkkit.has_node(path, ast.With):
        fails = ["open the files in with blocks: with open(...) as f:"]
    elif opens_outside_with():
        fails = ["one open(...) isn't the start of a with block: put every open in a with"]
    checkkit.report(fails)
    sys.exit(0)

with tempfile.TemporaryDirectory() as tmp:
    for i, (what, rows) in enumerate(BILLS):
        head = f"with {what}"
        src = os.path.join(tmp, f"orders{i}.csv")
        out = os.path.join(tmp, f"receipt{i}.txt")
        with open(src, "w", encoding="utf-8", newline="") as f:
            f.write(csv_text(rows))
        printed = checkkit.run_with(path, {"orders_file": src, "receipt_file": out}, head)
        want = receipt(rows)
        n_items = len(want) - 3
        if goal == "printed":
            msg = checkkit.expect_output(printed, [f"Wrote {len(want)} lines"], head)
            if msg:
                fails = [msg]
                break
            continue
        if not os.path.exists(out):
            fails = [f"{head}, no receipt file was written: open receipt_file with \"w\" and write the lines to it"]
            break
        with open(out, encoding="utf-8", newline="") as f:
            text = f.read().replace("\r\n", "\n")
        got = text.splitlines()
        if goal == "items":
            if got[:n_items] != want[:n_items]:
                fails = [f"{head}, the receipt's item lines are " + (" then ".join(q(x) for x in got[:n_items]) or "missing")
                         + ", which isn't right — one format_line line per paid item, in order"]
                break
        elif goal == "totals":
            tail = got[-3:] if len(got) >= 3 else got
            for have, right, what_line in zip(tail, want[-3:], ["Total", "Discount", "To pay"]):
                if have != right:
                    fails = [f"{head}, the {what_line} line is {q(have)}, which isn't right"]
                    break
            if not fails and len(tail) < 3:
                fails = [f"{head}, the receipt should end with the Total, Discount and To pay lines"]
            if fails:
                break
        elif goal == "file":
            if text != "".join(line + "\n" for line in want):
                if got == want:
                    fails = [f"{head}, the lines are right, but each one needs a \\n on the end, the last one too"]
                else:
                    fails = [f"{head}, the receipt file isn't exactly the receipt's lines — check for a missing, extra or blank line"]
                break
        else:
            fails = [f"unknown goal {goal!r}"]
            break
checkkit.report(fails)
