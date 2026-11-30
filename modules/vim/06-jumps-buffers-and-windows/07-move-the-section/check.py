# Checks one goal of the move-the-section project, named by the first argument.
# Prints one {"fail": "..."} line per problem; no fail lines means the goal is met.
# Spaces at the end of a line, and blank lines at the end of a file, are ignored.
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

goal = sys.argv[1] if len(sys.argv) > 1 else ""
SECTION = ["## 2025", "- planted the lemon tree", "- fixed the fence", "- the tomatoes failed"]


def read(name):
    try:
        with open(os.path.join(os.environ["WORK_DIR"], name), encoding="utf-8", errors="replace") as f:
            lines = [line.rstrip() for line in f.read().split("\n")]
    except FileNotFoundError:
        return None
    while lines and lines[-1] == "":
        lines.pop()
    return lines


notes, archive = read("notes.txt"), read("archive.txt")
failures = []
if notes is None or archive is None:
    failures.append(f"{'notes.txt' if notes is None else 'archive.txt'} doesn't exist any more: press Reset to get it back")
elif goal == "gone":
    left = [line for line in SECTION if line in notes]
    if left:
        failures.append(f"notes.txt still has {len(left)} line(s) of the 2025 section: cut the heading and its three lines")
    if notes[-3:] != ["## 2026", "- new veggie bed", "- compost bin from the council"]:
        failures.append("the 2026 section should stay at the end of notes.txt, unchanged")
elif goal == "archived":
    if archive[-4:] != SECTION:
        failures.append("archive.txt should end with the 2025 heading and its three lines, in their order")
    elif len(archive) < 5 or archive[-5] != "":
        failures.append("leave one blank line between the 2024 section and the 2025 heading in archive.txt")
elif goal == "kept":
    if archive[:5] != ["# Archive", "", "## 2024", "- moved in", "- cleared the back yard"]:
        failures.append("archive.txt's first five lines, its title and the 2024 section, should stay as they were")
else:
    failures.append(f"unknown goal '{goal}'")
checkkit.report(failures)
