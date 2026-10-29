# Checks one goal of the tidy-the-file project, named by the first argument.
# Prints one {"fail": "..."} line per problem; no fail lines means the goal is met.
# Trailing spaces at the end of a line are allowed, as in a file_equals check.
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

NAME = "practice.txt"
path = os.path.join(os.environ["WORK_DIR"], NAME)
goal = sys.argv[1] if len(sys.argv) > 1 else ""

try:
    with open(path, encoding="utf-8", errors="replace") as f:
        text = f.read()
except FileNotFoundError:
    checkkit.report([f"{NAME} doesn't exist yet"])
    sys.exit(0)

lines = text.split("\n")


def one_line(want):
    """Exactly one line reading `want` (spaces allowed at the end)."""
    return sum(1 for line in lines if line.rstrip(" ") == want) == 1


fails = []
if goal == "extra-lines":
    if "XXX" in text:
        fails.append("the 'XXX delete this line XXX' line is still there")
    if "junk line" in text:
        fails.append("the 'junk line' lines are still there")
    if "end of draft" in text:
        fails.append("the '---- end of draft ----' line is still there")
    if not one_line("- hat"):
        fails.append("there should be exactly one '- hat' line")
elif goal == "trimmed":
    for want in ("- sunscreen", "- book", "- water bottle"):
        if not one_line(want):
            fails.append(f"no line reads exactly '{want}'")
elif goal == "typo":
    if not one_line("- umbrella"):
        fails.append("no line reads exactly '- umbrella'")
else:
    fails.append(f"unknown goal '{goal}'")
checkkit.report(fails)
