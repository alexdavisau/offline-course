import ast
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

def calls_sum():
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    return any(isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id == "sum" for n in ast.walk(tree))


fails = []
has_for = checkkit.has_node(path, "For")  # also stops on a syntax error
if calls_sum():
    fails = [
        "add up the prices with a for loop instead of sum(): sum() gives the same answer, "
        "but this lesson is practice at writing the loop"
    ]
elif not has_for:
    fails = ["add up the prices with a for loop: set total = 0 before the loop, then add each price inside it"]
else:
    for prices in [[8, 3, 12, 5], [1], [10, 20], [7, 7, 7, 7, 7], []]:
        label = f"with prices = {prices!r}"
        msg = checkkit.expect_output(checkkit.run_with(path, {"prices": prices}, label), [str(sum(prices))], label)
        if msg:
            fails = [msg]
            break
checkkit.report(fails)
