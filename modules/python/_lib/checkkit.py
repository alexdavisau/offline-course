"""Helpers for Python lesson checks. Standard library only.

A check prints one {"fail": "..."} line per problem and nothing else.
No fail lines means the lesson passes.
"""

import ast
import contextlib
import importlib.util
import io
import json
import subprocess
import sys

sys.dont_write_bytecode = True


def report(failures):
    """Print one fail line per message."""
    for message in failures:
        print(json.dumps({"fail": str(message)}), flush=True)


def _stop(message):
    report([message])
    sys.exit(0)


def load_module(path):
    """Import the learner's file. Any problem becomes one readable fail line.

    Infinite loops at import time are stopped by the check's timeout_secs, not here.
    """
    problem = None
    module = None
    try:
        spec = importlib.util.spec_from_file_location("learner_code", path)
        if spec is None or spec.loader is None:
            problem = f"couldn't load {path}"
        else:
            module = importlib.util.module_from_spec(spec)
            with contextlib.redirect_stdout(io.StringIO()):
                spec.loader.exec_module(module)
    except FileNotFoundError:
        problem = f"couldn't find {path} — has it been saved?"
    except SyntaxError as e:
        problem = f"main.py has a syntax error on line {e.lineno}: {e.msg}"
    except SystemExit:
        problem = "main.py called exit() while loading — remove it"
    except BaseException as e:
        problem = f"main.py failed when it was loaded: {type(e).__name__}: {e}"
    if problem is not None:
        _stop(problem)
    return module


def run_script(path, timeout=5):
    """Run the learner's file and return what it printed (stdout)."""
    try:
        done = subprocess.run(
            [sys.executable, path],
            capture_output=True,
            text=True,
            timeout=timeout,
            stdin=subprocess.DEVNULL,
        )
    except subprocess.TimeoutExpired:
        _stop(f"your script ran for more than {timeout} s — is there an infinite loop?")
    except OSError as e:
        _stop(f"couldn't run {path}: {e}")
    if done.returncode != 0:
        lines = done.stderr.strip().splitlines()
        last = lines[-1] if lines else f"exit code {done.returncode}"
        _stop(f"your script stopped with an error: {last}")
    return done.stdout


def expect_equal(actual, expected, label):
    """Return a fail message if actual differs from expected (value or type), else None."""
    if type(actual) is type(expected) and actual == expected:
        return None
    return (
        f"{label}: expected {expected!r} ({type(expected).__name__}) "
        f"but got {actual!r} ({type(actual).__name__})"
    )


def expect_values(module, expected):
    """Fail messages for each name in `expected` that is missing or has the wrong value or type."""
    fails = []
    for name, want in expected.items():
        if not hasattr(module, name):
            fails.append(f"{name} isn't defined in main.py")
            continue
        msg = expect_equal(getattr(module, name), want, name)
        if msg:
            fails.append(msg)
    return fails


def _target_names(target):
    if isinstance(target, ast.Name):
        yield target.id
    elif isinstance(target, (ast.Tuple, ast.List)):
        for e in target.elts:
            yield from _target_names(e)


def computed_names(path):
    """Top-level names assigned from a calculation rather than a typed-in value.

    Plain, tuple and annotated assignments all count.
    """
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    names = set()
    for node in tree.body:
        if isinstance(node, ast.Assign):
            targets = node.targets
        elif isinstance(node, ast.AnnAssign) and node.value is not None:
            targets = [node.target]
        else:
            continue
        if not isinstance(node.value, ast.Constant):
            for t in targets:
                names.update(_target_names(t))
    return names


def prints_name(path, name):
    """True if some print(...) call in the file uses the variable `name`."""
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    for node in ast.walk(tree):
        if (
            isinstance(node, ast.Call)
            and isinstance(node.func, ast.Name)
            and node.func.id == "print"
            and any(
                isinstance(n, ast.Name) and n.id == name
                for a in node.args
                for n in ast.walk(a)
            )
        ):
            return True
    return False


def expect_computed(module, path, expected):
    """Like expect_values, and each right value must also be calculated, not typed in."""
    computed = computed_names(path)
    fails = []
    for name, want in expected.items():
        msg = expect_values(module, {name: want})
        if msg:
            fails.extend(msg)
        elif name not in computed:
            fails.append(
                f"{name} has the right value, but it's typed in by hand — calculate it with an expression"
            )
    return fails
