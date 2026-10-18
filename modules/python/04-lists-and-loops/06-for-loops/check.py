import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
if not checkkit.has_node(path, "For"):
    fails = ["use a for loop to print each tool"]
else:
    for tools in [["saw"], ["a", "b"], ["saw", "drill", "hammer", "level"], ["v", "w", "x", "y", "z"]]:
        label = f"with tools = {tools!r}"
        want = [f"Tool: {t}" for t in tools] + ["Done"]
        msg = checkkit.expect_output(checkkit.run_with(path, {"tools": tools}, label), want, label)
        if msg:
            fails = [msg]
            break
checkkit.report(fails)
