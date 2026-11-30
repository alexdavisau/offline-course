import ast
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")


def row(name, item, cents):
    return {"name": name, "item": item, "cents": cents}


def sorted_calls_with_key():
    """How many sorted(...) calls pass key=."""
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    return sum(
        1
        for n in ast.walk(tree)
        if isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id == "sorted"
        and any(k.arg == "key" for k in n.keywords)
    )


def items(rows):
    return [r["item"] for r in rows] if isinstance(rows, list) and all(isinstance(r, dict) for r in rows) else rows


LISTS = [
    [row("Mia", "Latte", 550), row("Sam", "Scone", 450), row("Ava", "Chai", 520), row("Leo", "Brownie", 600)],
    [row("Ivy", "Wrap", 1200), row("Gus", "Tea", 400)],
    [row("Eli", "Muffin", 500)],
    [row("Fay", "Toast", 650), row("Kai", "Juice", 499), row("Ned", "Pie", 720), row("Oto", "Soup", 980), row("Pia", "Roll", 150)],
]

fails = []
params = checkkit.function_params(path, "by_cents")
if params is None:
    fails = ["define by_cents with def: it takes one order and returns its cents"]
elif len(params) != 1:
    fails = ["by_cents should take one parameter: an order"]
else:
    m = checkkit.load_module(path)
    for r in LISTS[3]:
        value, _ = checkkit.call(m, "by_cents", (dict(r),), label=f"with the {r['item']} order")
        msg = checkkit.expect_equal(value, r["cents"], f"by_cents of the {r['item']} order")
        if msg:
            fails = [msg + " — return the order's cents"]
            break
if not fails:
    for orders in LISTS:
        label = "with orders " + ", ".join(f"{r['item']} {r['cents']}" for r in orders)
        m = checkkit.load_with(path, {"orders": orders}, label)
        for name, rev in [("cheapest_first", False), ("dearest_first", True)]:
            if not hasattr(m, name):
                fails = [f"{name} isn't defined in main.py"]
                break
            want = sorted(orders, key=lambda r: r["cents"], reverse=rev)
            got = getattr(m, name)
            if got != want:
                fails = [f"{label}, {name} has the items {items(got)!r}, which isn't the right order"]
                break
        if not fails and m.orders != orders:
            fails = [f"{label}, orders itself has changed — sorted gives back a new list, so leave orders as it is"]
        if fails:
            break
if not fails and sorted_calls_with_key() < 1:
    fails = ["the lists are right, but sort them with sorted(orders, key=by_cents)"]
checkkit.report(fails)
