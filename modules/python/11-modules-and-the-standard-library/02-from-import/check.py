import ast
import os
import statistics
import sys
from math import ceil

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")


def from_math_import_ceil():
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    return any(isinstance(n, ast.ImportFrom) and n.module == "math" and any(a.name == "ceil" for a in n.names)
               for n in ast.walk(tree))


fails = []
checkkit.has_node(path, "For")  # stops on a syntax error with the usual line
if not from_math_import_ceil():
    fails = ["bring ceil in with from math import ceil, at the top of main.py"]
else:
    for guests, per_table, ages in [(23, 6, [34, 61, 8, 45, 29, 72, 16]), (24, 6, [40, 20]), (1, 8, [9]), (50, 7, [33, 33, 71, 18, 25, 60])]:
        label = f"with guests = {guests}, per_table = {per_table} and ages = {ages!r}"
        m = checkkit.load_with(path, {"guests": guests, "per_table": per_table, "ages": ages}, label)
        fails = checkkit.expect_values(m, {"tables": ceil(guests / per_table)})
        if not fails:
            fails = checkkit.expect_values(m, {"middle_age": statistics.median(ages)}, exact_type=False)
        if fails:
            fails = [f"{label}, {fails[0]}"]
            break
checkkit.report(fails)
