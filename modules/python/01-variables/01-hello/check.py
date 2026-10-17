import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

work = os.environ["WORK_DIR"]

out = checkkit.run_script(os.path.join(work, "main.py"))
msg = checkkit.expect_equal(out.strip(), "Hello, world", "printed output")
checkkit.report([msg] if msg else [])
