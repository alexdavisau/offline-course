import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
if not checkkit.has_node(path, "While"):
    fails = ["use a while loop that runs while saved is less than goal"]
else:
    # One plain run first, so a loop that never ends fails in 3 s, not after the 15 s check timeout.
    checkkit.run_script(path, timeout=3)
    for goal, weekly in [(50, 15), (45, 15), (10, 20), (0, 5), (100, 7)]:
        label = f"with goal = {goal} and weekly = {weekly}"
        weeks = 0
        while weeks * weekly < goal:
            weeks = weeks + 1
        out = checkkit.run_with(path, {"goal": goal, "weekly": weekly}, label)
        msg = checkkit.expect_output(out, [f"Weeks: {weeks}"], label)
        if msg:
            fails = [msg]
            break
checkkit.report(fails)
