"""breached-password-check: is_breached(password) is True when the password's
SHA-1, in upper-case hex, is a whole line of breached.txt, and False otherwise.

is_breached is called on passwords the lesson never shows: listed ones (the
file's first and last lines among them) must give True, and unlisted ones must
give False, among them gravel-orchid-8848, whose SHA-1 starts with the same 5
characters as a listed hash, so matching on the prefix alone fails. Every
password is a harmless made-up or well-known example. When a listed password
comes back False, the message names the likeliest cause from the code: MD5,
lower-case hex, a newline hashed with the password, or newlines left on the
file's lines.
"""

import ast
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

# In the list: SHA-1 is in breached.txt.
LISTED = ["letmein", "password", "Spring2026!", "freight123", "111111", "Larkspur2026!", "changeme"]
# Not in the list, with why each must be False, most telling first.
UNLISTED = [
    ("gravel-orchid-8848", "its SHA-1 starts with the same 5 characters as a listed hash, but the rest differs: "
     "only the first 5 characters leave the computer in a real lookup, and the match on the whole hash "
     "happens locally, so compare the whole hash"),
    ("PASSWORD", "it's password in capitals, a different password with a different hash: don't change the "
     "password's case before hashing"),
    ("password ", "it ends in a space, which makes it a different password: hash the password exactly as given"),
    ("tundra-orbit-ember-71", "it isn't in the list"),
    ("", "an empty password isn't in the list"),
]


def node_names(tree):
    names = set()
    for n in ast.walk(tree):
        if isinstance(n, ast.Attribute):
            names.add(n.attr)
        elif isinstance(n, ast.Name):
            names.add(n.id)
        elif isinstance(n, ast.Constant) and isinstance(n.value, str):
            names.add(n.value)
    return names


def newline_hashed(tree, param):
    """True if the code adds a newline to the password: password + "\\n", or an
    f-string with the password and a newline."""
    for n in ast.walk(tree):
        if isinstance(n, ast.BinOp) and isinstance(n.op, ast.Add):
            sides = [n.left, n.right]
            if any(isinstance(s, ast.Name) and s.id == param for s in sides) and any(
                    isinstance(s, ast.Constant) and isinstance(s.value, str) and "\n" in s.value for s in sides):
                return True
        if isinstance(n, ast.JoinedStr):
            texts = [v.value for v in n.values if isinstance(v, ast.Constant) and isinstance(v.value, str)]
            uses = any(isinstance(v, ast.FormattedValue) and isinstance(v.value, ast.Name) and v.value.id == param
                       for v in n.values)
            if uses and any("\n" in t for t in texts):
                return True
    return False


def why_false(param):
    """The likeliest reason a listed password came back False, from the code."""
    with open(path, "rb") as f:
        tree = ast.parse(f.read())
    names = node_names(tree)
    if "sha1" not in names and "md5" not in names:
        return "hash the password with hashlib.sha1 and look for that hash among the file's lines"
    if "md5" in names and "sha1" not in names:
        return "it's hashed with MD5, and the list holds SHA-1 hashes: use hashlib.sha1"
    if newline_hashed(tree, param):
        return "a newline is hashed with the password, which changes the hash: hash the password alone"
    if "upper" not in names and "lower" not in names:
        return ("hexdigest() gives lower-case hex, and the list is upper-case: compare "
                "hexdigest().upper() with the lines")
    return ("each line read from breached.txt still ends with its newline: take the lines with "
            ".splitlines(), or .strip() each one, before comparing")


def same_list():
    """True if the working copy's breached.txt is the lesson's, line endings aside."""
    def read(p):
        with open(p, "rb") as f:
            return f.read().replace(b"\r\n", b"\n").rstrip(b"\n")
    try:
        return read(os.path.join(os.environ["WORK_DIR"], "breached.txt")) == read(
            os.path.join(os.environ["LESSON_DIR"], "breached.txt"))
    except OSError:
        return False


def run():
    params = checkkit.function_params(path, "is_breached")
    if params is None:
        return "main.py should define is_breached(password) at the top level, as the starter did: put it back"
    if len(params) != 1:
        return "is_breached should take one parameter, the password to check"
    if not same_list():
        return ("breached.txt isn't the list the lesson gave: copy your code somewhere safe, press Reset "
                "to get the list back, then paste your code into main.py again")
    m = checkkit.load_module(path)

    def ask(password):
        value, _ = checkkit.call(m, "is_breached", (password,), label=f"with {password!r}, is_breached")
        if not isinstance(value, bool):
            return None, (f"is_breached({password!r}) returned {value!r}, not True or False: "
                          "return the result of the comparison, digest in lines")
        return value, None

    passed = []
    for password in LISTED:
        value, problem = ask(password)
        if problem:
            return problem
        if not value:
            start = f"is_breached({password!r}) returned False, but that password's SHA-1 is in breached.txt"
            if passed and password != password.lower():
                return (f"{start}, though all-lower-case ones worked: hash the password exactly as given, "
                        "capitals and all")
            return f"{start}: {why_false(params[0][0])}"
        passed.append(password)
    for password, why in UNLISTED:
        value, problem = ask(password)
        if problem:
            return problem
        if value:
            return f"is_breached({password!r}) returned True, but it should be False: {why}"
    return None


msg = run()
checkkit.report([msg] if msg else [])
