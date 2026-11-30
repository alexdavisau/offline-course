# Checks one goal of the rename-the-variable project, named by the first argument.
# Prints one {"fail": "..."} line per problem; no fail lines means the goal is met.
# Spaces at the end of a line are ignored, as in a file_equals check.
import os
import re
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

NAME = "report.py"
path = os.path.join(os.environ["WORK_DIR"], NAME)
goal = sys.argv[1] if len(sys.argv) > 1 else ""

try:
    with open(path, encoding="utf-8", errors="replace") as f:
        text = f.read()
except FileNotFoundError:
    checkkit.report([f"{NAME} doesn't exist yet"])
    sys.exit(0)

lines = [line.rstrip() for line in text.split("\n")]
code = [line for line in lines if not line.lstrip().startswith("#")]

failures = []
if goal == "renamed":
    left = sum(len(re.findall(r"\btmp\b", line)) for line in code)
    if left:
        failures.append(f"the name tmp still appears {left} time(s) in the code: every whole-word tmp becomes total")
    for want in ("total = 0", "    total = total + s", "print(tmpl.format(total))", "average = total / len(sales)"):
        if code.count(want) != 1:
            failures.append(f"no line reads exactly '{want}'")
            break
elif goal == "tmpl":
    # tmpl appears twice in the code: where it's made and where it's used.
    if len(re.findall(r"\btmpl\b", "\n".join(code))) != 2 or 'tmpl = "Total: {}"' not in code:
        failures.append("tmpl is a different name and keeps its spelling: match tmp as a whole word only (\\<tmp\\>)")
elif goal == "comments":
    notes = [line for line in lines if line.lstrip().startswith("#")]
    if notes:
        failures.append(f"{len(notes)} comment line(s) are still there: every line whose first non-space character is # goes, indented ones too")
    if "sales = [12, 30, 8, 15]" not in lines or "for s in sales:" not in lines:
        failures.append("a line of code went too: delete only the comment lines")
else:
    failures.append(f"unknown goal '{goal}'")
checkkit.report(failures)
