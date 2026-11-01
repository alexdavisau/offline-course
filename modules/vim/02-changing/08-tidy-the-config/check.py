# Checks one goal of the tidy-the-config project, named by the first argument.
# Prints one {"fail": "..."} line per problem; no fail lines means the goal is met.
# Spaces at the end of a line are ignored, as in a file_equals check.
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

lines = [line.rstrip() for line in text.split("\n")]

# What each goal needs: lines that must each appear exactly once.
GOALS = {
    "quotes": ['name = "Holiday snaps"', 'owner = "sam"'],
    "doubled": ['theme = "dark"'],
    "brackets": ["size = [1280, 720]", "tags = []", "timeout = 30"],
    "off": ["upload = off", "sync = off", "backup = off"],
    "typos": ["cache = off", "retries = 3"],
    "version": ["version = 1.0.0"],
}

if goal not in GOALS:
    checkkit.report([f"unknown goal '{goal}'"])
else:
    # Exactly one line reading the text, not a pattern, ignoring spaces at the end.
    checkkit.report(
        [f"no line reads exactly '{want}'" for want in GOALS[goal] if lines.count(want) != 1]
    )
