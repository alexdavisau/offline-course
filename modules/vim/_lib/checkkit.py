"""Helpers for Python lesson checks. Standard library only.

A check prints one {"fail": "..."} line per problem and nothing else.
No fail lines means the lesson passes.
"""

import ast
import atexit
import builtins
import contextlib
import importlib.util
import inspect
import io
import os
import subprocess
import sys
import types
from typing import NoReturn

sys.dont_write_bytecode = True

# Private references, taken before any learner code runs: what the verdict is written with
# and how the check really exits. The learner's code runs in this interpreter (load_module,
# load_with, run_with, call, and run_script on WASI), so it must not be able to rebind them.
_REAL_EXIT = os._exit
_REAL_ABORT = os.abort
_REAL_FSTAT = os.fstat
_REAL_REGISTER = atexit.register
_REAL_AUDITHOOK = sys.addaudithook
_HERE = os.path.dirname(os.path.abspath(__file__))


def _quote(text):
    """`text` as a JSON string, exactly as json.dumps writes it, without using json (which
    the learner's code could have changed)."""
    out = ['"']
    for ch in text:
        n = ord(ch)
        if ch == '"':
            out.append('\\"')
        elif ch == "\\":
            out.append("\\\\")
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif ch == "\b":
            out.append("\\b")
        elif ch == "\f":
            out.append("\\f")
        elif 0x20 <= n <= 0x7E:
            out.append(ch)
        elif n > 0xFFFF:
            n -= 0x10000
            out.append("\\u%04x\\u%04x" % (0xD800 | (n >> 10), 0xDC00 | (n & 0x3FF)))
        else:
            out.append("\\u%04x" % n)
    out.append('"')
    return "".join(out)


def report(failures):
    """Print one fail line per message."""
    for message in failures:
        sys.stdout.write('{"fail": ' + _quote(str(message)) + "}\n")
        sys.stdout.flush()


class _LearnerExit(BaseException):
    """os._exit or os.abort in the learner's code: it ends their run, never the check."""

    def __init__(self, code):
        super().__init__(code)
        self.code = code


class OutputTampered(BaseException):
    """The learner's code closed or replaced the check's own output, so no verdict can be
    trusted. Not an Exception, so nothing in a check catches it: the check crashes, which
    fails it."""


def _fd1():
    """What the check's stdout (fd 1) is, to see later whether it was swapped or closed."""
    try:
        st = _REAL_FSTAT(1)
    except OSError:
        return None
    return (st.st_dev, st.st_ino, st.st_mode)


def _learner_exit(code=0):
    raise _LearnerExit(code)


def _learner_abort():
    raise _LearnerExit(-6)


class _Isolated:
    """While the learner's code runs in this interpreter: os._exit and os.abort raise
    _LearnerExit instead of ending the check; atexit.register collects into `exits`;
    sys.addaudithook does nothing; checkkit and the check's own folder can't be imported
    (they leave sys.path and sys.modules); and afterwards sys.modules, sys.path, sys.argv,
    the standard streams, the hooks, builtins and checkkit's own names are put back. If the
    check's stdout was closed or replaced, it raises OutputTampered.

    `script_dir` is put first on sys.path, as `python script` does. Deliberate tampering
    that reaches past this (frames, gc, the internals of shared modules) is out of reach of
    an in-process run: such lessons are self-paced practice, and scored events need
    isolated runs."""

    _SYS = ("argv", "stdin", "stdout", "stderr", "__stdin__", "__stdout__", "__stderr__",
            "excepthook", "displayhook", "breakpointhook", "addaudithook", "dont_write_bytecode")

    def __init__(self, script_dir=None):
        self.script_dir = script_dir
        self.exits = []

    def __enter__(self):
        self.sys_attrs = {k: getattr(sys, k) for k in self._SYS if hasattr(sys, k)}
        self.path = sys.path[:]
        self.meta_path = sys.meta_path[:]
        self.path_hooks = sys.path_hooks[:]
        self.trace, self.profile = sys.gettrace(), sys.getprofile()
        self.recursion = sys.getrecursionlimit()
        self.modules = dict(sys.modules)
        self.builtins = dict(builtins.__dict__)
        self.kit = dict(globals())
        self.fd1 = _fd1()
        self.stdout = sys.stdout
        main = getattr(sys.modules.get("__main__"), "__file__", None)
        hidden = {_HERE} | ({os.path.dirname(os.path.abspath(main))} if main else set())

        def is_hidden(path):
            return bool(path) and os.path.dirname(os.path.abspath(path)) in hidden

        for name, mod in list(sys.modules.items()):
            if is_hidden(getattr(mod, "__file__", None)):
                del sys.modules[name]
        kept = [p for p in self.path if p and os.path.abspath(p) not in hidden]
        sys.path[:] = ([self.script_dir] if self.script_dir else []) + kept
        # (object, name, stand-in, the real one to put back)
        self.patched = [(os, "_exit", _learner_exit, _REAL_EXIT), (os, "abort", _learner_abort, _REAL_ABORT),
                        (atexit, "register", self._register, _REAL_REGISTER),
                        (sys, "addaudithook", self._no_hook, _REAL_AUDITHOOK)]
        posix = sys.modules.get("posix")
        if posix is not None and getattr(posix, "_exit", None) is _REAL_EXIT:
            self.patched.append((posix, "_exit", _learner_exit, _REAL_EXIT))
        if posix is not None and getattr(posix, "abort", None) is _REAL_ABORT:
            self.patched.append((posix, "abort", _learner_abort, _REAL_ABORT))
        for obj, name, stand_in, _ in self.patched:
            setattr(obj, name, stand_in)
        return self

    def _register(self, fn, *args, **kwargs):
        self.exits.append((fn, args, kwargs))
        return fn

    @staticmethod
    def _no_hook(hook):
        return None

    def __exit__(self, *exc):
        for obj, name, _, real in self.patched:
            setattr(obj, name, real)
        for k, v in self.sys_attrs.items():
            setattr(sys, k, v)
        sys.path[:] = self.path
        sys.meta_path[:] = self.meta_path
        sys.path_hooks[:] = self.path_hooks
        sys.settrace(self.trace)
        sys.setprofile(self.profile)
        sys.setrecursionlimit(self.recursion)
        _restore(sys.modules, self.modules)
        _restore(builtins.__dict__, self.builtins)
        _restore(globals(), self.kit)
        if _fd1() != self.fd1 or getattr(self.stdout, "closed", True):
            raise OutputTampered("main.py closed or replaced the check's output")
        return False


