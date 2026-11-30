import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import runkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
checkkit.has_node(path, "For")  # stops on a syntax error with the usual line
for args in [["3"], ["1"], ["7"], [], ["3", "4"], ["three"], ["2.5"], ["0"], ["-4"]]:
    shown = "with no arguments" if not args else "with the argument" + ("s " if len(args) > 1 else " ") + " ".join(args)
    code, out, err = runkit.run_result(path, args)
    good = len(args) == 1 and args[0].lstrip("-").isdigit() and int(args[0]) >= 1
    if "Traceback" in err:
        last = err.strip().splitlines()[-1]
        fails = [f"{shown}, main.py stopped with a traceback ({last}): catch it and use sys.exit with a message"]
    elif good:
        want = f"Each of {args[0]} pays {5445 // int(args[0])} cents"
        if code != 0:
            fails = [f"{shown}, main.py exited with code {code}, but this is good input: it should exit with 0"]
        else:
            msg = checkkit.expect_output(out, [want], shown)
            if msg:
                fails = [msg]
            elif err.strip():
                fails = [f"{shown}, main.py wrote to standard error, but this is good input: only print the share"]
    else:
        if code == 0:
            fails = [f"{shown}, main.py exited with code 0, as if all was well: stop with sys.exit(\"message\") instead"]
        elif code != 1:
            fails = [f"{shown}, main.py exited with code {code}: use code 1, as sys.exit(\"message\") does"]
        elif not err.strip():
            fails = [f"{shown}, main.py exited with 1 but wrote nothing to standard error: give sys.exit a message"]
        elif out.strip():
            fails = [f"{shown}, main.py printed {out.strip().splitlines()[0]!r} to standard output: the complaint should go only to standard error"]
    if fails:
        break
checkkit.report(fails)
