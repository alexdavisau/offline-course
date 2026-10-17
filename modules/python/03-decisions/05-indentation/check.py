import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
ADULT = ["You can watch this film.", "Show your ID at the door."]
fails = []
for age in [15, 18, 20]:
    want = (ADULT if age >= 18 else []) + ["Enjoy the show!"]
    msg = checkkit.expect_output(checkkit.run_with(path, {"age": age}), want, f"with age = {age}")
    if msg:
        fails = [msg]
        break
checkkit.report(fails)
