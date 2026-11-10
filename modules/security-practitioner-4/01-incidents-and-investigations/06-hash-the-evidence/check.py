"""hash-the-evidence: main.py prints the name of each evidence file whose SHA-256
no longer matches custody.txt, one per line in custody.txt's order, or "all match"
(any capitals). A file listed in custody.txt but missing from the folder counts as
changed, and its name is printed.

First in the working copy, where the answer is worked out from the files there (as
they start, proxy.log: its beacon line was edited and its size kept). Then main.py
is copied into scratch folders this check builds, and run in each:

  1  a different file changed, its size kept; an unchanged file saved later
  2  nothing changed
  3  two changed, custody.txt not in alphabetical order
  4  custody.txt in capitals, with extra spaces, CRLF and a blank last line
  5  an unchanged evidence file with CRLF line endings, and another changed
  6  a listed file missing from the folder
  7  other names, one with a space in it, changed

The first wrong case gets one message, naming the likely mistake: text mode (case
5), MD5 or SHA-1, sizes (case 1 and the working copy), modification times (case 1),
every name or every match printed, case-sensitive hex (case 4), stopping at the
first difference or sorting (case 3), no blank-line skip (case 4), a name cut at its
space, no missing-file check or a missing file skipped (case 6), typed-in names,
and "all match" printed after names.
"""

import ast
import hashlib
import os
import shutil
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

work = os.environ["WORK_DIR"]
path = os.path.join(work, "main.py")
NAMES = ["firewall-rules.txt", "proxy.log", "bkg-02 processes.txt"]
HOME = None  # what the working copy's answer was, once it passed


def run(script, folder):
    """Runs script with folder as the current folder. Returns (code, stdout, stderr)."""
    here = os.getcwd()
    os.chdir(folder)
    try:
        if sys.platform == "wasi":
            return checkkit._run_in_process(script)
        try:
            done = subprocess.run(
                [sys.executable, script],
                capture_output=True,
                text=True,
                timeout=5,
                stdin=subprocess.DEVNULL,
            )
        except subprocess.TimeoutExpired:
            checkkit._stop("your script ran for more than 5 s: is there an infinite loop?")
        except OSError as e:
            checkkit._stop(f"couldn't run main.py: {e}")
        return done.returncode, done.stdout, done.stderr
    finally:
        os.chdir(here)


def expected(folder):
    """What main.py should print for folder, worked out as the solution does."""
    changed = []
    with open(os.path.join(folder, "custody.txt"), encoding="utf-8", errors="replace") as f:
        lines = f.read().splitlines()
    for line in lines:
        parts = line.split(maxsplit=2)
        if len(parts) < 3:
            continue
        name = parts[2].strip()
        full = os.path.join(folder, name)
        if not os.path.isfile(full):
            changed.append(name)
            continue
        with open(full, "rb") as f:
            if hashlib.sha256(f.read()).hexdigest() != parts[0].lower():
                changed.append(name)
    return changed or ["all match"]


def listed(folder):
    with open(os.path.join(folder, "custody.txt"), encoding="utf-8", errors="replace") as f:
        return [p[2].strip() for p in (ln.split(maxsplit=2) for ln in f.read().splitlines()) if len(p) == 3]


def printed(out):
    lines = [ln.strip() for ln in out.splitlines() if ln.strip()]
    return ["all match" if ln.lower().rstrip(".!") == "all match" else ln for ln in lines]


def uses(name):
    """main.py calls something named name (hashlib.md5, sha1 and so on)."""
    try:
        with open(path, encoding="utf-8") as f:
            tree = ast.parse(f.read())
    except (OSError, SyntaxError, ValueError):
        return False
    for node in ast.walk(tree):
        if isinstance(node, ast.Attribute) and node.attr == name:
            return True
        if isinstance(node, ast.Name) and node.id == name:
            return True
        if isinstance(node, ast.Constant) and node.value == name:
            return True
    return False


def wrong_hash():
    """A message for a comparison that can't work, read from main.py's code."""
    for name in ("md5", "sha1"):
        if uses(name):
            return f"main.py uses {name.upper().replace('SHA1', 'SHA-1')}, but custody.txt records SHA-256: use hashlib.sha256"
    if uses("getmtime") or uses("st_mtime"):
        return "main.py compares modification times, which change whenever a file is saved or copied: compare hashes, not modification times"
    return None


