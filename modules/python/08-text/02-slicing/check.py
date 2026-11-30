import ast
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")


def slices():
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    return sum(1 for n in ast.walk(tree) if isinstance(n, ast.Slice))


fails = []
checkkit.has_node(path, "For")  # stops on a syntax error with the usual line
for code in ["SYD-2026-0042", "MEL-2031-1187", "PER-1999-0005", "ADL-2000-9310"]:
    label = f"with code = {code!r}"
    m = checkkit.load_with(path, {"code": code}, label)
    fails = checkkit.expect_values(m, {"place": code[:3], "year": code[4:8], "number": code[-4:]})
    if fails:
        fails = [f"{label}, {fails[0]}"]
        break
if not fails and slices() < 3:
    fails = ["the parts are right, but take each one out with a slice, such as code[:3]"]
checkkit.report(fails)
