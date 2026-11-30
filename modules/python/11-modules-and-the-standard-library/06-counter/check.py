import os
import sys
from collections import Counter

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

LISTS = [
    ["Latte", "Flat white", "Latte", "Chai", "Mocha", "Latte", "Flat white", "Chai", "Latte", "Flat white", "Long black"],
    ["Mocha", "Mocha", "Tea", "Mocha", "Tea", "Juice"],
    ["Chai", "Latte", "Chai", "Chai", "Latte", "Chai", "Water"],
]

fails = []
checkkit.has_node(path, "For")  # stops on a syntax error with the usual line
for orders in LISTS:
    label = f"with orders = {orders!r}"
    m = checkkit.load_with(path, {"orders": orders}, label)
    counts = Counter(orders)
    got = getattr(m, "counts", None)
    if got is None:
        fails = ["counts isn't defined in main.py"]
    elif not isinstance(got, Counter):
        fails = [f"counts should be a Counter, made with Counter(orders), but it's {type(got).__name__}"]
    elif got != counts:
        fails = ["counts doesn't hold the count of every drink in orders"]
    else:
        fails = checkkit.expect_values(m, {"top_two": [n for n, _ in counts.most_common(2)], "chai": counts["Chai"]})
    if fails:
        fails = [f"{label}, {fails[0]}"]
        break
checkkit.report(fails)
