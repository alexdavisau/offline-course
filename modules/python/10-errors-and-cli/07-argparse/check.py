import ast
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import runkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

def uses_argparse():
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    return any(isinstance(n, ast.Attribute) and n.attr == "ArgumentParser" for n in ast.walk(tree)) or any(
        isinstance(n, ast.ImportFrom) and n.module == "argparse" for n in ast.walk(tree))


fails = []
checkkit.has_node(path, "For")  # stops on a syntax error with the usual line
if not uses_argparse():
    fails = ["read the arguments with argparse: parser = argparse.ArgumentParser()"]
else:
    for args, people, tip in [(["3"], 3, 0), (["3", "--tip", "10"], 3, 10), (["--tip", "15", "4"], 4, 15), (["1", "--tip", "0"], 1, 0),
                              ([], None, None), (["three"], None, None), (["3", "--tip", "ten"], None, None)]:
        shown = "with no arguments" if not args else "with the arguments " + " ".join(args)
        code, out, err = runkit.run_result(path, args)
        if "Traceback" in err:
            fails = [f"{shown}, main.py stopped with a traceback ({err.strip().splitlines()[-1]})"]
        elif people is None:
            if code != 2:
                fails = [f"{shown}, main.py exited with code {code}: let argparse refuse it (type=int), which exits with 2"]
        elif code != 0:
            last = err.strip().splitlines()[-1] if err.strip() else ""
            fails = [f"{shown}, main.py exited with code {code}: {last}"]
        else:
            total = 5445 + 5445 * tip // 100
            msg = checkkit.expect_output(out, [f"Each of {people} pays {total // people} cents"], shown)
            if msg:
                fails = [msg]
        if fails:
            break
checkkit.report(fails)
