import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
if not checkkit.has_node(path, "For"):
    with open(path, encoding="utf-8") as f:
        used_sum = "sum(" in f.read()
    fails = [
        "add up the prices with a for loop: set total = 0 before the loop, then add each price inside it"
        + (" (sum() gives the same answer, but this lesson is practice at writing the loop)" if used_sum else "")
    ]
else:
    for prices in [[8, 3, 12, 5], [1], [10, 20], [7, 7, 7, 7, 7], []]:
        label = f"with prices = {prices!r}"
        msg = checkkit.expect_output(checkkit.run_with(path, {"prices": prices}, label), [str(sum(prices))], label)
        if msg:
            fails = [msg]
            break
checkkit.report(fails)
