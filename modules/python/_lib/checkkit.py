"""Helpers for Python lesson checks. Standard library only.

A check prints one {"fail": "..."} line per problem and nothing else.
No fail lines means the lesson passes.
"""

import ast
import contextlib
import importlib.util
import inspect
import io
import json
import subprocess
import sys
import types
from typing import NoReturn

sys.dont_write_bytecode = True


def report(failures):
    """Print one fail line per message."""
    for message in failures:
        print(json.dumps({"fail": str(message)}), flush=True)


def _stop(message) -> NoReturn:
    report([message])
    sys.exit(0)


def _syntax_message(e):
    where = f" on line {e.lineno}" if e.lineno else ""
    return f"main.py has a syntax error{where}: {e.msg}"


def _parse(path):
    """The learner's file as an ast tree. A missing file or a syntax error becomes one
    readable fail line and the script stops, so every helper that reads the code is
    fail-closed, whatever order a check calls them in."""
    try:
        with open(path, "rb") as f:
            source = f.read()
    except FileNotFoundError:
        _stop(f"couldn't find {path} — has it been saved?")
    try:
        return ast.parse(source, filename=path)
    except SyntaxError as e:
        _stop(_syntax_message(e))
    except ValueError as e:
        _stop(f"main.py couldn't be read as Python: {e}")


def load_module(path):
    """Import the learner's file. Any problem becomes one readable fail line.

    What the file prints is swallowed, and so is what it writes to stderr. Infinite loops at
    import time are stopped by the check's timeout_secs, not here.
    """
    problem = None
    module = None
    try:
        spec = importlib.util.spec_from_file_location("learner_code", path)
        if spec is None or spec.loader is None:
            problem = f"couldn't load {path}"
        else:
            module = importlib.util.module_from_spec(spec)
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                spec.loader.exec_module(module)
    except FileNotFoundError:
        problem = f"couldn't find {path} — has it been saved?"
    except SyntaxError as e:
        problem = _syntax_message(e)
    except SystemExit:
        problem = "main.py called exit() while loading — remove it"
    except Exception as e:
        detail = f": {e}" if str(e) else ""
        problem = f"main.py failed when it was loaded: {type(e).__name__}{detail}"
    if problem is not None:
        _stop(problem)
    return module


def _run_in_process(path):
    """Run the file in this process as `python path` would, for WASI, which has no
    processes. Returns (returncode, stdout, stderr).

    stdin is empty, stdout and stderr are captured, and sys.argv, sys.path,
    sys.modules["__main__"] and the modules the file imported are put back afterwards.
    SystemExit gives its exit code, as the interpreter would; any other exception gives
    code 1 and ends stderr with its last line ("ValueError: boom"), as a traceback does.
    KeyboardInterrupt is not the learner's error and goes on up.
    """
    import os
    import runpy
    import traceback

    saved_argv, saved_path = sys.argv[:], sys.path[:]
    saved_main = sys.modules.get("__main__")
    saved_modules = set(sys.modules)
    out, err = io.StringIO(), io.StringIO()
    code = 0
    sys.argv = [path]
    sys.path.insert(0, os.path.dirname(os.path.abspath(path)))
    try:
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            saved_stdin, sys.stdin = sys.stdin, io.StringIO("")
            try:
                runpy.run_path(path, run_name="__main__")
            except SystemExit as e:
                if e.code is None:
                    code = 0
                elif isinstance(e.code, int):
                    code = e.code & 0xFF
                else:
                    print(e.code, file=sys.stderr)
                    code = 1
            except Exception as e:  # the learner's error, reported like a traceback's last line
                print(traceback.format_exception_only(e)[-1], end="", file=sys.stderr)
                code = 1
            finally:
                sys.stdin = saved_stdin
    finally:
        sys.argv, sys.path[:] = saved_argv, saved_path
        if saved_main is not None:
            sys.modules["__main__"] = saved_main
        for name in set(sys.modules) - saved_modules:
            del sys.modules[name]
    return code, out.getvalue(), err.getvalue()


