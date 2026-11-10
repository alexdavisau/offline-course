"""What the SSH hardening lessons' checks share: reading an sshd_config the way
sshd(8) reads it, as sshd_config(5) describes. Standard library only.

- Blank lines and lines starting with # set nothing. A word starting with an
  unquoted # ends the line, so a comment after a value is ignored.
- Arguments may be in double or single quotes, as sshd's own splitter allows.
- The single-valued keywords take one value: sshd refuses to start on a line
  with more, so check() fails that line, global or inside a Match block.
- A line is a keyword and its arguments, split by spaces or tabs, or by one =
  with optional spaces round it.
- Keywords are read in any capitals. The yes/no values are compared in any
  capitals too (sshd itself does); group names and paths are not.
- For most keywords, the first value sshd obtains is the one it uses: a
  later line with the same keyword changes nothing. The list keywords
  (AllowGroups, AllowUsers, DenyGroups, DenyUsers) are the exception: each
  line adds its values to the list (see list_values).
- ChallengeResponseAuthentication is the old name of
  KbdInteractiveAuthentication, and sshd reads both as one keyword, so the
  first line with either name sets it.
- A Match line starts a block that runs to the next Match line or the end of
  the file. Its settings apply only to the connections it matches, and for
  those they override the global ones above. So a baseline setting must come
  from the global part (before the first Match), and no Match block may set it
  to anything weaker.

Messages name keywords, line numbers and values from fixed sets only, never
other text from the learner's file.
"""

import os

ALIASES = {"challengeresponseauthentication": "kbdinteractiveauthentication"}

# How each keyword is written in messages.
NAMES = {
    "permitrootlogin": "PermitRootLogin",
    "passwordauthentication": "PasswordAuthentication",
    "kbdinteractiveauthentication": "KbdInteractiveAuthentication",
    "maxauthtries": "MaxAuthTries",
    "clientaliveinterval": "ClientAliveInterval",
    "clientalivecountmax": "ClientAliveCountMax",
    "allowgroups": "AllowGroups",
    "banner": "Banner",
    "subsystem": "Subsystem",
    "usepam": "UsePAM",
}

# Values a message may repeat, because they come from a fixed set.
SAFE_VALUES = {"yes", "no", "prohibit-password", "without-password", "forced-commands-only", "none"}


class Setting:
    def __init__(self, line, keyword, args, block):
        self.line = line  # 1-based line number
        self.written = keyword  # as typed, for spotting misspellings only
        self.key = ALIASES.get(keyword.lower(), keyword.lower())
        self.old_name = keyword.lower() in ALIASES
        self.args = args
        self.value = args[0] if args else ""
        self.block = block  # None in the global part, else the Match line's number


def _words(rest):
    """The arguments of a line: split on blanks, double or single quotes kept
    together, stopping at a word that starts with an unquoted #."""
    words = []
    i, n = 0, len(rest)
    while i < n:
        while i < n and rest[i] in " \t":
            i += 1
        if i >= n or rest[i] == "#":
            break
        if rest[i] in "\"'":
            j = rest.find(rest[i], i + 1)
            if j < 0:
                j = n
            words.append(rest[i + 1:j])
            i = j + 1
        else:
            j = i
            while j < n and rest[j] not in " \t":
                j += 1
            words.append(rest[i:j])
            i = j
    return words


def parse(text):
    """(settings, match_lines): every setting line in order, and the line
    numbers of the Match lines."""
    settings = []
    matches = []
    block = None
    for number, raw in enumerate(text.replace("\r\n", "\n").replace("\r", "\n").split("\n"), 1):
        line = raw.strip(" \t\f\v﻿")
        if not line or line.startswith("#"):
            continue
        j = 0
        while j < len(line) and (line[j].isalnum() or line[j] == "_"):
            j += 1
        keyword, rest = line[:j], line[j:].lstrip(" \t")
        if not keyword:
            continue
        if rest.startswith("="):
            rest = rest[1:]
        args = _words(rest)
        if keyword.lower() == "match":
            block = number
            matches.append(number)
            continue
        settings.append(Setting(number, keyword, args, block))
    return settings, matches


