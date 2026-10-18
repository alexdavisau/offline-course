import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
for drinks, prices in [
    (["milk"], [3]),
    (["a", "b"], [1, 2]),
    (["tea", "coffee", "juice"], [4, 5, 6]),
    (["w", "x", "y", "z"], [7, 12, 9, 20]),
]:
    label = f"with drinks = {drinks!r} and prices = {prices!r}"
    want = [f"{d}: ${p}" for d, p in zip(drinks, prices)]
    msg = checkkit.expect_output(checkkit.run_with(path, {"drinks": drinks, "prices": prices}, label), want, label)
    if msg:
        fails = [msg]
        break
checkkit.report(fails)
