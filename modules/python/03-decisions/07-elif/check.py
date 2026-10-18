import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")


def medal(score):
    if score >= 80:
        return "Gold"
    if score >= 50:
        return "Silver"
    return "Bronze"


fails = []
for score in [0, 49, 50, 79, 80, 95]:
    msg = checkkit.expect_output(checkkit.run_with(path, {"score": score}), [medal(score)], f"with score = {score}")
    if msg:
        fails = [msg]
        break
checkkit.report(fails)