def run_script(path, timeout=5):
    """Run the learner's file and return what it printed (stdout).

    On WASI (the server's sandbox) the file runs in this process, as there are no
    processes there: the verdict is the same, but `timeout` can't stop a loop, so the
    check's own timeout_secs does, with that message instead of this one."""
    if sys.platform == "wasi":
        returncode, stdout, stderr = _run_in_process(path)
    else:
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
        returncode, stdout, stderr = done.returncode, done.stdout, done.stderr
    if returncode != 0:
        lines = stderr.strip().splitlines()
        last = lines[-1] if lines else f"exit code {returncode}"
        _stop(f"your script stopped with an error: {last}")
    return stdout


def _describe(values):
    return "with " + ", ".join(f"{name} = {value!r}" for name, value in values.items())


_SEQUENCES = {list: "list", tuple: "tuple", dict: "dict"}


def _value_node(value):
    """The AST node that stands for `value` in a swapped assignment.

    Numbers, strings, booleans and None become an ast.Constant. Lists, tuples and dicts
    (nested, of those same values) are built from their repr, so each run gets a fresh
    copy and the learner's code can change it without touching the check's own value.
    """
    if type(value) in (int, float, str, bool, bytes, complex, type(None)):
        return ast.Constant(value)
    try:
        if type(value) not in _SEQUENCES:
            raise ValueError
        node = ast.parse(repr(value), mode="eval").body
        if ast.literal_eval(node) != value:
            raise ValueError
    except (SyntaxError, ValueError):
        raise TypeError(
            "load_with and run_with can swap numbers, strings, True/False, None, "
            f"and lists, tuples and dicts of those, not {value!r}"
        ) from None
    return node


def _exec_with(path, values, label):
    """Run the learner's file in this process with the first top-level assignment
    of each name in `values` replaced by that value. Returns (module, printed).

    Any problem becomes one readable fail line that starts with `label`.
    """
    label = label or _describe(values)
    tree = _parse(path)
    todo = dict(values)
    for node in tree.body:
        if (
            isinstance(node, ast.Assign)
            and len(node.targets) == 1
            and isinstance(node.targets[0], ast.Name)
            and node.targets[0].id in todo
        ):
            name = node.targets[0].id
            node.value = ast.copy_location(_value_node(todo.pop(name)), node.value)
    if todo:
        name = next(iter(todo))
        kind = _SEQUENCES.get(type(todo[name]))
        what = f"the {kind} {name}" if kind else name
        _stop(f"main.py should set {what} near the top, as the starter did — put that line back")
    ast.fix_missing_locations(tree)
    module = types.ModuleType("learner_code")
    module.__file__ = path
    printed = io.StringIO()
    problem = None
    try:
        with contextlib.redirect_stdout(printed), contextlib.redirect_stderr(io.StringIO()):
            exec(compile(tree, path, "exec"), module.__dict__)
    except SystemExit:
        problem = f"{label}, main.py called exit() — remove it"
    except Exception as e:
        detail = f": {e}" if str(e) else ""
        problem = f"{label}, main.py stopped with an error: {type(e).__name__}{detail}"
    if problem is not None:
        _stop(problem)
    return module, printed.getvalue()


def load_with(path, values, label=None):
    """Import the learner's file with some top-level values swapped, e.g. {"age": 18}.

    The first top-level `name = ...` line for each name gets the new value; the rest
    of the file runs as written. A value can be a number, string, True/False or None, or
    a list, tuple or dict of those (nested is fine): {"prices": [4, 7, 9]}. Prints and stderr
    are swallowed. A problem becomes a fail line starting "with age = 18" (or `label`).
    """
    return _exec_with(path, values, label)[0]


def run_with(path, values, label=None):
    """Like load_with, but returns what the file printed."""
    return _exec_with(path, values, label)[1]


def _quote_lines(lines):
    return " then ".join(f'"{line}"' for line in lines) if lines else "nothing"


