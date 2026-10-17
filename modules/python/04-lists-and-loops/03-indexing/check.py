import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
for stops in [["A", "B", "C", "D"], ["W", "X", "Y", "Z", "V"], ["Central", "Redfern", "Macdonaldtown", "Newtown"]]:
    label = f"with stops = {stops!r}"
    m = checkkit.load_with(path, {"stops": stops}, label)
    msgs = checkkit.expect_values(m, {"first": stops[0], "third": stops[2]})
    if msgs:
        fails = [f"{label}, {msgs[0]}"]
        break
checkkit.report(fails)
