import ast
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

work = os.environ["WORK_DIR"]
path = os.path.join(work, "main.py")


def imports_money():
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    return any(
        (isinstance(n, ast.ImportFrom) and n.module == "money")
        or (isinstance(n, ast.Import) and any(a.name == "money" for a in n.names))
        for n in ast.walk(tree)
    )


def money(cents):
    return f"${cents / 100:.2f}"


fails = []
if checkkit.function_params(path, "dollars") is not None:
    fails = ["main.py defines its own dollars: delete it, and import the one in money.py instead"]
elif not imports_money():
    fails = ["import dollars from the money module: from money import dollars"]
elif not os.path.exists(os.path.join(work, "money.py")):
    fails = ["money.py is missing from the lesson folder: press Reset to get it back"]
else:
    # The learner's file imports money.py from its own folder, as `python3 main.py` would.
    sys.path.insert(0, work)
    for prices in [[1850, 420, 2100], [999], [0, 500], [125, 1250, 12500, 5, 60]]:
        label = f"with prices = {prices!r}"
        want = [money(c) for c in prices] + [f"Total: {money(sum(prices))}"]
        msg = checkkit.expect_output(checkkit.run_with(path, {"prices": prices}, label), want, label)
        if msg:
            fails = [msg]
            break
checkkit.report(fails)
