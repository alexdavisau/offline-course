"""The Regex course's shared check script.

Each regex lesson's check is a `python` check on this file:

    [check]
    type = "python"
    script = "../../_lib/regexcheck.py"

A project goal passes its name as the one argument (`args = ["lower case
rejected"]`), and only the samples with that `goal` are tried.

It reads the lesson's `cases.toml` (from `$LESSON_DIR`) and the learner's
pattern file (from the working copy, `$WORK_DIR` or the current folder):

    mode = "whole"          # whole | find | first | findall | groups | sub
    file = "pattern.txt"    # the default; rule.txt or rules.txt in sub mode

    [[match]]
    text = "AB-1234"

    [[reject]]
    text = "AB-12345"
    why = "five digits"     # optional: added after the failure
    hidden = true           # optional: not shown in the lesson
    goal = "wrong lengths rejected"   # projects only

What a case means, mode by mode:

| mode      | `[[match]]` passes when                                  | `[[reject]]` passes when   |
| --------- | -------------------------------------------------------- | -------------------------- |
| `whole`   | `re.fullmatch` matches `text`                            | it doesn't                 |
| `find`    | `re.search` finds a match in `text`                      | it doesn't                 |
| `first`   | `re.search`'s match is exactly `want` (a string)         | there is no match          |
| `findall` | `re.findall` gives `want` (a list; a tuple is a list)    | there is no match          |
| `groups`  | `re.search` matches, and each group in `want` (a table   | there is no match          |
|           | of names, or a list of group 1, 2, ...) is that text     |                            |
| `sub`     | every rule applied in order turns `text` into `want`     | (not used)                 |

In `groups` mode with a table, only the names in `want` are compared, so
extra groups are fine; with a list, the pattern's groups must be exactly the
list. A `want` value of `false` means "this group matched nothing".

Reading the pattern file: blank lines and lines starting with `#` (after any
leading spaces) are ignored, and the rest is trimmed of spaces and tabs at both ends. It must
leave exactly one pattern, except in `sub` mode, where each line is a rule
`PATTERN -> REPLACEMENT`, split at the first ` -> ` (an empty replacement is
allowed), and a file named `rule.txt` holds one rule while any other holds
one or more.

At most three failures are printed per Check, in this order: the visible
samples (matches, then rejects), then the hidden ones; a message that is
word for word the same as an earlier one isn't repeated; plus, when blanks
(spaces and tabs) were trimmed from either end of the pattern line (or of a
rule's line, except the blanks after a bare " ->"), one note after them.
Messages name our sample text, never the learner's pattern. No flags are
added: `(?i)` is the learner's.

A mistake in `cases.toml` (a missing `text`, an unknown key or mode, a goal
no case names, or, when a goal is asked for, a case with no goal) is the
author's, so the script stops with an error, which `validate` reports as a
crash. A goal mistyped in `cases.toml` can't be seen here, since the script
never sees the lesson's goal list: tests/regex_variants.rs checks that every
project case names one of the lesson's goals.

Standard library only; it runs in the server sandbox's CPython 3.15 (no
processes, no signals) and in any local Python from 3.11 (`tomllib`).
"""

import json
import os
import re
import sys
import tomllib

MODES = ("whole", "find", "first", "findall", "groups", "sub")
MAX_FAILS = 3
MAX_SAMPLE = 120
TRIMMED_BLANKS = "blanks at the start and end of the line are trimmed: write a space there as [ ] or a tab as \\t"
TRIMMED_RULE_BLANKS = (
    "blanks at the start and end of each line are trimmed, so a replacement can't end in a space"
    " (a pattern can write one there as [ ])"
)
# What the trimming takes off each end of a line, and all the notes call
# "blanks": a no-break space or other Unicode space pasted from a web page is
# kept, as part of the pattern.
BLANKS = " \t"
CASE_KEYS = {"text", "why", "hidden", "goal", "want"}
TOP_KEYS = {"mode", "file", "match", "reject"}


class AuthorError(Exception):
    """A mistake in the lesson's cases.toml, not the learner's."""


class BadRule(Exception):
    """A replacement that can't be used, found only when it is applied:
    reported once, not once per sample."""


def show(text):
    """A sample as the learner reads it: in double quotes, with a double
    quote inside written as \", and tabs and other control characters
    written as escapes."""
    out = []
    for ch in text:
        if ch == '"':
            out.append('\\"')
        elif ch == "\t":
            out.append("\\t")
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ord(ch) < 32 or ord(ch) == 127:
            out.append("\\x%02x" % ord(ch))
        else:
            out.append(ch)
    return '"' + "".join(out) + '"'


