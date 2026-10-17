"""Helpers for Python lesson checks. Standard library only.

A check prints one {"fail": "..."} line per problem and nothing else.
No fail lines means the lesson passes.
"""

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
