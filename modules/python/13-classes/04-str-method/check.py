import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import runkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
m = checkkit.load_module(path)
Item = getattr(m, "Item", None)
if not isinstance(Item, type):
    fails = ["keep the class named Item"]
elif "__str__" not in vars(Item):
    fails = ["give Item a method named __str__ (two underscores each side), with just self"]
else:
    for name, cents, qty in [("Pizza", 1850, 2), ("Mint", 45, 1), ("Lemonade", 425, 10), ("Water", 0, 3), ("Soup of the day", 1299, 1)]:
        label = f"Item({name!r}, {cents}, {qty})"
        obj, printed, error = runkit.call_raises(m, "Item", (name, cents, qty), label=label)
        if error is None:
            try:
                text = str(obj)
            except Exception as problem:  # noqa: BLE001 - shown to the learner as a fail
                error = problem
        if error is not None:
            fails = [f"str({label}) raised {type(error).__name__}: {error}"]
        elif text != f"{qty} x {name}: ${qty * cents / 100:.2f}":
            fails = [f"str({label}) is {text!r}, which isn't right — check spacing and the two decimal places"]
        if fails:
            break
checkkit.report(fails)