def show_value(value):
    """A findall result, or a `want` list, written with double quotes:
    strings, and lists or tuples of them."""
    if isinstance(value, str):
        return show(value)
    inner = ", ".join(show_value(v) for v in value)
    return "(" + inner + ")" if isinstance(value, tuple) else "[" + inner + "]"


def with_why(message, case):
    why = case.get("why")
    return message + ": " + why if why else message


def load_cases(lesson_dir):
    path = os.path.join(lesson_dir, "cases.toml")
    try:
        with open(path, "rb") as f:
            data = tomllib.load(f)
    except FileNotFoundError:
        raise AuthorError("cases.toml is missing from the lesson folder")
    except tomllib.TOMLDecodeError as e:
        raise AuthorError("cases.toml doesn't parse: %s" % e)
    unknown = set(data) - TOP_KEYS
    if unknown:
        raise AuthorError("cases.toml has unknown keys: %s" % ", ".join(sorted(unknown)))
    mode = data.get("mode", "whole")
    if mode not in MODES:
        raise AuthorError("cases.toml mode %r isn't one of %s" % (mode, ", ".join(MODES)))
    default_file = "rule.txt" if mode == "sub" else "pattern.txt"
    file = data.get("file", default_file)
    if not isinstance(file, str) or not file:
        raise AuthorError("cases.toml file must be a file name")
    cases = []
    for kind in ("match", "reject"):
        rows = data.get(kind, [])
        if not isinstance(rows, list):
            raise AuthorError("cases.toml %s must be [[%s]] tables" % (kind, kind))
        for row in rows:
            cases.append((kind, check_case(kind, row, mode)))
    if not cases:
        raise AuthorError("cases.toml has no [[match]] or [[reject]] samples")
    return mode, file, cases


def check_case(kind, row, mode):
    if not isinstance(row, dict):
        raise AuthorError("cases.toml: each [[%s]] must be a table" % kind)
    unknown = set(row) - CASE_KEYS
    if unknown:
        raise AuthorError("cases.toml: unknown keys in a [[%s]]: %s" % (kind, ", ".join(sorted(unknown))))
    text = row.get("text")
    if not isinstance(text, str):
        raise AuthorError("cases.toml: a [[%s]] has no text" % kind)
    if len(text) > MAX_SAMPLE:
        raise AuthorError("cases.toml: sample %s is over %d characters" % (show(text[:30]), MAX_SAMPLE))
    for key in ("why", "goal"):
        if key in row and not isinstance(row[key], str):
            raise AuthorError("cases.toml: %s must be a string" % key)
    if "hidden" in row and not isinstance(row["hidden"], bool):
        raise AuthorError("cases.toml: hidden must be true or false")
    needs_want = kind == "match" and mode in ("first", "findall", "groups", "sub")
    if needs_want and "want" not in row:
        raise AuthorError("cases.toml: a [[match]] in %s mode needs want (%s)" % (mode, show(text)))
    if "want" in row and not needs_want:
        raise AuthorError("cases.toml: want isn't used by a [[%s]] in %s mode" % (kind, mode))
    if kind == "reject" and mode == "sub":
        raise AuthorError("cases.toml: sub mode has no [[reject]]: give the unchanged line as want")
    if needs_want:
        want = row["want"]
        if mode in ("first", "sub") and not isinstance(want, str):
            raise AuthorError("cases.toml: want must be a string in %s mode" % mode)
        if mode == "findall" and not isinstance(want, list):
            raise AuthorError("cases.toml: want must be a list in findall mode")
        if mode == "groups" and not isinstance(want, (list, dict)):
            raise AuthorError("cases.toml: want must be a list or a table in groups mode")
    return row


def read_lines(work_dir, file):
    """The file's non-comment lines as (trimmed, untrimmed) pairs, or a
    learner-facing message. The untrimmed line (without its \r) shows
    what the trimming took off either end."""
    path = os.path.join(work_dir, file)
    try:
        with open(path, "rb") as f:
            raw = f.read()
    except FileNotFoundError:
        return None, "%s isn't in your work folder: press Reset to get it back" % file
    except IsADirectoryError:
        return None, "%s is a folder, not a file: press Reset to get the file back" % file
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError:
        return None, "%s isn't plain UTF-8 text: press Reset and write it again" % file
    if text.startswith("\ufeff"):
        text = text[1:]
    lines = []
    # Only a real line break ends a line: str.splitlines() would also split
    # on form feeds, U+2028 and the like inside a pasted pattern.
    for line in text.split("\n"):
        line = line.rstrip("\r")
        stripped = line.strip(BLANKS)
        if stripped and not stripped.startswith("#"):
            lines.append((stripped, line))
    return lines, None


