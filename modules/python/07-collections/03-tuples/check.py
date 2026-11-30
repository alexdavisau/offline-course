import ast
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")


def unpacks():
    """True if some assignment has a tuple of names on the left (name, price, quantity = ...)."""
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    return any(
        isinstance(n, ast.Assign) and any(isinstance(t, (ast.Tuple, ast.List)) and len(t.elts) >= 3 for t in n.targets)
        for n in ast.walk(tree)
    )


fails = []
checkkit.has_node(path, "For")  # stops on a syntax error with the usual line
for order in [("Mocha", 550, 2), ("Scone", 450, 1), ("Iced tea", 0, 3), ("Bagel", 625, 4)]:
    label = f"with order = {order!r}"
    m = checkkit.load_with(path, {"order": order}, label)
    name, price, quantity = order
    fails = checkkit.expect_values(m, {"name": name, "price": price, "quantity": quantity, "cost": price * quantity})
    if fails:
        fails = [f"{label}, {fails[0]}"]
        break
if not fails and not unpacks():
    fails = ["the values are right, but take order apart with one unpacking line: name, price, quantity = order"]
checkkit.report(fails)
