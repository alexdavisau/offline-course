"""harden-the-dock-server: one goal of the project, named by the first argument.

sshd_config is read the way sshd reads it (sshdcheck: the first value for each
keyword wins, keywords in any capitals, comments and blank lines skipped,
ChallengeResponseAuthentication read as KbdInteractiveAuthentication, only
settings above the first Match line counting as global, and no Match block
allowed to weaken a goal's setting). Every goal also needs the rest of the
file kept: Subsystem and UsePAM still set.

  root       PermitRootLogin no
  passwords  PasswordAuthentication no and KbdInteractiveAuthentication no
  tries      MaxAuthTries from 1 to 3
  dead       ClientAliveInterval from 1 to 300 and ClientAliveCountMax 1 to 3
  groups     AllowGroups ops, and nothing else
  banner     Banner set to a full path, such as /etc/issue.net (stretch)
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import sshdcheck as sc  # noqa: E402

goal = sys.argv[1]
path = sc.work_file()
if not os.path.exists(path):
    checkkit.report(["there's no sshd_config in the work folder: press Reset to get it back"])
    sys.exit(0)
settings, _ = sc.parse(sc.read(path))
if not settings:
    checkkit.report(["sshd_config has no settings left: press Reset to get the file back"])
    sys.exit(0)

GROUPS = {"ops", "dock-staff"}  # the only group names a message may repeat


def yes_no_weak(value):
    if not sc.yes_no(value):
        return "that isn't yes or no. The standard is no"
    return None


def root_weak(value):
    v = value.lower()
    if v in ("prohibit-password", "without-password"):
        return "that still lets root sign in with a key. The standard is no"
    if v == "forced-commands-only":
        return "that still lets root run set commands with a key. The standard is no"
    return yes_no_weak(value)


def tries_good(value):
    return value.isdigit() and 1 <= int(value) <= 3


def tries_weak(value):
    if not value.isdigit():
        return "MaxAuthTries takes a whole number. Use 3 or fewer"
    if int(value) == 0:
        return "0 would refuse every sign-in, keys included. Use 3 or fewer, but at least 1"
    return "that allows too many tries per connection. Use 3 or fewer"


def interval_good(value):
    return value.isdigit() and 1 <= int(value) <= 300


def interval_weak(value):
    if not value.isdigit():
        return "ClientAliveInterval takes a number of seconds. Use 300 or fewer"
    if int(value) == 0:
        return "0 turns the checks off, so a dead connection is never dropped. Use 300 or fewer, but at least 1"
    return "that waits too long between checks. Use 300 seconds or fewer"


def count_good(value):
    return value.isdigit() and 1 <= int(value) <= 3


def count_weak(value):
    if not value.isdigit():
        return "ClientAliveCountMax takes a whole number. Use 1 to 3"
    if int(value) == 0:
        return "0 turns dropping off (since OpenSSH 8.2), so a dead connection stays open. Use 1 to 3"
    return "that allows too many unanswered checks. Use 1 to 3"


def groups_good(args):
    return args == ["ops"]


def groups(settings):
    """AllowGroups takes a list, so it's checked on all its arguments."""
    k = "AllowGroups"
    s = sc.first_global(settings, "allowgroups")
    if s is None:
        inside = sc.in_matches(settings, "allowgroups")
        if inside:
            m = inside[0]
            return [
                f"{k} on line {m.line} is inside the Match block that starts on line {m.block}, "
                "so it applies only to the connections that block matches. Move it above the first Match line"
            ]
        return [f"{k} isn't set, so every account may sign in: set it to ops"]
    if not groups_good(s.args):
        later = [t for t in sc.later_globals(settings, "allowgroups", s) if groups_good(t.args)]
        if later:
            return [
                f"{k} on line {s.line} is the value sshd uses: it takes the first value it reads "
                f"for a keyword, so line {later[0].line} changes nothing. Change line {s.line}, or delete it"
            ]
        lower = [a.lower() for a in s.args]
        if "dock-staff" in s.args:
            return [
                f"{k} on line {s.line} still lets dock-staff sign in: the standard is the ops group only, "
                "so remove dock-staff"
            ]
        if "ops" in lower and "ops" not in s.args:
            return [
                f"{k} on line {s.line} names the group in capitals: group names are matched exactly, "
                "and Larkspur's group is ops, in small letters"
            ]
        if "ops" in s.args:
            return [f"{k} on line {s.line} lets in more than the ops group: list ops only"]
        return [f"{k} on line {s.line} doesn't name the ops group: set it to ops"]
    for m in sc.in_matches(settings, "allowgroups"):
        if not groups_good(m.args):
            return [
                f"the Match block that starts on line {m.block} sets {k} on line {m.line}, "
                "which overrides the global setting for every connection that block matches: "
                "remove it, or the whole block if nothing else in it is needed"
            ]
    return []


def banner_good(value):
    return value.startswith("/") and len(value) > 1


def banner_weak(value):
    if value.lower() == "none":
        return "none shows no banner. Set it to the legal notice's file, /etc/issue.net"
    return "Banner takes the full path of the file to show, starting with /. Set it to /etc/issue.net"


fails = []
if goal == "root":
    fails += sc.misspelt(settings, ("permitrootlogin",))
    fails += sc.check(settings, "permitrootlogin", sc.is_no, "no", root_weak)
elif goal == "passwords":
    fails += sc.misspelt(settings, ("passwordauthentication", "kbdinteractiveauthentication"))
    fails += sc.check(settings, "passwordauthentication", sc.is_no, "no", yes_no_weak)
    fails += sc.check(settings, "kbdinteractiveauthentication", sc.is_no, "no", yes_no_weak)
elif goal == "tries":
    fails += sc.misspelt(settings, ("maxauthtries",))
    fails += sc.check(settings, "maxauthtries", tries_good, "3 or fewer", tries_weak)
elif goal == "dead":
    fails += sc.misspelt(settings, ("clientaliveinterval", "clientalivecountmax"))
    fails += sc.check(settings, "clientaliveinterval", interval_good, "300 or fewer", interval_weak)
    fails += sc.check(settings, "clientalivecountmax", count_good, "1 to 3", count_weak)
elif goal == "groups":
    fails += sc.misspelt(settings, ("allowgroups",))
    fails += groups(settings)
elif goal == "banner":
    fails += sc.misspelt(settings, ("banner",))
    fails += sc.check(settings, "banner", banner_good, "the legal notice's file, /etc/issue.net", banner_weak)
else:
    fails.append(f"unknown goal {goal!r}")
fails += sc.kept(settings, ("subsystem", "usepam"))
checkkit.report(fails)