# Python's message for another tool's named group, (?<name>…): "unknown
# extension ?<u". (?<= and (?<! are look-behinds, which Python has.
OTHER_NAMED_GROUP = re.compile(r"unknown extension \?<[^=!]")


def compile_or_message(pattern, label):
    try:
        return re.compile(pattern), None
    except re.error as e:
        message = "%s isn't a valid pattern: %s" % (label, e)
        if OTHER_NAMED_GROUP.match(str(e)):
            message += ": Python writes a named group as (?P<name>…)"
        return None, message
    except (OverflowError, RecursionError, ValueError) as e:
        return None, "%s isn't a valid pattern: %s" % (label, e)


def read_pattern(work_dir, file):
    """(compiled, problem, trimmed): the flag says whether blanks were
    trimmed off either end of the pattern's line."""
    lines, problem = read_lines(work_dir, file)
    if problem:
        return None, problem, False
    if not lines:
        return None, "%s has no pattern yet: write it on a line that doesn't start with #" % file, False
    if len(lines) > 1:
        return None, "%s should hold one pattern; it has %d lines that aren't comments" % (file, len(lines)), False
    line, untrimmed = lines[0]
    compiled, problem = compile_or_message(line, file)
    # Only when the line really had a blank after the backslash: a pattern
    # typed ending in a lone backslash gets Python's message alone.
    if problem and untrimmed != untrimmed.rstrip(BLANKS) and ends_in_lone_backslash(line):
        problem += ": " + TRIMMED_BLANKS
    return compiled, problem, untrimmed != line


def ends_in_lone_backslash(line):
    """True when the line ends in an odd number of backslashes: an escape
    whose character was a space the trimming took away."""
    n = len(line) - len(line.rstrip("\\"))
    return n % 2 == 1


def read_rules(work_dir, file):
    """(rules, problem, trimmed): the flag says whether blanks that could
    matter were trimmed off a rule's line: any at its start, or at its end
    after a replacement (after a bare " ->" they are the usual way to write
    an empty replacement)."""
    lines, problem = read_lines(work_dir, file)
    if problem:
        return None, problem, False
    if not lines:
        return None, (
            "%s has no rule yet: write PATTERN -> REPLACEMENT on a line that doesn't start with #" % file
        ), False
    if file == "rule.txt" and len(lines) > 1:
        return None, "%s should hold one rule; it has %d lines that aren't comments" % (file, len(lines)), False
    trimmed = any(
        untrimmed != untrimmed.lstrip(BLANKS)
        or (untrimmed != untrimmed.rstrip(BLANKS) and not line.endswith(" ->"))
        for line, untrimmed in lines
    )
    rules = []
    for n, (line, _) in enumerate(lines, 1):
        label = file if len(lines) == 1 else "%s rule %d" % (file, n)
        if " -> " in line:
            pattern, replacement = line.split(" -> ", 1)
        elif line.endswith(" ->"):
            pattern, replacement = line[:-3], ""
        elif line.startswith("->"):
            return None, "%s has no pattern before \" -> \"" % label, False
        else:
            return None, "%s has no \" -> \": write PATTERN -> REPLACEMENT" % label, False
        compiled, problem = compile_or_message(pattern, label)
        if problem:
            return None, problem, False
        rules.append((label, compiled, replacement))
    return rules, None, trimmed


def try_case(mode, kind, case, compiled):
    """None when the case passes, else the learner's message."""
    text = case["text"]
    if mode == "sub":
        return try_sub(case, compiled)
    if mode == "whole":
        m = compiled.fullmatch(text)
    else:
        m = compiled.search(text)
    if kind == "reject":
        if m is None:
            return None
        message = with_why("your pattern matches %s, which it shouldn't" % show(text), case)
        # After the why, so the sample's reason stays next to the sample.
        if m.group(0) == "" and text != "":
            message += " (it matches an empty piece of the text: something in it can match nothing)"
        return message
    if m is None:
        return with_why("your pattern doesn't match %s, which it should" % show(text), case)
    if mode in ("whole", "find"):
        return None
    want = case["want"]
    if mode == "first":
        got = m.group(0)
        if got == want:
            return None
        return with_why(
            "in %s your pattern's first match is %s; it should be %s" % (show(text), show(got), show(want)),
            case,
        )
    if mode == "findall":
        got = compiled.findall(text)
        if [list(g) if isinstance(g, tuple) else g for g in got] == want:
            return None
        # Tuples shown as lists, as want (from TOML) is, so the brackets
        # aren't mistaken for part of the difference.
        shown = [list(g) if isinstance(g, tuple) else g for g in got]
        message = with_why(
            "in %s findall gives %s; it should be %s" % (show(text), show_value(shown), show_value(want)),
            case,
        )
        # After the why, as the empty-match note is: it's about the
        # pattern, not the sample.
        if got and isinstance(got[0], tuple) and want and isinstance(want[0], str):
            n = len(got[0])
            shape = "pairs" if n == 2 else "groups of %d" % n
            message += (
                " (your pattern has %d capturing groups, so findall gives %s: keep one capturing group"
                " and make the others non-capturing with (?:…))" % (n, shape)
            )
        return message
    return try_groups(case, m)


