import os
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
with tempfile.TemporaryDirectory() as tmp:
    for i, items in enumerate([["bread", "eggs", "tomatoes"], ["coffee"], ["rice", "oats", "milk", "limes", "basil"], []]):
        out = os.path.join(tmp, f"list{i}.txt")
        label = f"with items = {items!r}"
        printed = checkkit.run_with(path, {"outname": out, "items": items}, label)
        if not os.path.exists(out):
            fails = [f"{label}, no file was written: open outname with \"w\" and write to it"]
            break
        with open(out, encoding="utf-8", newline="") as f:
            got = f.read().replace("\r\n", "\n")
        want = "".join(f"- {item}\n" for item in items)
        if got != want:
            if got.replace("\n", "") == want.replace("\n", ""):
                fails = [f"{label}, the file holds {got!r}: each line needs a \\n on the end"]
            else:
                fails = [f"{label}, the file holds {got!r}, which isn't right — one \"- item\" line per item"]
            break
        msg = checkkit.expect_output(printed, [f"Wrote {len(items)} items"], label)
        if msg and len(items) == 1 and not checkkit.expect_output(printed, ["Wrote 1 item"], label):
            msg = None
        if msg:
            fails = [msg]
            break
checkkit.report(fails)
