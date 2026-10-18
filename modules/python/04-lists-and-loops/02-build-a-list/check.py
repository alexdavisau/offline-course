import ast
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
WANT = ["bread", "milk"]


def appends_to_basket(path):
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    return any(
        isinstance(n, ast.Call)
        and isinstance(n.func, ast.Attribute)
        and n.func.attr == "append"
        and isinstance(n.func.value, ast.Name)
        and n.func.value.id == "basket"
        for n in ast.walk(tree)
    )


m = checkkit.load_module(path)
fails = checkkit.expect_values(m, {"days": ["Mon", "Tue", "Wed"]})
if not hasattr(m, "basket"):
    fails.append("basket isn't defined in main.py")
elif m.basket is None:
    fails.append(
        "basket is None — append changes the list itself and gives nothing back, "
        "so write basket.append(...) on its own line, without basket = in front"
    )
else:
    msg = checkkit.expect_equal(m.basket, WANT, "basket")
    if msg:
        fails.append(msg)
    elif not appends_to_basket(path):
        fails.append("basket is right, but build it with append: start it as [], then basket.append(...) for each item")
    elif checkkit.load_with(path, {"basket": []}).basket != WANT:
        fails.append("start basket as an empty list, [], then add both items with append")
checkkit.report(fails)