def judge(case, folder):
    """Runs main.py in folder and returns a fail message, or None."""
    where = case["where"]
    want = expected(folder)
    names = listed(folder)
    code, out, err = run(os.path.join(folder, "main.py"), folder)
    if code != 0:
        lines = err.strip().splitlines()
        last = lines[-1] if lines else f"exit code {code}"
        cut = [p for n in names if " " in n for p in n.split()]
        hit = [c for c in cut if f"'{c}'" in last]
        if "FileNotFoundError" in last and hit:
            return f"{where}, main.py tried to open a file named {hit[0]}: a name with a space was cut at the space. Split each line with .split(maxsplit=2) so the name stays whole"
        if case.get("missing") and "FileNotFoundError" in last:
            return f"{where}, main.py stopped with an error ({last}): a file listed in custody.txt isn't in the folder. Check os.path.isfile(name) first, and print a missing file's name as changed"
        if case.get("blank") and ("IndexError" in last or "ValueError" in last):
            return f"{where}, main.py stopped with an error ({last}): custody.txt ends with a blank line. Skip blank lines before splitting"
        return f"{where}, main.py stopped with an error: {last}"
    got = printed(out)
    if got == want:
        return None
    if not got:
        return f"{where}, main.py printed nothing: print each changed file's name, or all match if none changed"
    if wrong_hash():
        return f"{where}, {wrong_hash()}"
    if "all match" in got and len(got) > 1:
        return f"{where}, main.py printed all match as well as names: print all match only when no file changed"
    for g in got:
        for n in names:
            if " " in n and g != n and g in n.split():
                return f"{where}, main.py printed {g!r}: a name with a space was cut at the space. Split each line with .split(maxsplit=2) so the name stays whole"
    gone = case.get("missing")
    if gone and gone in want and gone not in got:
        odd = [g for g in got if gone in g]
        if odd:
            return f"{where}, main.py printed {odd[0]!r} for the missing file: print just its name, like any other changed file"
        return f"{where}, main.py didn't report {gone}, which custody.txt lists but isn't in the folder: a missing file counts as changed, so print its name"
    if want != ["all match"] and len(want) < len(names) and sorted(got) == sorted(names):
        if case.get("upper"):
            return f"{where}, main.py reported every file: custody.txt's hashes here are in capitals, and hexdigest() gives lower case. Compare them with .lower() on both"
        return f"{where}, main.py printed every file's name, so no hash matched: hash each file's bytes with hashlib.sha256 and compare hexdigest() with the recorded hash"
    if want == ["all match"] and got and set(got) <= set(names):
        if case.get("crlf") and got == [case["crlf"]]:
            return f"{where}, main.py reported {got[0]}, whose bytes match: it has Windows (CRLF) line endings, which text mode turns into plain newlines. Open each file with \"rb\" and hash its bytes as stored"
        return f"{where}, main.py printed {', '.join(got)}, but nothing changed: print all match when every hash matches"
    if want != ["all match"]:
        unchanged = [n for n in names if n not in want]
        if got == ["all match"]:
            return f"{where}, main.py printed all match, but {', '.join(want)} changed: compare each file's SHA-256 with the recorded one. A file can change and keep its size, so sizes prove nothing"
        if sorted(got) == sorted(unchanged):
            return f"{where}, main.py printed the files that match: print the ones whose hash doesn't"
        if sorted(got) == sorted(want):
            return f"{where}, main.py printed the right names in the wrong order: print them in custody.txt's order"
        if len(got) < len(want) and want[: len(got)] == got:
            return f"{where}, main.py printed only {', '.join(got)}, but {', '.join(want)} changed: check every file, and don't stop at the first difference"
        if case.get("crlf") in got and set(got) - {case.get("crlf")} <= set(want):
            return f"{where}, main.py reported {case['crlf']}, whose bytes match: it has Windows (CRLF) line endings, which text mode turns into plain newlines. Open each file with \"rb\" and hash its bytes as stored"
        if HOME and got == HOME:
            return f"{where}, main.py still printed {', '.join(got)}: work the answer out from the files and custody.txt, don't type it in"
        if case.get("touched") in got:
            return f"{where}, main.py reported {case['touched']}, which was only saved more recently: its bytes match. Compare hashes, not modification times"
        if any(g not in names for g in got):
            return f"{where}, main.py printed a name that isn't in this custody.txt: read the names from custody.txt rather than typing them in"
    return f"{where}, main.py printed {', '.join(got)}, but the answer here is {', '.join(want)}"