def _restore(live, saved):
    """Puts the dict `live` back as `saved` was: added keys go, changed ones come back."""
    for k in [k for k in live if k not in saved]:
        del live[k]
    for k, v in saved.items():
        if live.get(k, _restore) is not v:
            live[k] = v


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
            with _Isolated(), contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                spec.loader.exec_module(module)
    except FileNotFoundError:
        problem = f"couldn't find {path} — has it been saved?"
    except SyntaxError as e:
        problem = _syntax_message(e)
    except (SystemExit, _LearnerExit):
        problem = "main.py called exit() while loading — remove it"
    except Exception as e:
        detail = f": {e}" if str(e) else ""
        problem = f"main.py failed when it was loaded: {type(e).__name__}{detail}"
    if problem is not None:
        _stop(problem)
    return module


class _Capture(io.StringIO):
    """A captured stream that remembers how much was flushed: os._exit loses the rest, as
    a real process's buffered pipe would."""

    flushed = 0

    def flush(self):
        self.flushed = len(self.getvalue())


def _run_in_process(path):
    """Run the file in this process as `python path` would, for WASI, which has no
    processes. Returns (returncode, stdout, stderr).

    It runs isolated (_Isolated): stdin is empty, stdout and stderr are captured, the
    file's folder is first on sys.path, and everything the file could change is put back.
    SystemExit gives its exit code, as the interpreter would; os._exit and os.abort give
    theirs and lose stdout not yet flushed; any other exception gives code 1 and ends
    stderr with its last line ("ValueError: boom"), as a traceback does. atexit functions
    the file registered run at its end. KeyboardInterrupt is not the learner's error and
    goes on up.
    """
    import runpy
    import traceback

    run_path, last_line = runpy.run_path, traceback.format_exception_only  # before the file can rebind them
    out, err = _Capture(), _Capture()
    code = 0
    lost = False
    with _Isolated(os.path.dirname(os.path.abspath(path))) as iso:
        sys.argv = [path]
        sys.stdin = io.StringIO("")
        sys.stdout, sys.stderr = out, err

        def exit_code(e):
            if e.code is None:
                return 0
            if isinstance(e.code, int):
                return e.code & 0xFF
            err.write(f"{e.code}\n")
            return 1

        try:
            run_path(path, run_name="__main__")
        except _LearnerExit as e:
            code, lost = e.code, True
        except SystemExit as e:
            code = exit_code(e)
        except Exception as e:  # the learner's error, reported like a traceback's last line
            err.write(last_line(e)[-1])
            code = 1
        if not lost:
            for fn, args, kwargs in reversed(iso.exits):
                try:
                    fn(*args, **kwargs)
                except _LearnerExit as e:
                    code, lost = e.code, True
                    break
                except SystemExit as e:
                    code = exit_code(e)
                except Exception as e:
                    err.write("Exception ignored in atexit callback\n")
                    err.write(last_line(e)[-1])
    stdout = out.getvalue()
    if lost:
        stdout = stdout[: out.flushed]
    return code, stdout, err.getvalue()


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
        # Linux and macOS keep only an exit status's low 8 bits (sys.exit(256) is 0);
        # Windows keeps all of them. The same verdict everywhere, as on WASI above.
        # Windows' own crash codes (0xC0000005 and up) stay as they are.
        if os.name == "nt" and 0 < returncode < 0xC0000000:
            returncode &= 0xFF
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
        with _Isolated(), contextlib.redirect_stdout(printed), contextlib.redirect_stderr(io.StringIO()):
            exec(compile(tree, path, "exec"), module.__dict__)
    except (SystemExit, _LearnerExit):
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
        with _Isolated(), contextlib.redirect_stdout(printed), contextlib.redirect_stderr(io.StringIO()):
            value = fn(*args, **kwargs)
    except (SystemExit, _LearnerExit):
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
