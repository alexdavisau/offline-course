import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
CASES = [(125, 7), (125, 8), (119, 8), (120, 8), (130, 11), (130, 12), (130, 40), (130, 64), (130, 65), (110, 70)]
fails = []
for height, age in CASES:
    m = checkkit.load_with(path, {"height": height, "age": age})
    half = age < 12 or age >= 65
    wrong = checkkit.expect_values(
        m, {"can_ride": height >= 120 and age >= 8, "half_price": half, "full_price": not half}
    )
    if wrong:
        fails = [f"with height = {height} and age = {age}, {msg}" for msg in wrong]
        break
checkkit.report(fails)
