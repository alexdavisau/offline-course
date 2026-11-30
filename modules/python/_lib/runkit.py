"""Extra helpers for the Python module's later chapters, beside checkkit. Standard library only.

checkkit is shared byte for byte with other modules (tests/lib_copies.rs), so what only this
module needs lives here, built on checkkit:

- run_script(path, args, timeout): checkkit.run_script, with command-line arguments;
- run_result(path, args, timeout): (exit code, stdout, stderr), whatever the exit code;
- call_raises(module, name, args, kwargs, label): checkkit.call, but an exception the
  function raises is handed back instead of failing the check;
- swap_function(path, name, source, folder): a copy of the learner's file with one top-level
  function replaced, for testing the learner's tests against seeded bugs.

Like checkkit, each one runs the learner's file in the check's own process on WASI (the
server's sandbox has no processes) and as a child process everywhere else, with the same verdict.
"""

import ast
import inspect
import os
import subprocess
import sys
import tempfile

import checkkit

# The launcher used on WASI: it puts the arguments in sys.argv and the learner's folder first on
# sys.path, as `python3 main.py args...` would, then runs the file as __main__. An uncaught
# exception is written as CPython writes it: a traceback from the learner's own frame on (the
# launcher's and runpy's are left out), or for an error with no frame of theirs, such as a
# syntax error, just its last lines. checkkit._run_in_process alone writes only the last line,
# so a check couldn't tell a crash from a deliberate exit by "Traceback".
_LAUNCH = """import runpy, sys, traceback
sys.argv = {argv!r}
sys.path.insert(0, {folder!r})
try:
    runpy.run_path({path!r}, run_name="__main__")
except Exception as e:
    tb = e.__traceback__
    while tb is not None and tb.tb_frame.f_code.co_filename != {path!r}:
        tb = tb.tb_next
    if tb is None:
        sys.stderr.write("".join(traceback.format_exception_only(type(e), e)))
    else:
        sys.stderr.write("".join(traceback.format_exception(type(e), e, tb)))
    raise SystemExit(1)
"""


def _run(path, args, timeout):
    args = [str(a) for a in args]
    # A missing file is the learner's to fix, and gets one verdict everywhere: CPython exits
    # with 2 for a script it can't open, the sandbox with 1, and either could look like a
    # deliberate exit code to a check.
    if not os.path.isfile(path):
        checkkit._stop(f"couldn't find {path} — has it been saved?")
    if sys.platform == "wasi":
        folder = os.path.dirname(os.path.abspath(path))
        with tempfile.TemporaryDirectory() as tmp:
            launcher = os.path.join(tmp, "launch.py")
            with open(launcher, "w", encoding="utf-8") as f:
                f.write(_LAUNCH.format(argv=[path, *args], folder=folder, path=path))
            return checkkit._run_in_process(launcher)
    try:
        done = subprocess.run(
            [sys.executable, path, *args],
            capture_output=True,
            text=True,
            timeout=timeout,
            stdin=subprocess.DEVNULL,
        )
    except subprocess.TimeoutExpired:
        checkkit._stop(f"your script ran for more than {timeout} s — is there an infinite loop?")
    except OSError as e:
        checkkit._stop(f"couldn't run {path}: {e}")
    code = done.returncode
    # As checkkit.run_script: the same exit code everywhere (Windows keeps more than 8 bits).
    if os.name == "nt" and 0 < code < 0xC0000000:
        code &= 0xFF
    return code, done.stdout, done.stderr


def run_result(path, args=(), timeout=5):
    """Run the learner's file with command-line arguments `args` and return (exit code, stdout,
    stderr), whatever the exit code: for lessons about exit codes, error messages and test
    runners, where a non-zero exit is the point. An uncaught exception gives code 1, with its
    last traceback line last on stderr. A run over `timeout` seconds stops the script (on
    WASI the check's own timeout_secs does, as with checkkit.run_script)."""
    return _run(path, args, timeout)


def run_script(path, args=(), timeout=5):
    """checkkit.run_script with command-line arguments: what the file printed, or the
    script stops with "your script stopped with an error: <last line>" on a non-zero exit."""
    code, out, err = _run(path, args, timeout)
    if code != 0:
        lines = err.strip().splitlines()
        last = lines[-1] if lines else f"exit code {code}"
        checkkit._stop(f"your script stopped with an error: {last}")
    return out


def call_raises(module, name, args=(), kwargs=None, label=None):
    """checkkit.call for lessons about raising errors: returns (value, printed, error), where
    error is the Exception the function raised, or None if it returned. Every other problem
    stops the script with checkkit.call's lines (no such function, not a function, arguments
    that don't fit, exit())."""
    if not hasattr(module, name) or not callable(getattr(module, name)):
        checkkit.call(module, name, args, kwargs, label)  # stops with checkkit's line
    fn = getattr(module, name)
    caught = []

    def wrapper(*a, **k):
        try:
            return fn(*a, **k)
        except Exception as e:  # the learner's raise: handed back, not a crash
            caught.append(e)
            return None

    # Arity is checked against the learner's own function, so its message names their parameters.
    try:
        sig = inspect.signature(fn)
        sig.bind(*args, **(kwargs or {}))
    except TypeError:
        checkkit.call(module, name, args, kwargs, label)  # stops with "doesn't fit"
    except ValueError:
        pass
    holder = type(module)(module.__name__)
    holder.__dict__[name] = wrapper
    value, printed = checkkit.call(holder, name, args, kwargs, label)
    return value, printed, (caught[0] if caught else None)



def swap_function(path, name, source, folder):
    """Write a copy of the learner's file to `folder`/main.py with its top-level `def name`
    replaced by the def in `source` (another version of the function), and return its path.

    For testing lessons: the learner's tests run against the right version and against seeded
    buggy ones. Every top-level def of that name is replaced (the last is the one Python uses);
    a file with none gets the new def at the top. A syntax error in the learner's file stops the
    script with checkkit's usual line."""
    tree = checkkit._parse(path)
    new = ast.parse(source).body
    body, done = [], False
    for node in tree.body:
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)) and node.name == name:
            if not done:
                body.extend(new)
                done = True
            continue
        body.append(node)
    if not done:
        body = new + body
    tree.body = body
    out = os.path.join(folder, "main.py")
    with open(out, "w", encoding="utf-8") as f:
        f.write(ast.unparse(ast.fix_missing_locations(tree)) + "\n")
    return out