def try_groups(case, m):
    text, want = case["text"], case["want"]
    if isinstance(want, list):
        got = m.groups()
        if len(got) != len(want):
            return with_why(
                "your pattern has %d capturing %s; %s needs %d"
                % (len(got), "group" if len(got) == 1 else "groups", show(text), len(want)),
                case,
            )
        for n, (g, w) in enumerate(zip(got, want), 1):
            problem = group_problem(text, "group %d" % n, g, w)
            if problem:
                return with_why(problem, case)
        return None
    names = m.re.groupindex
    for name, w in want.items():
        if name not in names:
            # The same for every sample, so no why: run() prints it once.
            return "your pattern has no group named %s: write it as (?P<%s>…)" % (show(name), name)
        problem = group_problem(text, "the group %s" % show(name), m.group(name), w)
        if problem:
            return with_why(problem, case)
    return None


def group_problem(text, label, got, want):
    if want is False:
        if got is None:
            return None
        return "in %s %s is %s; it should match nothing" % (show(text), label, show(got))
    if got == want:
        return None
    if got is None:
        return "in %s %s matched nothing; it should be %s" % (show(text), label, show(want))
    return "in %s %s is %s; it should be %s" % (show(text), label, show(got), show(want))


def try_sub(case, rules):
    text, want = case["text"], case["want"]
    out = text
    for label, compiled, replacement in rules:
        try:
            out = compiled.sub(replacement, out)
        except (re.error, IndexError) as e:
            raise BadRule("%s has a replacement that isn't valid: %s" % (label, e))
    if out == want:
        return None
    return with_why("%s becomes %s; it should be %s" % (show(text), show(out), show(want)), case)


def run(lesson_dir, work_dir, goal=None):
    """The failure messages for the learner's work (empty: it passes).
    Raises AuthorError for a mistake in cases.toml."""
    mode, file, cases = load_cases(lesson_dir)
    if goal is not None:
        for kind, case in cases:
            if "goal" not in case:
                raise AuthorError(
                    "cases.toml: the [[%s]] %r has no goal: in a project every sample names its goal"
                    % (kind, case["text"])
                )
        cases = [(k, c) for k, c in cases if c.get("goal") == goal]
        if not cases:
            raise AuthorError("cases.toml has no samples for the goal %r" % goal)
    if mode == "sub":
        compiled, problem, trimmed = read_rules(work_dir, file)
        note = TRIMMED_RULE_BLANKS
    else:
        compiled, problem, trimmed = read_pattern(work_dir, file)
        note = TRIMMED_BLANKS
    if problem:
        return [problem]
    ordered = [kc for kc in cases if not kc[1].get("hidden")] + [kc for kc in cases if kc[1].get("hidden")]
    fails = []
    for kind, case in ordered:
        try:
            message = try_case(mode, kind, case, compiled)
        except BadRule as e:
            return [str(e)]
        if message and message not in fails:
            fails.append(message)
            if len(fails) == MAX_FAILS:
                break
    # A space typed at either end of the pattern is gone, and the failures
    # above don't say so: say it once, after them.
    if fails and trimmed:
        fails.append("%s: %s" % (file, note))
    return fails


def main(argv):
    if len(argv) > 2:
        sys.stderr.write("regexcheck.py takes at most one argument, a goal name\n")
        return 2
    lesson_dir = os.environ.get("LESSON_DIR")
    if not lesson_dir:
        sys.stderr.write("LESSON_DIR isn't set\n")
        return 2
    work_dir = os.environ.get("WORK_DIR") or "."
    goal = argv[1] if len(argv) == 2 else None
    try:
        fails = run(lesson_dir, work_dir, goal)
    except AuthorError as e:
        sys.stderr.write("regexcheck: %s\n" % e)
        return 2
    for message in fails:
        sys.stdout.write(json.dumps({"fail": message}) + "\n")
    sys.stdout.flush()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
