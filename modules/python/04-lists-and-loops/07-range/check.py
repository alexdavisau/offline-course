import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
if not checkkit.has_node(path, "For"):
    fails = ["use a for loop with range to print the numbers"]
else:
    for last in [1, 4, 7, 10]:
        label = f"with last = {last}"
        want = [str(i) for i in range(1, last + 1)]
        msg = checkkit.expect_output(checkkit.run_with(path, {"last": last}, label), want, label)
        if msg:
            fails = [msg]
            break
checkkit.report(fails)
