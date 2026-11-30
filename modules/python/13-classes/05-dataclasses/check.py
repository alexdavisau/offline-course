import contextlib
import dataclasses
import io
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import runkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
m = checkkit.load_module(path)
Order = getattr(m, "Order", None)
if not isinstance(Order, type):
    fails = ["define a class named Order"]
elif not dataclasses.is_dataclass(Order):
    fails = ["make Order a dataclass: put @dataclass on the line above class Order:"]
else:
    fields = dataclasses.fields(Order)
    names = [f.name for f in fields]
    if names != ["person", "item", "cents", "qty"]:
        fails = [f"Order's fields are {names!r}: they should be person, item, cents and qty, in that order"]
    elif fields[3].default != 1:
        fails = ["qty should default to 1: qty: int = 1"]
    elif any(f.default is not dataclasses.MISSING for f in fields[:3]):
        fails = ["only qty has a default: person, item and cents must be passed every time"]
    elif not callable(getattr(Order, "cost", None)):
        fails = ["give Order a method cost(self), indented inside the class below the fields"]
    else:
        for args in [("Ava", "Pizza", 1850, 2), ("Mia", "Soup", 950), ("Zoe", "Tea", 0, 5), ("Abe", "Bread", 400, 12)]:
            label = f"Order{args!r}.cost()"
            order, printed, error = runkit.call_raises(m, "Order", args, label=label)
            if error is None:
                try:
                    with contextlib.redirect_stdout(io.StringIO()):
                        value = order.cost()
                except Exception as problem:  # noqa: BLE001 - shown to the learner as a fail
                    error = problem
            if error is not None:
                fails = [f"{label} raised {type(error).__name__}: {error}"]
            elif value != args[2] * (args[3] if len(args) > 3 else 1) or type(value) is not int:
                fails = [f"{label} gave back {value!r}, which isn't right"]
            if fails:
                break
checkkit.report(fails)
