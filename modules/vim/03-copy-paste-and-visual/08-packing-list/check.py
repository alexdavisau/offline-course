# Checks one goal of the packing-list project, named by the first argument.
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
while lines and lines[-1] == "":
    lines.pop()


def item(line):
    """The item a line names, with or without its "- " in front."""
    return line[2:] if line.startswith("- ") else line


def section(heading):
    """The items under a "## heading" line, up to the next heading."""
    found, inside = [], False
    for line in lines:
        if line.startswith("#"):
            inside = line == f"## {heading}"
        elif inside:
            found.append(item(line))
    return found


failures = []
if goal == "socks":
    count = sum(1 for line in lines if item(line) == "socks")
    if count != 2:
        failures.append("the list needs exactly two socks lines: copy the line, don't retype or move it")
    elif section("clothes").count("socks") != 2:
        failures.append("both socks lines belong under ## clothes")
elif goal == "toiletries":
    for thing in ("toothbrush", "toothpaste", "sunscreen"):
        if thing not in section("toiletries"):
            failures.append(f"{thing} isn't under ## toiletries yet")
    for thing in ("toothpaste", "sunscreen"):
        if thing in section("documents"):
            failures.append(f"{thing} is still under ## documents: move it, don't copy it")
elif goal == "dashes":
    bare = [line for line in lines if line and not line.startswith("#") and not line.startswith("- ")]
    if bare:
        failures.append(f"{len(bare)} item line(s) have no '- ' in front yet: every line that isn't a heading gets one")
    doubled = [line for line in lines if line.startswith("- - ")]
    if doubled:
        failures.append("a line has two dashes in front: each item gets one '- '")
else:
    failures.append(f"unknown goal '{goal}'")
checkkit.report(failures)