def expect_output(printed, expected_lines, label):
    """A fail message if the printed lines differ from expected_lines, else None.

    Spaces at the ends of lines and blank lines at the end are ignored.
    """
    got = [line.rstrip() for line in printed.rstrip().splitlines()]
    if got == list(expected_lines):
        return None
    return f"{label}, main.py should print {_quote_lines(expected_lines)} but it printed {_quote_lines(got)}"


# How a type is named in "should be ..." messages.
_KINDS = {
    int: "a whole number (int)",
    float: "a decimal (float)",
    str: "text (str)",
    bool: "True or False (bool)",
    list: "a list",
    tuple: "a tuple",
    dict: "a dict",
    type(None): "None",
}


def _is_number(v):
    return isinstance(v, (int, float)) and not isinstance(v, bool)


def expect_equal(actual, expected, label, exact_type=True):
    """Return a fail message if actual differs from expected (value or type), else None.

    The message never shows the expected value: a check must not show the answer. It names
    the expected type when the types differ, and otherwise says the learner's value isn't
    right. With exact_type=False an int and a float compare by value (7.0 passes for 7),
    but a bool never stands in for a number.
    """
    if type(actual) is type(expected) or (not exact_type and _is_number(actual) and _is_number(expected)):
        if actual == expected:
            return None
        msg = f"{label} is {actual!r}, which isn't right"
        if isinstance(expected, str):
            msg += " — check spelling, capitals and spaces"
        return msg
    kind = _KINDS.get(type(expected), f"a {type(expected).__name__}")
    return f"{label} should be {kind}, but it's {actual!r} ({type(actual).__name__})"


def expect_values(module, expected, exact_type=True):
    """Fail messages for each name in `expected` that is missing or has the wrong value or type."""
    fails = []
    for name, want in expected.items():
        if not hasattr(module, name):
            fails.append(f"{name} isn't defined in main.py")
            continue
        msg = expect_equal(getattr(module, name), want, name, exact_type)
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
    tree = _parse(path)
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
    tree = _parse(path)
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


_NODE_TYPES = ("For", "While", "Break", "Continue", "FunctionDef", "Return")


def has_node(path, node_type):
    """True if the file has a statement of this kind anywhere: "For", "While", "Break", "Continue",
    "FunctionDef" (a def, at any depth) or "Return".

    Pass the name or the class (ast.For). A comprehension is not a `for` statement. A missing
    file or a syntax error stops the script with the same fail line as load_module.
    """
    if isinstance(node_type, str):
        if node_type not in _NODE_TYPES:
            raise ValueError(f"has_node knows {', '.join(_NODE_TYPES)}, not {node_type!r}")
        node_type = getattr(ast, node_type)
    tree = _parse(path)
    return any(isinstance(n, node_type) for n in ast.walk(tree))


def _top_level_def(tree, name):
    """The last top-level `def name` in the tree (the one Python would end up using), or None."""
    found = None
    for node in tree.body:
        if isinstance(node, ast.FunctionDef) and node.name == name:
            found = node
    return found


class _Marker:
    def __init__(self, text):
        self._text = text

    def __repr__(self):
        return self._text


NO_DEFAULT = _Marker("NO_DEFAULT")  # a parameter with no default value
NOT_CONSTANT = _Marker("NOT_CONSTANT")  # a default that isn't a plain constant, e.g. len(x)


def function_params(path, name):
    """The parameters of the top-level `def name`, in order, as (parameter, default) pairs.

    A parameter with no default gets NO_DEFAULT: [("to_pay", NO_DEFAULT), ("friends", 4)].
    A default that isn't a plain constant (numbers, text, True/False, None, and lists, tuples
    and dicts of those) gets NOT_CONSTANT. Positional-only, ordinary and keyword-only
    parameters are listed; *args and **kwargs are not. Returns None if the file has no top-level
    `def name` (a def inside another def or a class doesn't count). A missing file or a syntax
    error stops the script with the same fail line as load_module.
    """
    node = _top_level_def(_parse(path), name)
    if node is None:
        return None
    a = node.args
    positional = a.posonlyargs + a.args
    defaults = [NO_DEFAULT] * (len(positional) - len(a.defaults)) + list(a.defaults)
    pairs = list(zip(positional, defaults)) + list(zip(a.kwonlyargs, [d or NO_DEFAULT for d in a.kw_defaults]))
    out = []
    for arg, default in pairs:
        if default is not NO_DEFAULT:
            try:
                default = ast.literal_eval(default)
            except (ValueError, TypeError, SyntaxError, MemoryError, RecursionError):
                default = NOT_CONSTANT
        out.append((arg.arg, default))
    return out


