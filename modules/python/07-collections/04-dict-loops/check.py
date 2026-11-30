import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
if not checkkit.has_node(path, "For"):
    fails = ["loop over scores with for, printing one line per team"]
else:
    for scores in [{"Owls": 4, "Bats": 6, "Foxes": 0}, {"Kites": 7}, {}, {"Emus": 2, "Wrens": 11, "Owls": 3, "Rays": 5}]:
        label = f"with scores = {scores!r}"
        want = [f"{team}: {points}" for team, points in scores.items()] + [f"Total: {sum(scores.values())}"]
        msg = checkkit.expect_output(checkkit.run_with(path, {"scores": scores}, label), want, label)
        if msg:
            fails = [msg]
            break
checkkit.report(fails)