# The scratch folders. Each body is plain text; a "change" swaps one digit for
# another, so the size stays the same.
def bodies(seed):
    rules = ["# priority action proto port source"]
    for i, (port, src) in enumerate([(443, "lb-02"), (22, "jump-02"), (5432, "db-0" + str(seed % 7)), (9100, "mon-02")]):
        rules.append(f"{200 + 10 * i + seed} allow tcp {port} {src}")
    rules.append(f"{250 + seed} deny tcp any any")
    proxy = [f"0{(seed + i) % 10}:{10 + i * 3}:{20 + seed}  GET https://cdn.files.example/{seed}{i}/a 200 {300 + 17 * i}" for i in range(12)]
    procs = ["  PID USER      COMMAND"] + [f" {400 + 37 * i + seed} svc{i}      /opt/app/bin/worker-{i} --id {seed}" for i in range(6)]
    return ["\n".join(rules) + "\n", "\n".join(proxy) + "\n", "\n".join(procs) + "\n"]


def changed(body):
    for i, ch in enumerate(body):
        if ch.isdigit():
            return body[:i] + ("7" if ch != "7" else "3") + body[i + 1:]
    raise ValueError("no digit")


CASES = [
    {"where": "with another set of evidence, where a different file changed", "seed": 1,
     "names": NAMES, "change": ["firewall-rules.txt"], "touched": "proxy.log"},
    {"where": "with another set of evidence, where nothing changed", "seed": 2,
     "names": NAMES, "change": []},
    {"where": "with another set of evidence, where two files changed", "seed": 3,
     "names": ["proxy.log", "firewall-rules.txt", "bkg-02 processes.txt"],
     "change": ["proxy.log", "bkg-02 processes.txt"]},
    {"where": "with a custody.txt whose hashes are in capitals, with extra spaces, Windows line endings and a blank last line",
     "seed": 4, "names": NAMES, "change": ["bkg-02 processes.txt"], "upper": True, "blank": True},
    {"where": "with an evidence file that has Windows (CRLF) line endings", "seed": 5,
     "names": NAMES, "change": ["firewall-rules.txt"], "crlf": "proxy.log"},
    {"where": "with a file listed in custody.txt but missing from the folder", "seed": 6,
     "names": NAMES, "change": [], "missing": "firewall-rules.txt"},
    {"where": "with another custody.txt, whose names are different", "seed": 7,
     "names": ["auth.log", "door export.csv", "dns.log"], "change": ["door export.csv"]},
]


def build(case, top):
    folder = tempfile.mkdtemp(dir=top)
    lines = []
    for name, body in zip(case["names"], bodies(case["seed"])):
        if case.get("crlf") == name:
            body = body.replace("\n", "\r\n")
        data = body.encode()
        digest = hashlib.sha256(data).hexdigest()
        if case.get("upper"):
            lines.append(f"{digest.upper()}   {len(data)}    {name}")
        else:
            lines.append(f"{digest}  {len(data)}  {name}")
        if name in case["change"]:
            data = changed(body).encode()
        if case.get("missing") != name:
            with open(os.path.join(folder, name), "wb") as f:
                f.write(data)
    if case.get("upper"):
        text = "\r\n".join(lines) + "\r\n\r\n"
    else:
        text = "\n".join(lines) + "\n"
    with open(os.path.join(folder, "custody.txt"), "w", encoding="utf-8", newline="") as f:
        f.write(text)
    if case.get("touched"):
        try:
            later = os.path.getmtime(os.path.join(folder, "custody.txt")) + 3600
            os.utime(os.path.join(folder, case["touched"]), (later, later))
        except OSError:
            pass
    shutil.copyfile(path, os.path.join(folder, "main.py"))
    return folder


def main():
    if not os.path.isfile(os.path.join(work, "custody.txt")):
        return "there's no custody.txt in the work folder: press Reset to get it back"
    global HOME
    msg = judge({"where": "with your files"}, work)
    if msg:
        return msg
    HOME = expected(work)
    top = tempfile.mkdtemp()
    try:
        for case in CASES:
            msg = judge(case, build(case, top))
            if msg:
                return msg
    finally:
        shutil.rmtree(top, ignore_errors=True)
    return None


fail = main()
checkkit.report([fail] if fail else [])