def docstring_of(path, name):
    """The docstring of the top-level `def name`, or None if it has none or there is no such def."""
    node = _top_level_def(_parse(path), name)
    return None if node is None else ast.get_docstring(node)


def calls_name(path, name):
    """True if the file calls `name(...)` anywhere outside its own top-level `def name`.

    A recursive call inside that def doesn't count; a call inside any other def does, and so
    does one in the def's own decorators or default values, which run with the main code. Only a
    plain call by name counts (not `obj.name(...)`).
    """
    tree = _parse(path)
    for top in tree.body:
        if isinstance(top, (ast.FunctionDef, ast.AsyncFunctionDef)) and top.name == name:
            # Its body doesn't count, but its decorators and defaults run with the main code.
            outside = top.decorator_list + top.args.defaults + [d for d in top.args.kw_defaults if d]
        else:
            outside = [top]
        for part in outside:
            for n in ast.walk(part):
                if isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id == name:
                    return True
    return False


def _call_text(name, args, kwargs):
    parts = [repr(a) for a in args] + [f"{k}={v!r}" for k, v in kwargs.items()]
    return f"{name}({', '.join(parts)})"


def call(module, name, args=(), kwargs=None, label=None):
    """Call the learner's function `name` and return (value, printed).

    `module` comes from load_module or load_with. What the function prints is captured and
    returned, never shown; what it writes to stderr is captured and dropped. Any problem
    becomes one readable fail line and the script stops: no such function, a name that isn't
    a function, arguments that don't fit its parameters (the line names the learner's own
    parameters, never an answer), or a crash inside it.
    `label` stands in for the call text ("share(5445, 3)") at the start of those lines.

    There is no per-call timeout, as with load_with: an infinite loop inside the function is
    stopped only by the check's timeout_secs.
    """
    kwargs = dict(kwargs or {})
    if not hasattr(module, name):
        _stop(f"main.py has no function called {name} — check the spelling after def")
    fn = getattr(module, name)
    if not callable(fn):
        _stop(f"{name} is a value, not a function")
    shown = label or _call_text(name, args, kwargs)
    start = f"{label}, {name}" if label else shown
    try:
        sig = inspect.signature(fn)
    except (TypeError, ValueError):
        sig = None
    if sig is not None:
        try:
            sig.bind(*args, **kwargs)
        except TypeError:
            names = [p.name for p in sig.parameters.values()]
            takes = ", ".join(names) if names else "no parameters"
            _stop(f"{start} doesn't fit {name}'s parameters: it takes {takes}")
    printed = io.StringIO()
    problem = None
    value = None
    try:
        with contextlib.redirect_stdout(printed), contextlib.redirect_stderr(io.StringIO()):
            value = fn(*args, **kwargs)
    except SystemExit:
        problem = f"{start} called exit() — remove it"
    except Exception as e:
        detail = f": {e}" if str(e) else ""
        problem = f"{start} crashed: {type(e).__name__}{detail}"
    if problem is not None:
        _stop(problem)
    return value, printed.getvalue()


def expect_computed(module, path, expected, exact_type=True):
    """Like expect_values, and each right value must also be calculated, not typed in."""
    computed = computed_names(path)
    fails = []
    for name, want in expected.items():
        msg = expect_values(module, {name: want}, exact_type)
        if msg:
            fails.extend(msg)
        elif name not in computed:
            fails.append(
                f"{name} has the right value, but it's typed in by hand — calculate it with an expression"
            )
    return fails
