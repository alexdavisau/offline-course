import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
if not checkkit.has_node(path, "For"):
    fails = ["use a for loop over temps, with an if inside it, to count the hot days"]
else:
    for temps in [[], [30], [29], [30, 31, 12], [24, 31, 29, 35, 30, 18]]:
        label = f"with temps = {temps!r}"
        want = [str(len([t for t in temps if t >= 30]))]
        msg = checkkit.expect_output(checkkit.run_with(path, {"temps": temps}, label), want, label)
        if msg:
            fails = [msg]
            break
checkkit.report(fails)
