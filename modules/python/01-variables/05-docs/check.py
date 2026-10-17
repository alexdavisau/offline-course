import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

work = os.environ["WORK_DIR"]

m = checkkit.load_module(os.path.join(work, "main.py"))
if not hasattr(m, "answer"):
    checkkit.report(["answer isn't defined in main.py"])
else:
    msg = checkkit.expect_equal(m.answer, "abc".upper(), "answer")
    checkkit.report([msg] if msg else [])
