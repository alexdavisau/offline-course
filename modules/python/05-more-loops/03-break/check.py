import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")



def expected(readings, limit):
    lines = []
    for r in readings:
        if r > limit:
            lines.append(f"Too high: {r}")
            break
        lines.append(f"Reading: {r}")
    return lines + ["Done"]


fails = []
if not checkkit.has_node(path, "Break"):
    fails = ["stop the loop with break at the first reading above limit"]
else:
    # One plain run first, so a loop that never ends fails in 3 s, not after the 15 s check timeout.
    checkkit.run_script(path, timeout=3)
    for readings, limit in [([3, 8, 12, 5, 20], 10), ([1, 2, 3], 10), ([15, 1], 10), ([10, 11, 4], 10), ([5, 6, 7], 5)]:
        label = f"with readings = {readings!r} and limit = {limit}"
        out = checkkit.run_with(path, {"readings": readings, "limit": limit}, label)
        msg = checkkit.expect_output(out, expected(readings, limit), label)
        if msg:
            fails = [msg]
            break
checkkit.report(fails)
