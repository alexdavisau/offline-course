import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
m = checkkit.load_module(path)
checkkit.report(checkkit.expect_computed(m, path, {"total": 29, "average": 29 / 3}))
