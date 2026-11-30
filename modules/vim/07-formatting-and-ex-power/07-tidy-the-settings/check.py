# Checks one goal of the tidy-the-settings project, named by the first argument.
# Prints one {"fail": "..."} line per problem; no fail lines means the goal is met.
# Spaces at the end of a line, and blank lines at the end of the file, are ignored.
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

NAME = "settings.conf"
SETTINGS = ["autosave = on", "height = 480", "language = en", "sounds = off", "theme = dark", "width = 640", "zoom = 2"]
goal = sys.argv[1] if len(sys.argv) > 1 else ""

try:
    with open(os.path.join(os.environ["WORK_DIR"], NAME), encoding="utf-8", errors="replace") as f:
        lines = [line.rstrip() for line in f.read().split("\n")]
except FileNotFoundError:
    checkkit.report([f"{NAME} doesn't exist yet"])
    sys.exit(0)
while lines and lines[-1] == "":
    lines.pop()
body = lines[1:]
bare = [line.strip() for line in body]

failures = []
if not lines or lines[0] != "[app]":
    failures.append("line 1 should still be the [app] heading, on its own and not indented")
elif goal == "comments":
    notes = [line for line in lines if line.lstrip().startswith("#")]
    if notes:
        failures.append(f"{len(notes)} comment line(s) are still there: delete every line starting with #")
elif goal == "extra":
    for want in ("language = en", "sounds = off"):
        if want not in bare:
            failures.append(f"'{want}' isn't in settings.conf: read extra.conf in with :r")
            break
elif goal == "sorted":
    settings = [line for line in bare if not line.startswith("#")]
    if len(settings) != len(set(settings)):
        failures.append("a setting appears twice: keep one of each (the u in :sort u)")
    elif settings != sorted(settings):
        failures.append("the settings below [app] aren't in A to Z order")
elif goal == "indented":
    if any("\t" in line for line in body):
        failures.append("a line is indented with a Tab: set expandtab, then shift again")
    elif any(not line.startswith("  ") or line.startswith("   ") for line in body):
        failures.append("every line below [app] should start with exactly two spaces")
else:
    failures.append(f"unknown goal '{goal}'")
checkkit.report(failures)