def read(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        return f.read()


def work_file(name="sshd_config"):
    return os.path.join(os.environ["WORK_DIR"], name)


def first_global(settings, key):
    """The global setting sshd uses for key, or None."""
    for s in settings:
        if s.key == key and s.block is None:
            return s
    return None


def later_globals(settings, key, after):
    return [s for s in settings if s.key == key and s.block is None and s.line > after.line]


def in_matches(settings, key):
    """The first setting of key in each Match block, in order."""
    seen = set()
    out = []
    for s in settings:
        if s.key == key and s.block is not None and s.block not in seen:
            seen.add(s.block)
            out.append(s)
    return out


def name(key):
    return NAMES.get(key, key)


def shown(value):
    """A value fit to repeat in a message, or None."""
    v = value.lower()
    if v in SAFE_VALUES or (value.isdigit() and len(value) <= 6):
        return value
    return None


def _distance(a, b):
    prev = list(range(len(b) + 1))
    for i, ca in enumerate(a, 1):
        cur = [i]
        for j, cb in enumerate(b, 1):
            cur.append(min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (ca != cb)))
        prev = cur
    return prev[-1]


def misspelt(settings, keys):
    """Messages for lines whose keyword is a near miss of one of keys."""
    out = []
    for s in settings:
        k = s.written.lower()
        if k in keys or k in ALIASES:
            continue
        for key in keys:
            if _distance(k, key) <= 2:
                out.append(
                    f"line {s.line} looks like a misspelt {name(key)}: sshd refuses to start "
                    "when it meets a keyword it doesn't know, so check the spelling"
                )
                break
    return out


def kept(settings, keys):
    """Messages for settings the starter has that the file no longer has."""
    out = []
    for key in keys:
        if not any(s.key == key for s in settings):
            why = {
                "subsystem": "so SFTP would stop working",
                "usepam": "so sshd would stop using the server's sign-in and session rules",
            }.get(key, "")
            out.append(
                f"keep the file's other settings and change only what the task names: {name(key)} is gone"
                + (f", {why}" if why else "")
                + ". Press Reset to start again if you need to"
            )
    return out


def check(settings, key, good, want, weak=None):
    """Messages for one baseline setting. good(value) says whether a value
    meets the baseline; want is the baseline in words ("no", "3 or fewer");
    weak(value), if given, returns a message (or None) explaining a known bad
    value."""
    s = first_global(settings, key)
    k = name(key)
    # sshd refuses to start on any line with a second value, global or inside
    # a Match block, whether or not that line is the one it would use.
    for t in settings:
        if t.key == key and len(t.args) > 1:
            where = f" (inside the Match block that starts on line {t.block})" if t.block is not None else ""
            return [
                f"{k} on line {t.line}{where} has more than one value: sshd refuses to start on that line, "
                f"as {k} takes one value. Keep only {want}"
            ]
    if s is None:
        moved = [m for m in in_matches(settings, key) if good(m.value)]
        if moved:
            m = moved[0]
            return [
                f"{k} on line {m.line} is inside the Match block that starts on line {m.block}, "
                "so it applies only to the connections that block matches. Move it above the first Match line"
            ]
        return [f"{k} isn't set, so sshd uses its built-in default: set it to {want}"]
    if not good(s.value):
        later = [t for t in later_globals(settings, key, s) if good(t.value)]
        v = shown(s.value)
        written = "ChallengeResponseAuthentication" if s.old_name else k
        said = f"{written} {v}" if v else written
        old = f" (the old name of {k}, which sshd reads as the same setting)" if s.old_name else ""
        if later:
            return [
                f"{said} on line {s.line} is the value sshd uses{old}: it takes the first value it reads "
                f"for a keyword, so line {later[0].line} changes nothing. Change line {s.line}, or delete it"
            ]
        inside = [m for m in in_matches(settings, key) if good(m.value)]
        if inside:
            m = inside[0]
            return [
                f"{said} on line {s.line} is the value sshd uses for everyone{old}: the {k} on line {m.line} "
                f"is inside the Match block that starts on line {m.block}, so it applies only to the "
                f"connections that block matches. Change line {s.line} instead"
            ]
        extra = weak(s.value) if weak else None
        if extra:
            return [f"{said} on line {s.line}: {extra}"]
        return [f"{said} on line {s.line}{old} doesn't meet the baseline: set it to {want}"]
    for m in in_matches(settings, key):
        if not good(m.value):
            v = shown(m.value)
            said = f"{k} {v}" if v else k
            return [
                f"the Match block that starts on line {m.block} sets {said} on line {m.line}, "
                "which overrides the global setting for every connection that block matches: "
                "remove it, or the whole block if nothing else in it is needed"
            ]
    return []


def list_values(settings, key, block=None):
    """For a list keyword (AllowGroups and the like), every line in the
    global part (block None) or in one Match block, in order: the lines add
    up, so all of them count."""
    return [s for s in settings if s.key == key and s.block == block]


def yes_no(value):
    return value.lower() in ("yes", "no")


def is_no(value):
    return value.lower() == "no"


def whole_number(value):
    return value.isdigit()
