import ast
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")


def comprehensions():
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    return sum(1 for n in ast.walk(tree) if isinstance(n, ast.ListComp))


fails = []
checkkit.has_node(path, "For")  # stops on a syntax error with the usual line
for prices in [[450, 520, 380, 610], [], [500, 499, 501], [1200, 90, 755, 330, 640]]:
    label = f"with prices = {prices!r}"
    m = checkkit.load_with(path, {"prices": prices}, label)
    fails = checkkit.expect_values(m, {"dear": [p for p in prices if p >= 500], "with_gst": [p + p // 10 for p in prices]})
    if fails:
        fails = [f"{label}, {fails[0]}"]
        break
if not fails and comprehensions() < 2:
    fails = ["the lists are right, but make each one with a list comprehension: [... for p in prices ...]"]
checkkit.report(fails)
