import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
if not checkkit.has_node(path, "Continue"):
    fails = ["skip each -1 with continue"]
else:
    # One plain run first, so a loop that never ends fails in 3 s, not after the 15 s check timeout.
    checkkit.run_script(path, timeout=3)
    for scores in [[7, -1, 9, -1, 4], [-1], [], [5], [0, -1, 3]]:
        label = f"with scores = {scores!r}"
        kept = [s for s in scores if s != -1]
        want = [f"Score: {s}" for s in kept] + [f"Rounds played: {len(kept)}"]
        msg = checkkit.expect_output(checkkit.run_with(path, {"scores": scores}, label), want, label)
        if msg:
            fails = [msg]
            break
checkkit.report(fails)
