import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
fails = []
for money in [9, 14, 15, 20]:
    want = ["You can buy a ticket"] if money >= 15 else []
    msg = checkkit.expect_output(checkkit.run_with(path, {"money": money}), want, f"with money = {money}")
    if msg:
        fails = [msg]
        break
checkkit.report(fails)
