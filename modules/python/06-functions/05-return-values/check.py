import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
params = checkkit.function_params(path, "line_cost")
if params is None:
    fails = ["define line_cost with def, above the print line"]
elif len(params) != 2:
    fails = ["line_cost should take two parameters: price, then quantity"]
else:
    m = checkkit.load_module(path)
    for price, quantity in [(1850, 2), (425, 4), (0, 3)]:
        shown = f"line_cost({price}, {quantity})"
        value, printed = checkkit.call(m, "line_cost", (price, quantity))
        if value is None:
            if printed.strip():
                fails = ["line_cost printed a value but gave back None: use return"]
            else:
                fails = [f"{shown} gave back None: end line_cost with return and the cost"]
            break
        msg = checkkit.expect_equal(value, price * quantity, shown)
        if msg and type(value) is int:
            msg = f"{shown} gave back the wrong number: work out the cost of quantity items at price cents each"
        if not msg and printed.strip():
            msg = "line_cost should only give the cost back, not print it: the print line below it shows the result"
        if msg:
            fails = [msg]
            break
checkkit.report(fails)
