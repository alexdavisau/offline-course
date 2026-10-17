import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

work = os.environ["WORK_DIR"]

m = checkkit.load_module(os.path.join(work, "main.py"))
expected = {"total": 29, "average": 29 / 3, "groups": 7, "remainder": 1}
import ast

with open(os.path.join(work, "main.py"), encoding="utf-8") as f:
    tree = ast.parse(f.read())
computed = set()
for node in tree.body:
    if isinstance(node, ast.Assign) and not isinstance(node.value, ast.Constant):
        computed.update(t.id for t in node.targets if isinstance(t, ast.Name))
fails = []
for key, want in expected.items():
    if not hasattr(m, key):
        fails.append(f"{key} isn't defined in main.py")
        continue
    msg = checkkit.expect_equal(getattr(m, key), want, key)
    if msg:
        fails.append(msg)
    elif key not in computed:
        fails.append(f"{key} has the right value, but it's typed in by hand — calculate it with an expression")
checkkit.report(fails)
