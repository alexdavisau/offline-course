import os
import sys

sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

work = os.environ["WORK_DIR"]

m = checkkit.load_module(os.path.join(work, "main.py"))
expected = {"total": 29, "average": 29 / 3, "groups": 7, "remainder": 1}
fails = []
for key, want in expected.items():
    if not hasattr(m, key):
        fails.append(f"{key} isn't defined in main.py")
        continue
    msg = checkkit.expect_equal(getattr(m, key), want, key)
    if msg:
        fails.append(msg)
checkkit.report(fails)
