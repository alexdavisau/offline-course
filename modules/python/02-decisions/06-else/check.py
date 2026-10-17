import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
fails = []
for points in [0, 49, 50, 72]:
    want = ["Pass"] if points >= 50 else ["Not yet"]
    msg = checkkit.expect_output(checkkit.run_with(path, {"points": points}), want, f"with points = {points}")
    if msg:
        fails = [msg]
        break
checkkit.report(fails)
