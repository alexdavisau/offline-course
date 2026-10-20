#!/usr/bin/env python3
"""Plan 2c, Task 3: migrate the bundled lessons to the declarative forms.

Run once, from the repository root:

    python3 -I scripts/migrate-2c.py modules

In each `lesson.md` front matter it rewrites:

- a `command` check that runs a Python script,
      type = "command"
      run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1"]
  to a `python` check,
      type = "python"
      script = "check.py"
      args = ["q1"]
  (`$MODULE_DIR/<path>` becomes the same file relative to the lesson
  folder, e.g. "../../_lib/casecheck.py");
- `[run] cmd = ["python3", "main.py"]` to `python = "main.py"`;
- `[run] cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column
  -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" [-cmd \".echo
  on\"] < query.sql"]` to `sql = "query.sql"`, `seed =
  "../../_data/cafe.sql"` (and `echo = true`).

Any other `run` or `cmd` line that mentions `python3` or `sqlite3` is
refused: the script lists each one with its line and changes nothing. Other
checks and Runs (shell scripts, Neovim) are left alone. Everything is
worked out before anything is written.
"""

import os
import re
import sys
from pathlib import Path

PY_CHECK = re.compile(
    r'^(?P<indent>\s*)run = \["sh", "-c", "exec python3 \\"\$(?P<var>LESSON_DIR|MODULE_DIR)/'
    r'(?P<path>[A-Za-z0-9_./-]+\.py)\\"(?P<args>(?: [A-Za-z0-9_:.-]+)*)"\]\s*$'
)
PY_RUN = re.compile(r'^(?P<indent>\s*)cmd = \["python3", "(?P<file>[A-Za-z0-9_./-]+\.py)"\]\s*$')
SQL_RUN = re.compile(
    r'^(?P<indent>\s*)cmd = \["sh", "-c", "exec sqlite3 -init /dev/null -header -column '
    r"-nullvalue NULL -cmd \\\"\.read '\$MODULE_DIR/(?P<seed>[A-Za-z0-9_./-]+\.sql)'\\\""
    r'(?P<echo> -cmd \\"\.echo on\\")? < (?P<file>[A-Za-z0-9_./-]+\.sql)"\]\s*$'
)
TYPE_COMMAND = re.compile(r'^(?P<indent>\s*)type = "command"\s*$')


def quote(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def migrate(path, module_root, refusals):
    """The new text of `path`, or None when nothing changes."""
    text = path.read_text()
    lines = text.split("\n")
    if not lines or lines[0].strip() != "+++":
        return None
    try:
        end = lines.index("+++", 1)
    except ValueError:
        refusals.append(f"{path}:1: no closing +++")
        return None
    to_module = os.path.relpath(module_root, path.parent)
    out = list(lines)
    changed = False
    table = None
    for i in range(1, end):
        line = lines[i]
        stripped = line.strip()
        if stripped.startswith("["):
            table = stripped
        m = PY_CHECK.match(line)
        if m:
            # The table's `type = "command"` line, above `run` in the same table.
            j = i - 1
            while j > 0 and not lines[j].strip().startswith("[") and not TYPE_COMMAND.match(lines[j]):
                j -= 1
            if j == 0 or not TYPE_COMMAND.match(lines[j]):
                refusals.append(f"{path}:{i + 1}: a python3 run line with no type = \"command\" above it")
                continue
            indent = m.group("indent")
            out[j] = TYPE_COMMAND.match(lines[j]).group("indent") + 'type = "python"'
            script = m.group("path")
            if m.group("var") == "MODULE_DIR":
                script = Path(to_module, script).as_posix()
            new = [f"{indent}script = {quote(script)}"]
            args = m.group("args").split()
            if args:
                new.append(f"{indent}args = [{', '.join(quote(a) for a in args)}]")
            out[i] = "\n".join(new)
            changed = True
            continue
        m = PY_RUN.match(line)
        if m and table == "[run]":
            out[i] = f"{m.group('indent')}python = {quote(m.group('file'))}"
            changed = True
            continue
        m = SQL_RUN.match(line)
        if m and table == "[run]":
            indent = m.group("indent")
            seed = Path(to_module, m.group("seed")).as_posix()
            new = [f"{indent}sql = {quote(m.group('file'))}", f"{indent}seed = {quote(seed)}"]
            if m.group("echo"):
                new.append(f"{indent}echo = true")
            out[i] = "\n".join(new)
            changed = True
            continue
        if re.match(r"^\s*(run|cmd)\s*=", line) and ("python3" in line or "sqlite3" in line):
            refusals.append(f"{path}:{i + 1}: unrecognised form: {stripped}")
    return "\n".join(out) if changed else None


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: python3 -I scripts/migrate-2c.py modules")
    root = Path(sys.argv[1])
    refusals = []
    changes = []
    for module_toml in sorted(root.glob("*/module.toml")):
        module_root = module_toml.parent
        for lesson in sorted(module_root.rglob("lesson.md")):
            if "solutions" in lesson.relative_to(module_root).parts:
                continue
            new = migrate(lesson, module_root, refusals)
            if new is not None:
                changes.append((lesson, new))
    if refusals:
        print("\n".join(refusals))
        sys.exit(f"{len(refusals)} unrecognised forms: nothing was changed")
    for lesson, new in changes:
        lesson.write_text(new)
    print(f"{len(changes)} lessons migrated")


if __name__ == "__main__":
    main()
