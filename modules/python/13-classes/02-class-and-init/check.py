import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import runkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")


def attrs(obj, want):
    for name, value in want.items():
        if not hasattr(obj, name):
            return f"has no attribute {name}: store it in __init__ with self.{name} = ..."
        got = getattr(obj, name)
        if got != value or type(got) is not type(value):
            return f"has {name} = {got!r}, which isn't right"
    return None


fails = []
m = checkkit.load_module(path)
Item = getattr(m, "Item", None)
if not isinstance(Item, type):
    fails = ["define a class named Item: class Item:"]
else:
    for name, cents, qty in [("Pizza", 1850, 2), ("Soup", 950, 1), ("Bread", 400, 0), ("Lemonade", 425, 4)]:
        label = f"Item({name!r}, {cents}, {qty})"
        obj, printed, error = runkit.call_raises(m, "Item", (name, cents, qty), label=label)
        if error is not None:
            fails = [f"{label} raised {type(error).__name__}: {error} — __init__ should take self, name, cents and qty"]
        else:
            problem = attrs(obj, {"name": name, "cents": cents, "qty": qty, "cost": cents * qty})
            if problem:
                fails = [f"{label} {problem}"]
        if fails:
            break
    if not fails:
        pizza = getattr(m, "pizza", None)
        if not isinstance(pizza, Item):
            fails = ["make pizza with Item(...), below the class"]
        else:
            problem = attrs(pizza, {"name": "Pizza", "cents": 1850, "qty": 2})
            if problem:
                fails = [f"pizza {problem}"]
checkkit.report(fails)
