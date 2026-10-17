import ast
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
out = checkkit.run_script(path)
msg = checkkit.expect_equal(out.strip(), "HI", "printed output")
if msg:
    checkkit.report([msg])
else:
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    calls_upper = any(
        isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute) and n.func.attr == "upper"
        for n in ast.walk(tree)
    )
    checkkit.report([] if calls_upper else ["the output is right, but make it with the upper method: .upper()"])
