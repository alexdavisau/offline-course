"""hash-the-files: main.py prints the one firmware file whose hash doesn't match.

First in the working copy (the answer is cold-room.bin: its published hash differs
from the real one in the middle only). Then main.py is copied into a scratch folder
with the same four names, other contents and a manifest in which label-printer.bin
is the odd one out, and run there, so a typed-in name fails.
"""

import hashlib
import os
import shutil
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

work = os.environ["WORK_DIR"]
path = os.path.join(work, "main.py")
NAMES = ["handheld.bin", "dock-reader.bin", "cold-room.bin", "label-printer.bin"]


def printed_names(printed):
    out = []
    for line in printed.strip().splitlines():
        line = line.strip()
        if line.startswith("firmware/"):
            line = line[len("firmware/"):]
        if line:
            out.append(line)
    return out


def judge(got, want, where):
    if got == [want]:
        return None
    if not got:
        return f"{where}, main.py printed nothing: print the name of the file whose hash doesn't match"
    if len(got) == 1 and got[0] in NAMES:
        return f"{where}, main.py printed {got[0]}, but that file's hash matches: compare all 64 characters"
    if sorted(got) == sorted(NAMES):
        return f"{where}, main.py printed every file's name: print only the one whose hash doesn't match"
    if len(got) > 1:
        return f"{where}, main.py printed {len(got)} lines: print only the name of the file whose hash doesn't match"
    return f"{where}, main.py printed {got[0]!r}: print the file's name as manifest.txt has it"


fails = []
msg = judge(printed_names(checkkit.run_script(path)), "cold-room.bin", "with your files")
if msg is None:
    # The scratch folder: other contents, and label-printer.bin is the odd one out.
    scratch = tempfile.mkdtemp()
    os.makedirs(os.path.join(scratch, "firmware"))
    lines = []
    for i, name in enumerate(NAMES):
        body = f"scratch firmware {i} for {name}\n" * 20
        with open(os.path.join(scratch, "firmware", name), "w", encoding="utf-8", newline="") as f:
            f.write(body)
        digest = hashlib.sha256(body.encode()).hexdigest()
        if name == "label-printer.bin":
            digest = digest[:30] + ("0" if digest[30] != "0" else "1") + digest[31:]
        lines.append(f"{digest}  {name}\n")
    with open(os.path.join(scratch, "manifest.txt"), "w", encoding="utf-8", newline="") as f:
        f.write("".join(lines))
    copy = os.path.join(scratch, "main.py")
    shutil.copyfile(path, copy)
    here = os.getcwd()
    os.chdir(scratch)
    try:
        got = printed_names(checkkit.run_script(copy))
    finally:
        os.chdir(here)
    if got != ["label-printer.bin"]:
        if got == ["cold-room.bin"]:
            msg = "with another set of files, main.py still printed cold-room.bin: work the answer out from the files and manifest.txt, don't type it in"
        else:
            msg = judge(got, "label-printer.bin", "with another set of files")
if msg:
    fails = [msg]
checkkit.report(fails)
