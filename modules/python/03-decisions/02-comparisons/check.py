import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
fails = []
for age in [12, 13, 16, 17, 18, 19]:
    m = checkkit.load_with(path, {"age": age})
    wrong = checkkit.expect_values(m, {"can_vote": age >= 18, "is_child": age < 13})
    if wrong:
        fails = [f"with age = {age}, {msg}" for msg in wrong]
        break
checkkit.report(fails)
