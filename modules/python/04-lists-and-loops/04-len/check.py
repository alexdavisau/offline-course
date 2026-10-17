import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
for guests in [
    ["A"],
    ["A", "B", "C"],
    ["Priya", "Tom", "Mei", "Jack", "Zara"],
    ["U", "V", "W", "X", "Y", "Z"],
]:
    label = f"with guests = {guests!r}"
    m = checkkit.load_with(path, {"guests": guests}, label)
    msgs = checkkit.expect_values(m, {"count": len(guests), "last": guests[-1]})
    if msgs:
        fails = [f"{label}, {msgs[0]}"]
        break
checkkit.report(fails)
