"""harden-sshd: sshd_config must give PermitRootLogin no, PasswordAuthentication
no and MaxAuthTries from 1 to 3, read the way sshd reads the file (sshdcheck:
the first value for each keyword wins, keywords in any capitals, comments and
blank lines skipped, only settings above the first Match line count as
global). The rest of the file must stay: Subsystem and UsePAM are still set.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import sshdcheck as sc  # noqa: E402

path = sc.work_file()
fails = []
if not os.path.exists(path):
    checkkit.report(["there's no sshd_config in the work folder: press Reset to get it back"])
    sys.exit(0)
settings, _ = sc.parse(sc.read(path))
if not settings:
    checkkit.report(["sshd_config has no settings left: press Reset to get the file back, then change the three lines"])
    sys.exit(0)

TARGETS = ("permitrootlogin", "passwordauthentication", "maxauthtries")
fails += sc.misspelt(settings, TARGETS)


def root_weak(value):
    v = value.lower()
    if v in ("prohibit-password", "without-password"):
        return "that still lets root sign in with a key. The baseline is no"
    if v == "forced-commands-only":
        return "that still lets root run set commands with a key. The baseline is no"
    if v not in ("yes", "no"):
        return "that isn't a value sshd knows for this keyword. The baseline is no"
    return None


def tries_good(value):
    return value.isdigit() and 1 <= int(value) <= 3


def tries_weak(value):
    if value.isdigit() and int(value) == 0:
        return "0 would refuse every sign-in, keys included. Use 3 or fewer, but at least 1"
    if not value.isdigit():
        return "MaxAuthTries takes a whole number. Use 3 or fewer"
    return "that allows too many tries per connection. Use 3 or fewer"


def yes_no_weak(value):
    if not sc.yes_no(value):
        return "that isn't yes or no. The baseline is no"
    return None


fails += sc.check(settings, "permitrootlogin", sc.is_no, "no", root_weak)
fails += sc.check(settings, "passwordauthentication", sc.is_no, "no", yes_no_weak)
fails += sc.check(settings, "maxauthtries", tries_good, "3 or fewer", tries_weak)
fails += sc.kept(settings, ("subsystem", "usepam"))
checkkit.report(fails)
