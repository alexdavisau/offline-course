import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
HEADER = "=== Receipt ==="
NUDGE = "you defined print_header; now call it with print_header()"

fails = []
params = checkkit.function_params(path, "print_header")
if params is None:
    fails = ["define a function called print_header with def, at the left edge of main.py"]
elif params:
    fails = ["print_header takes no input: leave the round brackets after its name empty"]
else:
    m = checkkit.load_module(path)
    _, printed = checkkit.call(m, "print_header")
    got = [line.rstrip() for line in printed.rstrip().splitlines()]
    if got != [HEADER]:
        if not got:
            fails = ["print_header() printed nothing: its body should print the header line"]
        else:
            shown = " then ".join(f'"{line}"' for line in got)
            fails = [f"print_header() printed {shown}, which isn't the header line — check the = signs, spaces and capitals"]
    elif not checkkit.calls_name(path, "print_header"):
        fails = [NUDGE]
    else:
        out = [line.rstrip() for line in checkkit.run_script(path, timeout=3).rstrip().splitlines()]
        if not out:
            fails = [NUDGE]
        elif out != [HEADER, HEADER]:
            if all(line == HEADER for line in out):
                fails = [f"main.py printed the header {len(out)} time{'s' if len(out) != 1 else ''}: call print_header() exactly twice"]
            else:
                fails = ["main.py should print only the header line, twice: call print_header() twice and print nothing else"]
checkkit.report(fails)
