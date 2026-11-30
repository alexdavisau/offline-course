#!/usr/bin/env python3
"""make_variants.py: builds the shell lessons' mistake variants by running them.

Each variant below is the commands a learner might type. They run under `sh` in a
fresh working copy (the starter, plus the solution for `base solution`), and the
result is saved as an overlay: new and changed files, and a `.removed` list for
files that went. So each variant is a real working copy, not a hand-made guess.
tests/shell_lessons.rs then checks each one under sh, dash, bash and bash --posix.

Usage, from the repository root:  python3 tests/fixtures_shell_variants/make_variants.py [PREFIX]
It rewrites every variant folder it lists (and only those), or only those whose
lesson starts with PREFIX (such as 06-). Add rows to VARIANTS for new lessons.
A lesson written `regex/<chapter>/<lesson>` is the Regex course's (its grep and
sed lessons); its variants go in `regex/` here.
`security-practitioner-1/<chapter>/<lesson>` is Security Practitioner part 1's
(its terminal lessons), with its variants in `security-practitioner-1/` here,
`security-practitioner-2/...` part 2's, in `security-practitioner-2/`,
`security-practitioner-3/...` part 3's, in `security-practitioner-3/`, and
`security-practitioner-4/...` part 4's, in `security-practitioner-4/`.

File modes: the commands run with umask 022, on starter files set to 644 (base
"starter") or 664 (base "starter664", the installer's other usual umask), with
the solution's files 644 and its <lesson>.modes applied (base "solution"). Every
file whose mode ends up other than 644, or that the commands changed, is listed
in the variant's `.modes`, and
tests/shell_lessons.rs sets the same modes, so a chmod mistake is recorded too.
"""

import os
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
MODULE = os.path.join(ROOT, "modules", "shell")
HERE = os.path.join(ROOT, "tests", "fixtures_shell_variants")

# 2026-11-03 00:00:00 UTC: every starter file's time when the commands run.
FIXED_TIME = 1793664000

C3 = "03-reading-and-redirecting"
C4 = "04-pipes-and-filters"
C5 = "05-finding-things"
C6 = "06-permissions-and-environment"

HEAD = "Tracker errors, night of 2 November"
LOG_EXCERPT = (
    "sh tracker.sh > info.log 2> errors.log; tail -n 20 errors.log > last20.txt; "
    "wc -l errors.log > error-count.txt; echo '" + HEAD + "' > report.txt; "
    "tail -n 5 errors.log >> report.txt; sha256sum errors.log > errors.sha256"
)
TOP_FIVE = (
    "grep -v healthz logs/access.log | cut -d ' ' -f 1 | sort | uniq -c | sort -rn | head -n 5 > top.txt; "
    "cut -d ' ' -f 8 logs/access.log | grep 404 | wc -l > notfound.txt; "
    "cut -d ' ' -f 1 logs/access.log | sort -u | wc -l > distinct.txt"
)
TAGGED = (
    "sh setup.sh; find 'Shared Drive' -name '*.md' -print0 | xargs -0 grep -l '#incident' > tagged.txt; "
    "wc -l tagged.txt > count.txt; find 'Shared Drive' -name '*.bak' -print0 | xargs -0 rm; "
    "find 'Shared Drive/Scans' -type f -mtime +30 > old-scans.txt; find 'Shared Drive' -type d > folders.txt"
)

# (lesson, variant, base, commands, expect lines)
VARIANTS = [
    (f"{C3}/01-head", "ok-head-n", "starter", "head -n 4 logs/access.log > first.txt", ["- pass"]),
    (f"{C3}/01-head", "ok-old-form", "starter", "head -4 logs/access.log > first.txt", ["- pass"]),
    (f"{C3}/01-head", "no-n", "starter", "head logs/access.log > first.txt", ["- fail head's default"]),
    (f"{C3}/01-head", "used-tail", "starter", "tail -n 4 logs/access.log > first.txt", ["- fail the last 4 lines"]),
    (f"{C3}/01-head", "three", "starter", "head -n 3 logs/access.log > first.txt", ["- fail holds 3 lines"]),
    (f"{C3}/02-tail", "ok-tail", "starter", "tail -n 3 logs/temps.log > latest.txt", ["- pass"]),
    (f"{C3}/02-tail", "used-head", "starter", "head -n 3 logs/temps.log > latest.txt", ["- fail the oldest"]),
    (f"{C3}/02-tail", "no-n", "starter", "tail logs/temps.log > latest.txt", ["- fail tail's default"]),
    (f"{C3}/03-wc", "ok-wc-l", "starter", "wc -l logs/access.log > count.txt", ["- pass"]),
    (f"{C3}/03-wc", "ok-plain-wc", "starter", "wc logs/access.log > count.txt", ["- pass"]),
    (f"{C3}/03-wc", "ok-bsd-padding", "starter", "printf '      30 logs/access.log\\n' > count.txt", ["- pass"]),
    (f"{C3}/03-wc", "words", "starter", "wc -w logs/access.log > count.txt", ["- fail number of words"]),
    (f"{C3}/03-wc", "bytes", "starter", "wc -c logs/access.log > count.txt", ["- fail number of bytes"]),
    (f"{C3}/05-append", "ok-single-quotes", "starter", "echo '14:00 handover to Ben' >> shift-notes.txt", ["- pass"]),
    (f"{C3}/05-append", "replaced", "starter", "echo '14:00 handover to Ben' > shift-notes.txt", ["- fail >> adds to a file, > replaces it"]),
    (f"{C3}/05-append", "twice", "starter", "echo '14:00 handover to Ben' >> shift-notes.txt; echo '14:00 handover to Ben' >> shift-notes.txt", ["- fail there twice"]),
    (f"{C3}/06-stderr-to-file", "ok", "starter", "sh noisy.sh > out.txt 2> errors.txt", ["- pass"]),
    (f"{C3}/06-stderr-to-file", "no-2", "starter", "sh noisy.sh > out.txt", ["- fail the warnings went to the screen"]),
    (f"{C3}/06-stderr-to-file", "discarded", "starter", "sh noisy.sh > out.txt 2>/dev/null", ["- fail no errors.txt yet"]),
    (f"{C3}/06-stderr-to-file", "all-in-out", "starter", "sh noisy.sh > out.txt 2>&1", ["- fail warnings as well"]),
    (f"{C3}/07-both-to-one-file", "ok", "starter", "sh noisy.sh > all.txt 2>&1", ["- pass"]),
    (f"{C3}/07-both-to-one-file", "ok-bash-ampersand", "starter", "bash -c 'sh noisy.sh &> all.txt'", ["- pass"]),
    (f"{C3}/07-both-to-one-file", "wrong-order", "starter", "sh noisy.sh 2>&1 > all.txt", ["- fail in that order"]),
    (f"{C3}/08-fingerprint-a-file", "ok-sha256sum", "starter", "sha256sum downloads/scanner-fw-2.3.txt downloads/scanner-fw-2.4.txt > hashes.txt; echo scanner-fw-2.4.txt > damaged.txt", ["- pass"]),
    (f"{C3}/08-fingerprint-a-file", "ok-shasum-mac", "starter", "shasum -a 256 downloads/scanner-fw-2.3.txt downloads/scanner-fw-2.4.txt > hashes.txt; echo scanner-fw-2.4.txt > damaged.txt", ["- pass"]),
    (f"{C3}/08-fingerprint-a-file", "ok-openssl", "starter", "openssl dgst -sha256 downloads/scanner-fw-2.3.txt downloads/scanner-fw-2.4.txt > hashes.txt; echo scanner-fw-2.4.txt > damaged.txt", ["- pass"]),
    (f"{C3}/08-fingerprint-a-file", "ok-from-downloads", "starter", "cd downloads && sha256sum scanner-fw-2.3.txt scanner-fw-2.4.txt > ../hashes.txt && cd .. && echo scanner-fw-2.4.txt > damaged.txt", ["- pass"]),
    (f"{C3}/08-fingerprint-a-file", "sha1", "starter", "shasum downloads/scanner-fw-2.3.txt downloads/scanner-fw-2.4.txt > hashes.txt", ["- fail that's SHA-1"]),
    (f"{C3}/08-fingerprint-a-file", "one-file", "starter", "sha256sum downloads/scanner-fw-2.3.txt > hashes.txt", ["- fail no line for scanner-fw-2.4.txt"]),
    (f"{C3}/08-fingerprint-a-file", "published", "starter", "sha256sum downloads/published.txt > hashes.txt", ["- fail no line for scanner-fw-2.3.txt"]),
    (f"{C3}/08-fingerprint-a-file", "copied-published", "starter", "cp downloads/published.txt hashes.txt; echo scanner-fw-2.4.txt > damaged.txt", ["- fail copied from published.txt"]),
    (f"{C3}/08-fingerprint-a-file", "no-damaged", "starter", "sha256sum downloads/scanner-fw-2.3.txt downloads/scanner-fw-2.4.txt > hashes.txt", ["- fail no damaged.txt"]),
    (f"{C3}/08-fingerprint-a-file", "wrong-damaged", "starter", "sha256sum downloads/scanner-fw-2.3.txt downloads/scanner-fw-2.4.txt > hashes.txt; echo scanner-fw-2.3.txt > damaged.txt", ["- fail its hash matches the published one"]),
    (f"{C3}/09-diff", "ok-normal", "starter", "diff config/sshd_config.baseline config/sshd_config > changes.txt", ["- pass"]),
    (f"{C3}/09-diff", "ok-unified", "starter", "diff -u config/sshd_config.baseline config/sshd_config > changes.txt", ["- pass"]),
    (f"{C3}/09-diff", "ok-reversed", "starter", "diff config/sshd_config config/sshd_config.baseline > changes.txt", ["- pass"]),
    (f"{C3}/09-diff", "same-file", "starter", "diff config/sshd_config config/sshd_config > changes.txt", ["- fail the two files are the same"]),
    (f"{C3}/09-diff", "one-side", "starter", "cat config/sshd_config > changes.txt", ["- fail only one side"]),
    (f"{C3}/10-log-excerpt", "ok-typed", "starter", LOG_EXCERPT,
     ["apart pass", "last20 pass", "count pass", "report pass", "hash pass"]),
    (f"{C3}/10-log-excerpt", "report-replaced", "solution", "tail -n 5 errors.log > report.txt", ["report fail the heading is gone"]),
    (f"{C3}/10-log-excerpt", "mixed", "solution", "sh tracker.sh > info.log 2>&1", ["apart fail ERROR lines too", "last20 pass"]),
    (f"{C3}/10-log-excerpt", "first20", "solution", "head -n 20 errors.log > last20.txt", ["last20 fail not the last 20"]),
    (f"{C3}/10-log-excerpt", "counted-info", "solution", "wc -l info.log > error-count.txt", ["count fail count errors.log"]),
    (f"{C3}/10-log-excerpt", "no-stretch", "solution", "rm errors.sha256", ["hash fail no errors.sha256", "apart pass", "report pass"]),
    (f"{C4}/02-pipe", "ok", "starter", "ls photos/dock | wc -l > photo-count.txt", ["- pass"]),
    (f"{C4}/02-pipe", "ls-l", "starter", "ls -l photos/dock | wc -l > photo-count.txt", ["- fail total line"]),
    (f"{C4}/03-grep", "ok", "starter", "grep 'Failed password' logs/auth.log > failed.txt", ["- pass"]),
    (f"{C4}/03-grep", "unquoted", "starter", "grep Failed password logs/auth.log > failed.txt", ["- fail more than one file"]),
    (f"{C4}/03-grep", "lower-case", "starter", "grep 'failed password' logs/auth.log > failed.txt", ["- fail case-sensitive"]),
    (f"{C4}/04-grep-ignore-case", "ok", "starter", "grep -i 'timeout' logs/app.log > timeouts.txt", ["- pass"]),
    (f"{C4}/04-grep-ignore-case", "ok-capitals", "starter", "grep -i 'TIMEOUT' logs/app.log > timeouts.txt", ["- pass"]),
    (f"{C4}/04-grep-ignore-case", "no-i", "starter", "grep 'timeout' logs/app.log > timeouts.txt", ["- fail Add -i"]),
    (f"{C4}/05-grep-invert", "ok", "starter", "grep -v 'healthz' logs/access.log > real.txt", ["- pass"]),
    (f"{C4}/05-grep-invert", "ok-by-address", "starter", "grep -v '192.0.2.10' logs/access.log > real.txt", ["- pass"]),
    (f"{C4}/05-grep-invert", "no-v", "starter", "grep 'healthz' logs/access.log > real.txt", ["- fail the opposite"]),
    (f"{C4}/06-cut", "ok", "starter", "cut -d ' ' -f 1 logs/access.log > ips.txt", ["- pass"]),
    (f"{C4}/06-cut", "no-d", "starter", "cut -f 1 logs/access.log > ips.txt", ["- fail needs -d"]),
    (f"{C4}/06-cut", "two-fields", "starter", "cut -d ' ' -f 1,8 logs/access.log > ips.txt", ["- fail field 1 only"]),
    (f"{C4}/06-cut", "wrong-field", "starter", "cut -d ' ' -f 4 logs/access.log > ips.txt", ["- fail fields count from 1"]),
    (f"{C4}/07-sort", "ok", "starter", "sort -rn maxtemps.txt > hottest.txt", ["- pass"]),
    (f"{C4}/07-sort", "ok-nr", "starter", "sort -n -r maxtemps.txt > hottest.txt", ["- pass"]),
    (f"{C4}/07-sort", "text", "starter", "sort -r maxtemps.txt > hottest.txt", ["- fail sorted as text"]),
    (f"{C4}/07-sort", "lowest-first", "starter", "sort -n maxtemps.txt > hottest.txt", ["- fail lowest first"]),
    (f"{C4}/08-sort-unique", "ok", "starter", "sort -u failed-users.txt > users.txt", ["- pass"]),
    (f"{C4}/08-sort-unique", "ok-uniq", "starter", "sort failed-users.txt | uniq > users.txt", ["- pass"]),
    (f"{C4}/08-sort-unique", "plain-sort", "starter", "sort failed-users.txt > users.txt", ["- fail add -u"]),
    (f"{C4}/10-uniq-count", "ok", "starter", "cut -d ' ' -f 8 logs/access.log | sort | uniq -c | sort -rn > status-counts.txt", ["- pass"]),
    (f"{C4}/10-uniq-count", "no-first-sort", "starter", "cut -d ' ' -f 8 logs/access.log | uniq -c | sort -rn > status-counts.txt", ["- fail uniq only joins neighbours"]),
    (f"{C4}/10-uniq-count", "no-last-sort", "starter", "cut -d ' ' -f 8 logs/access.log | sort | uniq -c > status-counts.txt", ["- fail most first"]),
    (f"{C4}/10-uniq-count", "whole-lines", "starter", "sort logs/access.log | uniq -c | sort -rn > status-counts.txt", ["- fail cut out field 8"]),
    (f"{C4}/11-top-five-ips", "ok-typed", "starter", TOP_FIVE,
     ["monitor pass", "top pass", "counts pass", "notfound pass", "distinct pass"]),
    (f"{C4}/11-top-five-ips", "monitor-left-in", "starter",
     "cut -d ' ' -f 1 logs/access.log | sort | uniq -c | sort -rn | head -n 5 > top.txt",
     ["monitor fail still in", "top fail"]),
    (f"{C4}/11-top-five-ips", "grep-404", "solution", "grep 404 logs/access.log | wc -l > notfound.txt", ["notfound fail part of a path or a size"]),
    (f"{C4}/11-top-five-ips", "top-six", "solution",
     "grep -v healthz logs/access.log | cut -d ' ' -f 1 | sort | uniq -c | sort -rn | head -n 6 > top.txt",
     ["top fail 5 lines", "monitor pass"]),
    (f"{C4}/11-top-five-ips", "no-counts", "solution",
     "grep -v healthz logs/access.log | cut -d ' ' -f 1 | sort | uniq -c | sort -rn | head -n 5 | sed 's/^ *[0-9]* //' > top.txt",
     ["top pass", "counts fail count in front"]),
    (f"{C4}/11-top-five-ips", "no-final-sort", "solution",
     "grep -v healthz logs/access.log | cut -d ' ' -f 1 | sort | uniq -c | head -n 5 > top.txt",
     ["top fail"]),
    (f"{C5}/01-find-by-name", "ok", "starter", "find share -name '*.csv' > csv-files.txt", ["- pass"]),
    (f"{C5}/01-find-by-name", "ok-trailing-slash", "starter", "find share/ -name '*.csv' > csv-files.txt", ["- pass"]),
    (f"{C5}/01-find-by-name", "unquoted", "starter", "find share -name *.csv > csv-files.txt", ["- fail Quote the pattern"]),
    (f"{C5}/01-find-by-name", "work-folder", "starter", "find . -name '*.csv' > csv-files.txt", ["- fail search share only"]),
    (f"{C5}/01-find-by-name", "saved-in-share", "starter", "cd share && find . -name '*.csv' > csv-files.txt", ["- fail inside share"]),
    (f"{C5}/01-find-by-name", "no-name", "starter", "find share -type f > csv-files.txt", ["- fail don't end in .csv"]),
    (f"{C5}/02-find-by-type", "ok", "starter", "find share -type d > folders.txt", ["- pass"]),
    (f"{C5}/02-find-by-type", "ok-without-share", "starter", "find share -mindepth 1 -type d > folders.txt", ["- pass"]),
    (f"{C5}/02-find-by-type", "no-type", "starter", "find share > folders.txt", ["- fail lists files too"]),
    (f"{C5}/03-find-by-age", "ok", "starter", "sh setup.sh; find scans -type f -mtime +30 > old.txt", ["- pass"]),
    (f"{C5}/03-find-by-age", "no-setup", "starter", "find scans -type f -mtime +30 > old.txt", ["- fail did you run sh setup.sh"]),
    (f"{C5}/03-find-by-age", "minus", "starter", "sh setup.sh; find scans -type f -mtime -30 > old.txt", ["- fail with a plus"]),
    (f"{C5}/03-find-by-age", "aged-copy", "starter", "find . -type f -exec touch -t 202401010000 {} +; sh setup.sh; find scans -type f -mtime +30 > old.txt", ["- pass"]),
    (f"{C5}/03-find-by-age", "aged-no-setup", "starter", "find . -type f -exec touch -t 202401010000 {} +; find scans -type f -mtime +30 > old.txt", ["- fail run sh setup.sh first"]),
    (f"{C5}/03-find-by-age", "no-mtime", "starter", "sh setup.sh; find scans -type f > old.txt", ["- fail lists every scan"]),
    (f"{C5}/04-grep-recursive", "ok", "starter", "grep -rl '#incident' share > tagged.txt", ["- pass"]),
    (f"{C5}/04-grep-recursive", "no-l", "starter", "grep -r '#incident' share > tagged.txt", ["- fail add -l"]),
    (f"{C5}/04-grep-recursive", "no-hash", "starter", "grep -rl 'incident' share > tagged.txt", ["- fail without the #"]),
    (f"{C5}/04-grep-recursive", "unquoted-hash", "starter", "grep -rl #incident share > tagged.txt", ["- fail put '#incident' in single quotes"]),
    (f"{C5}/04-grep-recursive", "found-nothing", "starter", "grep -rl '#Incident' share > tagged.txt", ["- fail grep found nothing"]),
    (f"{C5}/06-xargs", "ok", "starter", "find build -name '*.tmp' | xargs rm", ["- pass"]),
    (f"{C5}/06-xargs", "ok-delete", "starter", "find build -name '*.tmp' -delete", ["- pass"]),
    (f"{C5}/06-xargs", "top-only", "starter", "rm build/*.tmp", ["- fail build/cache"]),
    (f"{C5}/06-xargs", "whole-folder", "starter", "rm -r build", ["- fail has gone"]),
    (f"{C5}/08-print0", "ok", "starter", "find 'Project Notes' -name '*.bak' -print0 | xargs -0 rm", ["- pass"]),
    (f"{C5}/08-print0", "ok-delete", "starter", "find 'Project Notes' -name '*.bak' -delete", ["- pass"]),
    (f"{C5}/08-print0", "plain-xargs", "starter", "find 'Project Notes' -name '*.bak' | xargs rm", ["- fail Plain xargs splits names at spaces"]),
    (f"{C5}/08-print0", "notes-gone", "starter", "rm -r 'Project Notes/Depot Visits'", ["- fail sydney visit.md has gone"]),
    (f"{C5}/09-find-tagged-notes", "ok-typed", "starter", TAGGED,
     ["tagged pass", "count pass", "backups pass", "old pass", "folders pass"]),
    (f"{C5}/09-find-tagged-notes", "baks-listed", "starter", "grep -rl '#incident' 'Shared Drive' > tagged.txt", ["tagged fail list only the .md notes"]),
    (f"{C5}/09-find-tagged-notes", "plain-xargs", "starter", "find 'Shared Drive' -name '*.bak' | xargs rm", ["backups fail -print0 and xargs -0"]),
    (f"{C5}/09-find-tagged-notes", "too-much-deleted", "solution", "rm -r 'Shared Drive/Depot Logs'", ["backups fail 2 files that aren't .bak", "tagged pass"]),
    (f"{C5}/09-find-tagged-notes", "aged-copy", "starter", "find . -type f -exec touch -t 202401010000 {} +; sh setup.sh; find 'Shared Drive/Scans' -type f -mtime +30 > old-scans.txt", ["old pass"]),
    (f"{C5}/09-find-tagged-notes", "no-setup", "starter", "find 'Shared Drive/Scans' -type f -mtime +30 > old-scans.txt", ["old fail did you run sh setup.sh"]),
]


CHMOD_OK = "chmod u+x kit/report.sh; chmod go= kit/secrets.env"
OCTAL_OK = "chmod 750 kit/backup.sh; chmod 600 kit/api.key; chmod 640 kit/roster.csv"
FIND_OK = "sh setup.sh; find site -type f -perm -0002 > world-writable.txt"
ENV_OK = "echo 'export DEPOT=sydney' > env.sh; . ./env.sh; sh show-depot.sh > child.txt"
PATH_OK = ("chmod u+x bin/depot-status; export PATH=\"$PWD/bin:$PATH\"; "
           "command -v depot-status > where.txt; depot-status > status.txt")
KIT_OK = (
    "sh setup.sh; chmod u+x,go-w kit/bin/hello; chmod 600 kit/api.env; "
    "find kit -type f -perm -0002 > found.txt; chmod o-w kit/drop/upload.txt; "
    "echo 'export PATH=\"$PWD/kit/bin:$PATH\"' > env.sh; chmod 444 kit/README.txt"
)
# WSL with the working copy on /mnt/c and no metadata option: every file shows
# 777 and chmod changes nothing, so the variant ends with every file 777.
ALL_777 = "find . -type f -exec chmod 777 {} +"
KIT_755 = "chmod 755 kit/bin/hello kit/api.env kit/README.txt kit/drop/upload.txt; "
KIT_GOALS_PASS = ["run pass", "secrets pass", "envsh pass", "byname pass", "fixed pass", "readme pass"]

VARIANTS += [
    (f"{C6}/03-chmod", "ok", "starter", CHMOD_OK, ["- pass"]),
    (f"{C6}/03-chmod", "ok-664", "starter664", "chmod u+x,go-w kit/report.sh; chmod go= kit/secrets.env", ["- pass"]),
    (f"{C6}/03-chmod", "u-plus-x-on-664", "starter664", CHMOD_OK, ["- fail the group or others can change kit/report.sh"]),
    (f"{C6}/03-chmod", "ok-exact", "starter", "chmod u+x,go-x kit/report.sh; chmod u=rw,go= kit/secrets.env", ["- pass"]),
    (f"{C6}/03-chmod", "ok-numbers", "starter", "chmod 744 kit/report.sh; chmod 600 kit/secrets.env", ["- pass"]),
    (f"{C6}/03-chmod", "not-set", "starter", "ls -l kit", ["- fail you can't run kit/report.sh yet", "- fail the group or others can still do something"]),
    (f"{C6}/03-chmod", "plus-x", "starter", "chmod +x kit/report.sh; chmod go= kit/secrets.env", ["- fail +x with nobody in front"]),
    (f"{C6}/03-chmod", "a-plus-x", "starter", "chmod a+x kit/report.sh; chmod go= kit/secrets.env", ["- fail +x with nobody in front"]),
    (f"{C6}/03-chmod", "go-r-on-664", "starter664", "chmod u+x kit/report.sh; chmod go-r kit/secrets.env", ["- fail the group or others can still do something with kit/secrets.env"]),
    (f"{C6}/03-chmod", "secrets-runnable", "starter", "chmod u+x kit/report.sh; chmod 700 kit/secrets.env", ["- fail kit/secrets.env can be run"]),
    (f"{C6}/03-chmod", "drvfs", "starter", ALL_777, ["- fail WSL is ignoring chmod"]),
    # WSL with metadata,umask=022: a starter shows 755 until chmod sets it.
    (f"{C6}/03-chmod", "wsl-755-starters", "starter", "chmod 755 kit/report.sh kit/secrets.env; " + CHMOD_OK,
     ["- fail the group or others can run kit/report.sh too", "- fail kit/secrets.env can be run"]),
    (f"{C6}/04-chmod-octal", "ok", "starter", OCTAL_OK, ["- pass"]),
    (f"{C6}/04-chmod-octal", "ok-664", "starter664", OCTAL_OK, ["- pass"]),
    (f"{C6}/04-chmod-octal", "not-set", "starter", "ls -l kit", ["- fail kit/backup.sh isn't right yet"]),
    (f"{C6}/04-chmod-octal", "others-wrong", "starter", "chmod 755 kit/backup.sh; chmod 600 kit/api.key; chmod 640 kit/roster.csv", ["- fail the others digit is wrong"]),
    (f"{C6}/04-chmod-octal", "two-wrong", "starter", "chmod 570 kit/backup.sh; chmod 600 kit/api.key; chmod 640 kit/roster.csv", ["- fail the owner and group digits are wrong"]),
    (f"{C6}/04-chmod-octal", "drvfs", "starter", ALL_777, ["- fail WSL is ignoring chmod"]),
    (f"{C6}/07-find-by-permission", "ok", "starter", FIND_OK, ["- pass"]),
    (f"{C6}/07-find-by-permission", "ok-664", "starter664", FIND_OK, ["- pass"]),
    (f"{C6}/07-find-by-permission", "ok-dot", "starter", "sh setup.sh; find . -type f -perm -0002 > world-writable.txt", ["- pass"]),
    (f"{C6}/07-find-by-permission", "ok-symbolic", "starter", "sh setup.sh; find site -type f -perm -o+w 2>/dev/null > world-writable.txt", ["- pass"]),
    (f"{C6}/07-find-by-permission", "no-setup", "starter", "find site -type f -perm -0002 > world-writable.txt", ["- fail run sh setup.sh first"]),
    (f"{C6}/07-find-by-permission", "no-minus", "starter", "sh setup.sh; find site -type f -perm 0002 > world-writable.txt", ["- fail put a minus in front"]),
    (f"{C6}/07-find-by-permission", "no-perm", "starter", "sh setup.sh; find site -type f > world-writable.txt", ["- fail lists every file"]),
    (f"{C6}/07-find-by-permission", "drvfs", "starter",
     ALL_777 + "; find site -type f -perm -0002 > world-writable.txt; " + ALL_777, ["- fail WSL is ignoring chmod"]),
    (f"{C6}/10-env-file", "ok", "starter", ENV_OK, ["- pass"]),
    (f"{C6}/10-env-file", "ok-two-lines", "starter", "printf 'DEPOT=sydney\\nexport DEPOT\\n' > env.sh; . ./env.sh; sh show-depot.sh > child.txt", ["- pass"]),
    (f"{C6}/10-env-file", "no-export", "starter", "echo 'DEPOT=sydney' > env.sh; . ./env.sh; sh show-depot.sh > child.txt", ["- fail the child saw nothing: env.sh sets DEPOT but doesn't export it"]),
    (f"{C6}/10-env-file", "ran-with-sh", "starter", "echo 'export DEPOT=sydney' > env.sh; sh env.sh; sh show-depot.sh > child.txt", ["- fail child.txt is empty"]),
    (f"{C6}/10-env-file", "no-env-file", "starter", "sh show-depot.sh > child.txt", ["- fail there's no env.sh"]),
    (f"{C6}/10-env-file", "capital", "starter", "echo 'export DEPOT=Sydney' > env.sh; . ./env.sh; sh show-depot.sh > child.txt", ["- fail all in lower case"]),
    (f"{C6}/11-path", "ok", "starter", PATH_OK, ["- pass"]),
    (f"{C6}/11-path", "ok-664", "starter664", PATH_OK, ["- pass"]),
    (f"{C6}/11-path", "ok-not-exported", "starter", PATH_OK.replace("export PATH", "PATH"), ["- pass"]),
    (f"{C6}/11-path", "relative", "starter", PATH_OK.replace("$PWD/bin", "bin"), ["- fail where.txt doesn't start with /: PATH has a relative folder in it"]),
    (f"{C6}/11-path", "not-executable", "starter", PATH_OK.replace("chmod u+x bin/depot-status; ", ""), ["- fail isn't executable for you yet"]),
    (f"{C6}/11-path", "ran-with-sh", "starter", "chmod u+x bin/depot-status; sh bin/depot-status > status.txt", ["- fail there's no where.txt"]),
    # WSL with metadata,umask=022: the program starts as 755, executable for all.
    (f"{C6}/11-path", "wsl-755-starters", "starter", "chmod 755 bin/depot-status; " + PATH_OK, ["- fail the group or others can run bin/depot-status too"]),
    (f"{C6}/11-path", "ok-755-then-744", "starter", "chmod 755 bin/depot-status; chmod 744 bin/depot-status; " + PATH_OK.replace("chmod u+x bin/depot-status; ", ""), ["- pass"]),
    (f"{C6}/11-path", "plus-x", "starter", PATH_OK.replace("chmod u+x", "chmod +x"), ["- fail the group or others can run bin/depot-status too"]),
    (f"{C6}/11-path", "drvfs", "starter", ALL_777 + "; " + PATH_OK + "; " + ALL_777, ["- fail WSL is ignoring chmod"]),
    (f"{C6}/12-kit-on-path", "ok-typed", "starter", KIT_OK, KIT_GOALS_PASS),
    (f"{C6}/12-kit-on-path", "ok-664", "starter664", KIT_OK, KIT_GOALS_PASS),
    (f"{C6}/12-kit-on-path", "wsl-755-starters", "starter", KIT_755 + KIT_OK,
     ["run fail the group or others can run kit/bin/hello too", "secrets pass", "envsh pass", "byname pass", "fixed pass", "readme pass"]),
    (f"{C6}/12-kit-on-path", "ok-755-then-744", "starter", KIT_755 + KIT_OK + "; chmod 744 kit/bin/hello", KIT_GOALS_PASS),
    (f"{C6}/12-kit-on-path", "relative-path", "solution", "echo 'export PATH=\"kit/bin:$PATH\"' > env.sh", ["envsh fail adds a relative folder"]),
    (f"{C6}/12-kit-on-path", "path-typed-out", "solution", "echo 'export PATH=\"/home/tom/ops/kit/bin:$PATH\"' > env.sh", ["envsh fail hello isn't found", "byname fail hello isn't found"]),
    (f"{C6}/12-kit-on-path", "not-exported", "solution", "echo 'PATH=\"$PWD/kit/bin:$PATH\"' > env.sh", ["envsh pass", "byname pass"]),
    (f"{C6}/12-kit-on-path", "no-env-file", "solution", "rm env.sh", ["envsh fail there's no env.sh", "byname fail there's no env.sh"]),
    (f"{C6}/12-kit-on-path", "not-executable", "solution", "chmod 644 kit/bin/hello", ["run fail isn't executable for you yet", "byname fail", "secrets pass"]),
    (f"{C6}/12-kit-on-path", "group-writable", "starter664", "chmod u+x kit/bin/hello", ["run fail the group or others can change kit/bin/hello"]),
    (f"{C6}/12-kit-on-path", "secrets-open", "solution", "chmod 640 kit/api.env", ["secrets fail kit/api.env should give you read and write"]),
    (f"{C6}/12-kit-on-path", "no-setup", "starter", "find kit -type f -perm -0002 > found.txt", ["fixed fail run sh setup.sh first"]),
    (f"{C6}/12-kit-on-path", "still-open", "starter", "sh setup.sh; find kit -type f -perm -0002 > found.txt", ["fixed fail still world-writable"]),
    (f"{C6}/12-kit-on-path", "drvfs", "starter",
     ALL_777 + "; echo 'export PATH=\"$PWD/kit/bin:$PATH\"' > env.sh; find kit -type f -perm -0002 > found.txt; " + ALL_777,
     ["run fail WSL is ignoring chmod", "secrets fail WSL is ignoring chmod", "fixed fail WSL is ignoring chmod", "envsh pass", "byname pass"]),
    (f"{C6}/12-kit-on-path", "no-stretch", "solution", "chmod 644 kit/README.txt", ["readme fail", "run pass", "secrets pass", "fixed pass"]),
]


# Chapter 7: each variant writes the learner's script with a here-document
# (sc below), the way the editor would save it; the check then runs it.
C7 = "07-shell-scripts"
SB = "#!/usr/bin/env bash"


def sc(name, *lines):
    """Commands that save NAME holding LINES, as the editor would."""
    return f"cat > '{name}' <<'SCRIPT'\n" + "".join(l + "\n" for l in lines) + "SCRIPT"


def edit(lines, name, *edits):
    """LINES with (old, new) line swaps (new None drops the line), saved as NAME."""
    lines = list(lines)
    for old, new in edits:
        i = lines.index(old)
        if new is None:
            del lines[i]
        else:
            lines[i] = new
    return sc(name, *lines)


BACKUP = [
    SB,
    "set -euo pipefail",
    'if [ "$#" = 0 ] || [ ! -d "$1" ]; then',
    '    echo "backup.sh: give the name of a folder to back up" >&2',
    "    exit 1",
    "fi",
    "today=$(date +%Y-%m-%d)",
    'archive="backups/backup-$today.tar.gz"',
    'tar -czf "$archive" "$1"',
    'echo "$archive"',
    'echo "$today $1" >> backups/backup.log',
]


def backup(*edits):
    return edit(BACKUP, "backup.sh", *edits)


ALL_BACKUP = ["made pass", "holds pass", "space pass", "refused pass", "log pass", "strict pass"]

VARIANTS += [
    # first-script
    (f"{C7}/02-first-script", "ok", "starter", sc("hello.sh", SB, "echo 'Larkspur ops kit'", "echo 'Ready.'"), ["- pass"]),
    (f"{C7}/02-first-script", "ok-bin-bash", "starter", sc("hello.sh", "#!/bin/bash", 'echo "Larkspur ops kit"', 'echo "Ready."'), ["- pass"]),
    (f"{C7}/02-first-script", "ok-sh-printf", "starter", sc("hello.sh", "#!/bin/sh", "printf '%s\\n' 'Larkspur ops kit' 'Ready.'"), ["- pass"]),
    (f"{C7}/02-first-script", "no-shebang", "starter", sc("hello.sh", "echo 'Larkspur ops kit'", "echo 'Ready.'"), ["- fail line 1 of hello.sh should be the shebang"]),
    (f"{C7}/02-first-script", "blank-first", "starter", sc("hello.sh", "", SB, "echo 'Larkspur ops kit'", "echo 'Ready.'"), ["- fail the shebang must be line 1"]),
    (f"{C7}/02-first-script", "comments-kept", "starter",
     sc("hello.sh", "# hello.sh: the ops kit's greeting.", SB, "echo 'Larkspur ops kit'", "echo 'Ready.'"), ["- fail the shebang must be line 1"]),
    (f"{C7}/02-first-script", "python-shebang", "starter", sc("hello.sh", "#!/usr/bin/env python3", "echo 'Larkspur ops kit'", "echo 'Ready.'"), ["- fail should name bash"]),
    (f"{C7}/02-first-script", "no-full-stop", "starter", sc("hello.sh", SB, "echo 'Larkspur ops kit'", "echo 'Ready'"), ["- fail with its full stop"]),
    (f"{C7}/02-first-script", "one-line", "starter", sc("hello.sh", SB, "echo 'Larkspur ops kit Ready.'"), ["- fail exactly two lines"]),
    (f"{C7}/02-first-script", "typo", "starter", sc("hello.sh", SB, "echo 'Larkspur ops kit'", "ehco 'Ready.'"), ["- fail bash reported an error"]),
    (f"{C7}/02-first-script", "crlf", "starter", "printf '#!/usr/bin/env bash\\r\\necho Larkspur ops kit\\r\\necho Ready.\\r\\n' > hello.sh", ["- fail Windows line endings"]),
    # script-variables
    (f"{C7}/03-script-variables", "ok", "starter", sc("report.sh", SB, "depot=Sydney", 'echo "Depot: $depot"'), ["- pass"]),
    (f"{C7}/03-script-variables", "ok-braces", "starter", sc("report.sh", SB, 'depot="Sydney"', 'echo "Depot: ${depot}"'), ["- pass"]),
    (f"{C7}/03-script-variables", "ok-export", "starter", sc("report.sh", SB, "export depot=Sydney", 'printf "%s\\n" "Depot: $depot"'), ["- pass"]),
    (f"{C7}/03-script-variables", "spaces-round-equals", "starter", sc("report.sh", SB, "depot = Sydney", 'echo "Depot: $depot"'), ["- fail a space round = makes bash run depot as a command"]),
    (f"{C7}/03-script-variables", "single-quotes", "starter", sc("report.sh", SB, "depot=Sydney", "echo 'Depot: $depot'"), ["- fail single quotes keep it"]),
    (f"{C7}/03-script-variables", "typed", "starter", sc("report.sh", SB, "depot=Sydney", "echo 'Depot: Sydney'"), ["- fail still prints Sydney"]),
    (f"{C7}/03-script-variables", "capital", "starter", sc("report.sh", SB, "Depot=Sydney", 'echo "Depot: $Depot"'), ["- fail called depot, in lower case"]),
    (f"{C7}/03-script-variables", "no-dollar", "starter", sc("report.sh", SB, "depot=Sydney", 'echo "Depot: depot"'), ["- fail exactly Depot: Sydney"]),
    # command-substitution
    (f"{C7}/04-command-substitution", "ok", "starter", sc("count.sh", SB, "lines=$(wc -l < orders.txt)", 'echo "orders.txt has $lines lines"'), ["- pass"]),
    (f"{C7}/04-command-substitution", "ok-cat-pipe", "starter", sc("count.sh", SB, "n=$(cat orders.txt | wc -l)", 'echo "orders.txt has $n lines"'), ["- pass"]),
    (f"{C7}/04-command-substitution", "ok-padded", "starter", sc("count.sh", SB, "n=$(wc -l < orders.txt)", 'echo "orders.txt has       $n lines"'), ["- pass"]),
    (f"{C7}/04-command-substitution", "typed", "starter", sc("count.sh", SB, 'echo "orders.txt has 12 lines"'), ["- fail still says 12"]),
    (f"{C7}/04-command-substitution", "no-redirect", "starter", sc("count.sh", SB, "lines=$(wc -l orders.txt)", 'echo "orders.txt has $lines lines"'), ["- fail the file's name as well as the number"]),
    (f"{C7}/04-command-substitution", "wording", "starter", sc("count.sh", SB, "lines=$(wc -l < orders.txt)", 'echo "$lines orders"'), ["- fail should print one line: orders.txt has N lines"]),
    # script-arguments
    (f"{C7}/05-script-arguments", "ok", "starter", sc("greet.sh", SB, 'echo "Hello $1, from $2 ($# arguments)"'), ["- pass"]),
    (f"{C7}/05-script-arguments", "ok-braces", "starter", sc("greet.sh", SB, 'name="$1"', 'echo "Hello ${name}, from ${2} (${#} arguments)"'), ["- pass"]),
    (f"{C7}/05-script-arguments", "typed-count", "starter", sc("greet.sh", SB, 'echo "Hello $1, from $2 (2 arguments)"'), ["- fail print $# instead of typing the number"]),
    (f"{C7}/05-script-arguments", "typed-names", "starter", sc("greet.sh", SB, 'echo "Hello Tom, from Sydney ($# arguments)"'), ["- fail still prints Tom or Sydney"]),
    (f"{C7}/05-script-arguments", "swapped", "starter", sc("greet.sh", SB, 'echo "Hello $2, from $1 ($# arguments)"'), ["- fail the wrong way round"]),
    (f"{C7}/05-script-arguments", "no-comma", "starter", sc("greet.sh", SB, 'echo "Hello $1 from $2 ($# arguments)"'), ["- fail with its comma and brackets"]),
    # if-and-test
    (f"{C7}/07-if-and-test", "ok", "starter",
     sc("check-file.sh", SB, 'if [ -f "$1" ]; then', '    echo "found $1"', "else", '    echo "missing $1"', "fi"), ["- pass"]),
    (f"{C7}/07-if-and-test", "ok-not", "starter",
     sc("check-file.sh", SB, 'if [ ! -f "$1" ]; then echo "missing $1"; else echo "found $1"; fi'), ["- pass"]),
    (f"{C7}/07-if-and-test", "always-found", "starter", sc("check-file.sh", SB, 'echo "found $1"'), ["- fail nothere.txt isn't in the work folder, but check-file.sh says found"]),
    (f"{C7}/07-if-and-test", "dash-d", "starter",
     sc("check-file.sh", SB, 'if [ -d "$1" ]; then', '    echo "found $1"', "else", '    echo "missing $1"', "fi"), ["- fail -d tests for a folder"]),
    (f"{C7}/07-if-and-test", "unquoted", "starter",
     sc("check-file.sh", SB, "if [ -f $1 ]; then", '    echo "found $1"', "else", '    echo "missing $1"', "fi"), ["- fail whose name has a space, the test broke"]),
    (f"{C7}/07-if-and-test", "no-spaces", "starter",
     sc("check-file.sh", SB, 'if [-f "$1"]; then', '    echo "found $1"', "else", '    echo "missing $1"', "fi"), ["- fail need a space on each side"]),
    (f"{C7}/07-if-and-test", "names-typed", "starter",
     sc("check-file.sh", SB, "if [ \"$1\" = manifest.txt ] || [ \"$1\" = 'Q3 report.txt' ]; then", '    echo "found $1"', "else", '    echo "missing $1"', "fi"),
     ["- fail run-sheet.csv is in the work folder, but check-file.sh says missing"]),
    (f"{C7}/07-if-and-test", "name-compare", "starter",
     sc("check-file.sh", SB, 'if [ "$1" = nothere.txt ]; then', '    echo "missing $1"', "else", '    echo "found $1"', "fi"),
     ["- fail manifest.txt isn't in the work folder, but check-file.sh says found"]),
    (f"{C7}/07-if-and-test", "missing-bracket-space", "starter",
     sc("check-file.sh", SB, 'if [ -f "$1"]; then', '    echo "found $1"', "else", '    echo "missing $1"', "fi"), ["- fail need a space on each side"]),
    # for-loops
    (f"{C7}/09-for-loops", "ok", "starter",
     sc("sizes.sh", SB, "for f in logs/*.log; do", '    n=$(wc -l < "$f")', '    echo "$f: $n lines"', "done"), ["- pass"]),
    (f"{C7}/09-for-loops", "ok-bare-name", "starter",
     sc("sizes.sh", SB, "for f in logs/*.log; do", '    echo "${f#logs/}: $(wc -l < "$f") lines"', "done"), ["- pass"]),
    (f"{C7}/09-for-loops", "ok-padded", "starter",
     sc("sizes.sh", SB, "for f in logs/*.log; do", '    n=$(wc -l < "$f")', '    echo "$f:       $n lines"', "done"), ["- pass"]),
    (f"{C7}/09-for-loops", "typed", "starter",
     sc("sizes.sh", SB, "echo 'logs/brisbane.log: 4 lines'", "echo 'logs/melbourne.log: 7 lines'", "echo 'logs/sydney.log: 11 lines'"), ["- fail printed the same three lines"]),
    (f"{C7}/09-for-loops", "unquoted", "starter",
     sc("sizes.sh", SB, "for f in logs/*.log; do", "    n=$(wc -l < $f)", '    echo "$f: $n lines"', "done"), ["- fail a log whose name has a space broke the loop"]),
    (f"{C7}/09-for-loops", "ls-split", "starter",
     sc("sizes.sh", SB, "for f in $(ls logs/*.log); do", '    n=$(wc -l < "$f")', '    echo "$f: $n lines"', "done"), ["- fail a log whose name has a space broke the loop"]),
    (f"{C7}/09-for-loops", "all-files", "starter",
     sc("sizes.sh", SB, "for f in logs/*; do", '    n=$(wc -l < "$f")', '    echo "$f: $n lines"', "done"), ["- fail counted README.txt too"]),
    (f"{C7}/09-for-loops", "wc-with-name", "starter",
     sc("sizes.sh", SB, "for f in logs/*.log; do", '    wc -l "$f"', "done"), ["- fail the number comes before the name"]),
    # strict-mode
    (f"{C7}/10-strict-mode", "ok", "solution", ":", ["- pass"]),
    (f"{C7}/10-strict-mode", "ok-guard", "starter",
     sc("nightly.sh", SB, "input=scans/tonight.txt", '[ -f "$input" ] || exit 1', 'count=$(cat "$input" | wc -l)',
        'echo "scans: $count" > summary.txt', "echo done"), ["- pass"]),
    (f"{C7}/10-strict-mode", "e-only", "starter",
     sc("nightly.sh", SB, "set -e", "input=scans/tonight.txt", 'count=$(cat "$input" | wc -l)',
        'echo "scans: $count" > summary.txt', "echo done"), ["- fail set -e alone doesn't see"]),
    (f"{C7}/10-strict-mode", "pipefail-only", "starter",
     sc("nightly.sh", SB, "set -o pipefail", "input=scans/tonight.txt", 'count=$(cat "$input" | wc -l)',
        'echo "scans: $count" > summary.txt', "echo done"), ["- fail with -e as well as -o pipefail"]),
    (f"{C7}/10-strict-mode", "too-late", "starter",
     sc("nightly.sh", SB, "input=scans/tonight.txt", 'count=$(cat "$input" | wc -l)',
        'echo "scans: $count" > summary.txt', "set -euo pipefail", "echo done"), ["- fail straight after the shebang"]),
    (f"{C7}/10-strict-mode", "exit-1", "starter",
     sc("nightly.sh", SB, "set -euo pipefail", "input=scans/tonight.txt", 'count=$(cat "$input" | wc -l)',
        'echo "scans: $count" > summary.txt', "echo done", "exit 1"), ["- fail should work as before and exit with 0"]),
    (f"{C7}/10-strict-mode", "typed-summary", "starter",
     sc("nightly.sh", SB, "set -euo pipefail", "input=scans/tonight.txt", 'cat "$input" > /dev/null',
        'echo "scans: 9" > summary.txt', "echo done"), ["- fail should hold its new count"]),
    # tar
    (f"{C7}/11-tar", "ok", "starter", "tar -czf orders.tar.gz orders", ["- pass"]),
    (f"{C7}/11-tar", "ok-slash", "starter", "tar -czf orders.tar.gz orders/", ["- pass"]),
    (f"{C7}/11-tar", "ok-glob", "starter", "tar -czf orders.tar.gz orders/*", ["- pass"]),
    (f"{C7}/11-tar", "ok-verbose", "starter", "tar -czvf orders.tar.gz orders; tar -tzf orders.tar.gz", ["- pass"]),
    (f"{C7}/11-tar", "f-first", "starter", "tar -cfz orders.tar.gz orders", ["- fail an archive called z"]),
    (f"{C7}/11-tar", "no-z", "starter", "tar -cf orders.tar.gz orders", ["- fail isn't compressed"]),
    (f"{C7}/11-tar", "touched", "starter", "touch orders.tar.gz", ["- fail isn't compressed"]),
    (f"{C7}/11-tar", "from-inside", "starter", "cd orders && tar -czf ../orders.tar.gz .", ["- fail without orders/ in front"]),
    (f"{C7}/11-tar", "one-file", "starter", "tar -czf orders.tar.gz orders/order-1041.txt", ["- fail the three files of orders"]),
    (f"{C7}/11-tar", "capital", "starter", "tar -czf Orders.tar.gz orders", ["- fail all in lower case"]),
    # dated-backup
    (f"{C7}/12-dated-backup", "ok-all", "starter", backup(), ALL_BACKUP),
    (f"{C7}/12-dated-backup", "ok-strict-split", "starter", backup(("set -euo pipefail", "set -eu\nset -o pipefail")), ALL_BACKUP),
    (f"{C7}/12-dated-backup", "ok-after-run", "starter", backup() + "\nbash backup.sh orders; bash backup.sh 'Q3 orders'; bash backup.sh orders", ALL_BACKUP),
    (f"{C7}/12-dated-backup", "typed-date", "starter",
     backup(("today=$(date +%Y-%m-%d)", "today=2026-11-04")),
     ["made fail instead of typing it", "holds fail instead of typing it", "log fail instead of typing it", "refused pass", "strict pass"]),
    (f"{C7}/12-dated-backup", "typed-old-date", "starter",
     backup(("today=$(date +%Y-%m-%d)", "today=2026-10-31")),
     ["made fail (the check sets it)", "holds fail instead of typing it", "log fail (the check sets it)", "refused pass"]),
    (f"{C7}/12-dated-backup", "full-path-date", "starter",
     backup(("today=$(date +%Y-%m-%d)", "today=$(/bin/date +%Y-%m-%d)")),
     ["made fail call date by name", "log fail call date by name", "refused pass"]),
    (f"{C7}/12-dated-backup", "unquoted", "starter",
     backup(('if [ "$#" = 0 ] || [ ! -d "$1" ]; then', 'if [ "$#" = 0 ] || [ ! -d $1 ]; then'), ('tar -czf "$archive" "$1"', 'tar -czf "$archive" $1')),
     ["space fail double quotes", "made pass", "holds pass", "refused pass", "log fail double quotes"]),
    (f"{C7}/12-dated-backup", "no-guard", "starter",
     backup(('if [ "$#" = 0 ] || [ ! -d "$1" ]; then', None), ('    echo "backup.sh: give the name of a folder to back up" >&2', None),
            ("    exit 1", None), ("fi", None)),
     ["refused fail bash backup.sh nothere", "made pass", "log pass"]),
    (f"{C7}/12-dated-backup", "message-on-stdout", "starter",
     backup(('    echo "backup.sh: give the name of a folder to back up" >&2', '    echo "backup.sh: give the name of a folder to back up"')),
     ["refused fail should print a message on standard error", "made pass"]),
    (f"{C7}/12-dated-backup", "exit-0", "starter",
     backup(("    exit 1", "    exit 0")), ["refused fail should fail: exit 1", "made pass"]),
    (f"{C7}/12-dated-backup", "log-overwrite", "starter",
     backup(('echo "$today $1" >> backups/backup.log', 'echo "$today $1" > backups/backup.log')), ["log fail add each line with >>", "made pass"]),
    (f"{C7}/12-dated-backup", "no-print", "starter",
     backup(('echo "$archive"', None)), ["made fail didn't print its path", "holds pass", "log pass"]),
    (f"{C7}/12-dated-backup", "outside-backups", "starter",
     backup(('archive="backups/backup-$today.tar.gz"', 'archive="backup-$today.tar.gz"')), ["made fail should be in the backups folder", "log pass"]),
    (f"{C7}/12-dated-backup", "archive-dot", "starter",
     backup(('tar -czf "$archive" "$1"', 'tar -czf "$archive" --exclude=backups .')), ["holds fail the three files of orders", "made pass"]),
    (f"{C7}/12-dated-backup", "fixed-date", "starter",
     backup(("today=$(date +%Y-%m-%d)", "today=2031-02-14")),
     ["made fail on another day", "holds pass", "log pass", "refused pass"]),
    (f"{C7}/12-dated-backup", "log-hardcoded", "starter",
     backup(('echo "$today $1" >> backups/backup.log', 'echo "$today orders" >> backups/backup.log')),
     ["log fail use the folder the script was given", "made pass", "space pass"]),
    (f"{C7}/12-dated-backup", "no-strict", "starter",
     backup(("set -euo pipefail", None)), ["strict fail", "made pass", "holds pass", "space pass", "refused pass", "log pass"]),
]


C8 = "08-text-power-tools"

REPORT = [
    SB,
    "set -euo pipefail",
    'file="$1"',
    "rows=$(awk -F, 'NR > 1 { print $1 }' \"$file\" | wc -l)",
    'echo "Shipments: $rows"',
    "tr 'A-Z ' 'a-z-' < \"$file\" | awk -F, 'NR > 1 { total[$3] += $5 } END { for (c in total) print c, total[c] }' | sort",
    "top=$(awk -F, 'NR > 1 { print $4, $1 }' \"$file\" | sort -rn | head -n 1)",
    "kg=$(echo \"$top\" | awk '{ print $1 }')",
    "id=$(echo \"$top\" | awk '{ print $2 }')",
    'echo "Heaviest: $id ($kg kg)"',
    "over=$(awk -F, 'NR > 1 && $5 > 50000 { print $1 }' \"$file\" | wc -l)",
    "echo 'Over $500:' \"$over\"",
    "tr 'A-Z ' 'a-z-' < \"$file\" | awk -F, 'NR > 1 { total[$3] += $5; n[$3]++ } END { for (c in total) printf \"AVG %s %.2f\\n\", c, total[c] / n[c] / 100 }' | sort",
]


def report(*edits):
    return edit(REPORT, "report.sh", *edits)


R_CATS = REPORT[5]
R_TOP = REPORT[6]
R_OVER = REPORT[10]
R_AVG = REPORT[12]
ALL_REPORT = ["counted pass", "cleaned pass", "totals pass", "heaviest pass", "over pass", "average pass"]
TYPED_REPORT = sc("report.sh", SB,
                  "echo 'Shipments: 60'", "echo 'cold-chain 1234500'", "echo 'general 845210'",
                  "echo 'hazardous 120400'", "echo 'Heaviest: S-0042 (812 kg)'", "echo 'Over $500: 9'",
                  "echo 'AVG cold-chain 411.50'", "echo 'AVG general 384.19'", "echo 'AVG hazardous 150.50'")
NAMED = ("for c in cold-chain general hazardous; do "
         "t=$(tr 'A-Z ' 'a-z-' < \"$file\" | awk -F, -v c=\"$c\" '$3 == c { t += $5 } END { print t }'); "
         'echo "$c $t"; done')

VARIANTS += [
    # grep-anchors
    (f"{C8}/01-grep-anchors", "ok", "starter", "grep -v '^#' config/sshd_config | grep -v '^$' > active.txt", ["- pass"]),
    (f"{C8}/01-grep-anchors", "ok-two-e", "starter", "grep -v -e '^#' -e '^$' config/sshd_config > active.txt", ["- pass"]),
    (f"{C8}/01-grep-anchors", "ok-capital-first", "starter", "grep '^[A-Z]' config/sshd_config > active.txt", ["- pass"]),
    (f"{C8}/01-grep-anchors", "unanchored", "starter", "grep -v '#' config/sshd_config | grep -v '^$' > active.txt", ["- fail missing the SetEnv line"]),
    (f"{C8}/01-grep-anchors", "unanchored-only", "starter", "grep -v '#' config/sshd_config > active.txt", ["- fail missing the SetEnv line"]),
    (f"{C8}/01-grep-anchors", "blanks-left", "starter", "grep -v '^#' config/sshd_config > active.txt", ["- fail still has blank lines"]),
    (f"{C8}/01-grep-anchors", "comments-left", "starter", "grep -v '^$' config/sshd_config > active.txt", ["- fail still has comment lines"]),
    (f"{C8}/01-grep-anchors", "no-v", "starter", "grep '^#' config/sshd_config > active.txt", ["- fail only the comment lines"]),
    # tr
    (f"{C8}/02-tr", "ok", "starter", "tr -d '\\r' < users-export.txt | tr 'A-Z' 'a-z' > users.txt", ["- pass"]),
    (f"{C8}/02-tr", "ok-classes", "starter", "tr -d '\\r' < users-export.txt | tr '[:upper:]' '[:lower:]' > users.txt", ["- pass"]),
    (f"{C8}/02-tr", "ok-cat-pipe", "starter", "cat users-export.txt | tr 'A-Z' 'a-z' | tr -d '\\r' > users.txt", ["- pass"]),
    (f"{C8}/02-tr", "cr-left", "starter", "tr 'A-Z' 'a-z' < users-export.txt > users.txt", ["- fail still has Windows line endings"]),
    (f"{C8}/02-tr", "caps-left", "starter", "tr -d '\\r' < users-export.txt > users.txt", ["- fail still have capitals"]),
    (f"{C8}/02-tr", "upper", "starter", "tr -d '\\r' < users-export.txt | tr 'a-z' 'A-Z' > users.txt", ["- fail all in capitals"]),
    (f"{C8}/02-tr", "file-arg", "starter", "tr 'A-Z' 'a-z' users-export.txt > users.txt", ["- fail tr takes no file name"]),
    (f"{C8}/02-tr", "newlines-deleted", "starter", "tr -d '\\r\\n' < users-export.txt | tr 'A-Z' 'a-z' > users.txt", ["- fail run together"]),
    # sed-substitute
    (f"{C8}/04-sed-substitute", "ok", "starter", "sed 's#http://#https://#g' links.txt > links-secure.txt", ["- pass"]),
    (f"{C8}/04-sed-substitute", "ok-escaped", "starter", "sed 's/http:\\/\\//https:\\/\\//g' links.txt > links-secure.txt", ["- pass"]),
    (f"{C8}/04-sed-substitute", "ok-colon", "starter", "sed 's|http:|https:|g' links.txt > links-secure.txt", ["- pass"]),
    (f"{C8}/04-sed-substitute", "httpss", "starter", "sed 's/http/https/g' links.txt > links-secure.txt", ["- fail became httpss"]),
    (f"{C8}/04-sed-substitute", "no-g", "starter", "sed 's#http://#https://#' links.txt > links-secure.txt", ["- fail add g"]),
    (f"{C8}/04-sed-substitute", "copied", "starter", "cp links.txt links-secure.txt", ["- fail the same as links.txt"]),
    (f"{C8}/04-sed-substitute", "overwrote", "starter", "sed 's#http://#https://#g' links.txt > links.txt", ["- fail links.txt has changed"]),
    # sed-whole-line
    (f"{C8}/05-sed-whole-line", "ok", "starter",
     "sed -e 's/^PermitRootLogin .*/PermitRootLogin no/' -e 's/^PasswordAuthentication .*/PasswordAuthentication no/' config/sshd_config > sshd_config.hardened",
     ["- pass"]),
    (f"{C8}/05-sed-whole-line", "ok-semicolon", "starter",
     "sed 's/^PermitRootLogin .*/PermitRootLogin no/; s/^PasswordAuthentication .*/PasswordAuthentication no/' config/sshd_config > sshd_config.hardened",
     ["- pass"]),
    (f"{C8}/05-sed-whole-line", "unanchored", "starter",
     "sed -e 's/PermitRootLogin .*/PermitRootLogin no/' -e 's/PasswordAuthentication .*/PasswordAuthentication no/' config/sshd_config > sshd_config.hardened",
     ["- fail changed too"]),
    (f"{C8}/05-sed-whole-line", "one-only", "starter",
     "sed 's/^PermitRootLogin .*/PermitRootLogin no/' config/sshd_config > sshd_config.hardened", ["- fail only one of the two"]),
    (f"{C8}/05-sed-whole-line", "yes-to-no", "starter", "sed 's/yes/no/' config/sshd_config > sshd_config.hardened", ["- fail other settings changed"]),
    (f"{C8}/05-sed-whole-line", "in-config", "starter",
     "sed -e 's/^PermitRootLogin .*/PermitRootLogin no/' -e 's/^PasswordAuthentication .*/PasswordAuthentication no/' config/sshd_config > config/sshd_config.hardened",
     ["- fail in the config folder"]),
    (f"{C8}/05-sed-whole-line", "overwrote", "starter",
     "sed 's/^PermitRootLogin .*/PermitRootLogin no/' config/sshd_config > config/sshd_config", ["- fail config/sshd_config has changed"]),
    # awk-fields
    (f"{C8}/07-awk-fields", "ok", "starter", "grep 'Failed password' logs/auth.log | awk '{ print $(NF-3) }' > attackers.txt", ["- pass"]),
    (f"{C8}/07-awk-fields", "ok-awk-pattern", "starter", "awk '/Failed password/ { print $(NF-3) }' logs/auth.log > attackers.txt", ["- pass"]),
    (f"{C8}/07-awk-fields", "field-9", "starter", "grep 'Failed password' logs/auth.log | awk '{ print $9 }' > attackers.txt", ["- fail aren't addresses"]),
    (f"{C8}/07-awk-fields", "no-brackets", "starter", "grep 'Failed password' logs/auth.log | awk '{ print $NF-3 }' > attackers.txt", ["- fail Put the sum in brackets"]),
    (f"{C8}/07-awk-fields", "all-lines", "starter", "awk '{ print $(NF-3) }' logs/auth.log > attackers.txt", ["- fail keep only the Failed password lines"]),
    (f"{C8}/07-awk-fields", "sorted", "starter", "grep 'Failed password' logs/auth.log | awk '{ print $(NF-3) }' | sort -u > attackers.txt", ["- fail don't sort"]),
    # awk-filter
    (f"{C8}/08-awk-filter", "ok", "starter", "awk -F, 'NR > 1 && $2 > 5 { print $1, $3 }' readings.csv > warm.txt", ["- pass"]),
    (f"{C8}/08-awk-filter", "ok-joined", "starter", "awk -F, 'NR > 1 && $2 > 5 { print $1 \"  \" $3 }' readings.csv > warm.txt", ["- pass"]),
    (f"{C8}/08-awk-filter", "at-least", "starter", "awk -F, 'NR > 1 && $2 >= 5 { print $1, $3 }' readings.csv > warm.txt", ["- fail exactly 5 degrees"]),
    (f"{C8}/08-awk-filter", "header", "starter", "awk -F, '$2 > 5 { print $1, $3 }' readings.csv > warm.txt", ["- fail skip it with NR > 1"]),
    (f"{C8}/08-awk-filter", "no-F", "starter", "awk 'NR > 1 && $2 > 5 { print $1, $3 }' readings.csv > warm.txt", ["- fail Give it -F,"]),
    (f"{C8}/08-awk-filter", "whole-lines", "starter", "awk -F, 'NR > 1 && $2 > 5' readings.csv > warm.txt", ["- fail holds whole lines"]),
    (f"{C8}/08-awk-filter", "swapped", "starter", "awk -F, 'NR > 1 && $2 > 5 { print $3, $1 }' readings.csv > warm.txt", ["- fail the room first"]),
    # awk-sums
    (f"{C8}/09-awk-sums", "ok", "starter", "awk '{ n[$1]++ } END { for (k in n) print k, n[k] }' failed-pairs.txt > per-ip.txt", ["- pass"]),
    (f"{C8}/09-awk-sums", "ok-sorted", "starter", "awk '{ n[$1]++ } END { for (k in n) print k, n[k] }' failed-pairs.txt | sort > per-ip.txt", ["- pass"]),
    (f"{C8}/09-awk-sums", "ok-uniq-c", "starter", "cut -d ' ' -f 1 failed-pairs.txt | sort | uniq -c > per-ip.txt", ["- pass"]),
    (f"{C8}/09-awk-sums", "per-user", "starter", "awk '{ n[$2]++ } END { for (k in n) print k, n[k] }' failed-pairs.txt > per-ip.txt", ["- fail counts the usernames"]),
    (f"{C8}/09-awk-sums", "no-end", "starter", "awk '{ n[$1]++; print $1, n[$1] }' failed-pairs.txt > per-ip.txt", ["- fail more than one line"]),
    (f"{C8}/09-awk-sums", "one-total", "starter", "awk '{ n++ } END { print n }' failed-pairs.txt > per-ip.txt", ["- fail not one total"]),
    # csv-summary
    (f"{C8}/11-csv-summary", "ok-all", "starter", report(), ALL_REPORT),
    (f"{C8}/11-csv-summary", "ok-tail-padded", "starter",
     report(("rows=$(awk -F, 'NR > 1 { print $1 }' \"$file\" | wc -l)", "rows=$(tail -n +2 \"$file\" | wc -l)"),
            ('echo "Shipments: $rows"', 'echo "Shipments:     $rows"'),
            ("echo 'Over $500:' \"$over\"", 'echo "Over \\$500: $over"')), ALL_REPORT),
    (f"{C8}/11-csv-summary", "ok-after-run", "starter", report() + "\nbash report.sh shipments.csv > out.txt", ALL_REPORT),
    (f"{C8}/11-csv-summary", "no-stretch", "starter", report((R_AVG, None)),
     ["average fail no AVG lines", "counted pass", "cleaned pass", "totals pass", "heaviest pass", "over pass"]),
    (f"{C8}/11-csv-summary", "typed", "starter", TYPED_REPORT,
     ["counted fail still prints this month's", "cleaned fail still prints this month's", "totals fail still prints this month's",
      "heaviest fail still prints this month's", "over fail still prints this month's", "average fail still prints this month's"]),
    (f"{C8}/11-csv-summary", "ignores-argument", "starter", report(('file="$1"', "file=shipments.csv")),
     ["counted fail still prints this month's", "totals fail still prints this month's", "heaviest fail still prints this month's",
      "over fail still prints this month's"]),
    (f"{C8}/11-csv-summary", "header-counted", "starter",
     report(("rows=$(awk -F, 'NR > 1 { print $1 }' \"$file\" | wc -l)", "rows=$(wc -l < \"$file\")")),
     ["counted fail includes the header", "totals pass", "over pass"]),
    (f"{C8}/11-csv-summary", "not-cleaned", "starter",
     report((R_CATS, "awk -F, 'NR > 1 { total[$3] += $5 } END { for (c in total) print c, total[c] }' \"$file\" | sort")),
     ["cleaned fail still has capitals", "totals fail still has capitals", "counted pass", "heaviest pass"]),
    (f"{C8}/11-csv-summary", "no-hyphens", "starter", report((R_CATS, R_CATS.replace("'A-Z ' 'a-z-'", "'A-Z' 'a-z'"))),
     ["cleaned fail still has a space", "totals fail still has a space", "counted pass"]),
    (f"{C8}/11-csv-summary", "reverse-order", "starter", report((R_CATS, R_CATS[:-len("sort")] + "sort -r")),
     ["totals fail not in name order", "cleaned pass", "counted pass"]),
    (f"{C8}/11-csv-summary", "named-categories", "starter", report((R_CATS, NAMED)),
     ["cleaned fail not by naming this month's categories", "totals fail with another month's file", "counted pass", "heaviest pass"]),
    (f"{C8}/11-csv-summary", "text-sort", "starter", report((R_TOP, R_TOP.replace("sort -rn", "sort -r"))),
     ["heaviest fail sorted as text", "counted pass", "over pass"]),
    (f"{C8}/11-csv-summary", "at-least-50000", "starter", report((R_OVER, R_OVER.replace("$5 > 50000", "$5 >= 50000"))),
     ["over fail exactly 50000", "heaviest pass"]),
    (f"{C8}/11-csv-summary", "header-not-skipped", "starter", report((R_OVER, R_OVER.replace("'NR > 1 && $5 > 50000", "'$5 > 50000"))),
     ["over fail includes the header line", "counted pass", "heaviest pass"]),
    (f"{C8}/11-csv-summary", "header-in-totals", "starter", report((R_CATS, R_CATS.replace("'NR > 1 { total", "'{ total"))),
     ["totals fail skip the header with NR > 1", "cleaned fail skip the header with NR > 1", "counted pass"]),
    (f"{C8}/11-csv-summary", "dollar-in-double-quotes", "starter", report(("echo 'Over $500:' \"$over\"", 'echo "Over $500: $over"')),
     ["over fail in double quotes", "counted pass"]),
    (f"{C8}/11-csv-summary", "dollar-no-strict", "starter",
     report(("set -euo pipefail", None), ("echo 'Over $500:' \"$over\"", 'echo "Over $500: $over"')),
     ["over fail the line reads Over 00:", "counted pass"]),
    (f"{C8}/11-csv-summary", "crash", "starter", report(('file="$1"', 'file="$1"\nawk -F, {')),
     ["counted fail bash reported an error", "over fail bash reported an error"]),
]


# The Regex course's grep and sed lessons. The variants run with this
# computer's tools (GNU here); "a Mac" rows record what macOS's BSD tools leave
# behind when they refuse an option, since the commands themselves would pass here.
R4 = "regex/04-regex-in-real-tools"
DATES = "[0-9]{4}-[0-9]{2}-[0-9]{2}"
ISO = r"s#([0-9]{2})/([0-9]{2})/([0-9]{4})#\3-\2-\1#g"
VARIANTS += [
    (f"{R4}/02-grep-extended", "ok", "starter", f"grep -oE '{DATES}' logs/app.log > dates.txt", ["- pass"]),
    (f"{R4}/02-grep-extended", "ok-posix-class", "starter",
     "grep -oE '[[:digit:]]{4}-[[:digit:]]{2}-[[:digit:]]{2}' logs/app.log > dates.txt", ["- pass"]),
    (f"{R4}/02-grep-extended", "ok-ignore-case", "starter", f"grep -oiE '{DATES}' logs/app.log > dates.txt", ["- pass"]),
    (f"{R4}/02-grep-extended", "ok-in-logs", "starter", f"cd logs && grep -oE '{DATES}' app.log > ../dates.txt", ["- pass"]),
    (f"{R4}/02-grep-extended", "ok-basic-intervals", "starter",
     r"grep -o '[0-9]\{4\}-[0-9]\{2\}-[0-9]\{2\}' logs/app.log > dates.txt", ["- pass"]),
    (f"{R4}/02-grep-extended", "ok-looser-counts", "starter",
     "grep -oE '[0-9]{4}-[0-9]{1,2}-[0-9]{1,2}' logs/app.log > dates.txt", ["- pass"]),
    # Right on Linux, and the check can't see the command; a Mac refuses -P (next row).
    (f"{R4}/02-grep-extended", "ok-p-on-gnu", "starter", r"grep -oP '\d{4}-\d{2}-\d{2}' logs/app.log > dates.txt", ["- pass"]),
    (f"{R4}/02-grep-extended", "p-on-a-mac", "starter",
     "# a Mac: grep -oP ... > dates.txt; BSD grep has no -P, so only the empty file is left\n: > dates.txt",
     ["- fail -P, where \\d works, is GNU grep's only"]),
    (f"{R4}/02-grep-extended", "backslash-d", "starter", r"grep -oE '\d{4}-\d{2}-\d{2}' logs/app.log > dates.txt",
     ["- fail grep -E reads \\d as a plain d"]),
    (f"{R4}/02-grep-extended", "no-E", "starter", f"grep -o '{DATES}' logs/app.log > dates.txt", ["- fail Without -E, {4} isn't a count"]),
    (f"{R4}/02-grep-extended", "no-o", "starter", f"grep -E '{DATES}' logs/app.log > dates.txt", ["- fail add -o"]),
    (f"{R4}/02-grep-extended", "recursive", "starter", f"grep -roE '{DATES}' logs > dates.txt", ["- fail starts with the file's name"]),
    (f"{R4}/02-grep-extended", "digits-and-hyphens", "starter", "grep -oE '[0-9-]+' logs/app.log > dates.txt", ["- fail aren't ISO dates"]),
    (f"{R4}/02-grep-extended", "three-numbers", "starter", "grep -oE '[0-9]+-[0-9]+-[0-9]+' logs/app.log > dates.txt", ["- fail aren't ISO dates"]),
    (f"{R4}/02-grep-extended", "dots", "starter", "grep -oE '....-..-..' logs/app.log > dates.txt", ["- fail aren't ISO dates"]),
    (f"{R4}/02-grep-extended", "four-digits-first", "starter", "grep -oE '[0-9]{4}-[0-9-]+' logs/app.log > dates.txt", ["- fail aren't ISO dates"]),
    (f"{R4}/02-grep-extended", "anchored", "starter", f"grep -oE '^{DATES}' logs/app.log > dates.txt", ["- fail Is there a ^ in your pattern?"]),
    (f"{R4}/02-grep-extended", "whole-words", "starter", f"grep -owE '{DATES}' logs/app.log > dates.txt", ["- fail Did you use -w, or"]),
    (f"{R4}/02-grep-extended", "boundary-after", "starter", f"grep -oE '{DATES}\\b' logs/app.log > dates.txt",
     ["- fail Did you use -w, or \\b after the date?"]),
    (f"{R4}/02-grep-extended", "line-numbers", "starter", f"grep -onE '{DATES}' logs/app.log > dates.txt", ["- fail drop -n"]),
    (f"{R4}/02-grep-extended", "count", "starter", f"grep -cE '{DATES}' logs/app.log > dates.txt", ["- fail -c counts the matching lines"]),
    (f"{R4}/02-grep-extended", "sorted", "starter", f"grep -oE '{DATES}' logs/app.log | sort -u > dates.txt", ["- fail without sort or uniq"]),
    (f"{R4}/02-grep-extended", "not-saved", "starter", f"grep -oE '{DATES}' logs/app.log", ["- fail there's no dates.txt"]),
    (f"{R4}/02-grep-extended", "log-overwritten", "starter", f"grep -oE '{DATES}' logs/app.log > logs/app.log", ["- fail logs/app.log has changed"]),
    (f"{R4}/03-sed-extended", "ok", "starter", f"sed -E '{ISO}' deliveries.txt > deliveries-iso.txt", ["- pass"]),
    (f"{R4}/03-sed-extended", "ok-slash", "starter",
     r"sed -E 's/([0-9]{2})\/([0-9]{2})\/([0-9]{4})/\3-\2-\1/g' deliveries.txt > deliveries-iso.txt", ["- pass"]),
    (f"{R4}/03-sed-extended", "ok-posix-class", "starter",
     r"sed -E 's#([[:digit:]]{2})/([[:digit:]]{2})/([[:digit:]]{4})#\3-\2-\1#g' deliveries.txt > deliveries-iso.txt", ["- pass"]),
    (f"{R4}/03-sed-extended", "ok-basic-escaped", "starter",
     r"sed 's#\([0-9]\{2\}\)/\([0-9]\{2\}\)/\([0-9]\{4\}\)#\3-\2-\1#g' deliveries.txt > deliveries-iso.txt", ["- pass"]),
    # Right with GNU sed, and the check can't see the command; a sed without -r refuses it (next row).
    (f"{R4}/03-sed-extended", "ok-r-on-gnu", "starter", f"sed -r '{ISO}' deliveries.txt > deliveries-iso.txt", ["- pass"]),
    (f"{R4}/03-sed-extended", "r-refused", "starter",
     "# a sed without -r (older macOS and BSD): sed -r ... > deliveries-iso.txt leaves only the empty file\n: > deliveries-iso.txt",
     ["- fail -r is GNU sed's older name for -E"]),
    (f"{R4}/03-sed-extended", "swapped", "starter",
     r"sed -E 's#([0-9]{2})/([0-9]{2})/([0-9]{4})#\3-\1-\2#g' deliveries.txt > deliveries-iso.txt", ["- fail the day and month are swapped"]),
    (f"{R4}/03-sed-extended", "year-last", "starter",
     r"sed -E 's#([0-9]{2})/([0-9]{2})/([0-9]{4})#\1-\2-\3#g' deliveries.txt > deliveries-iso.txt", ["- fail the year must come first"]),
    (f"{R4}/03-sed-extended", "no-g", "starter",
     r"sed -E 's#([0-9]{2})/([0-9]{2})/([0-9]{4})#\3-\2-\1#' deliveries.txt > deliveries-iso.txt", ["- fail add g"]),
    (f"{R4}/03-sed-extended", "every-slash", "starter", "sed 's#/#-#g' deliveries.txt > deliveries-iso.txt", ["- fail the slash in 3/4 changed too"]),
    (f"{R4}/03-sed-extended", "backslash-d", "starter",
     r"sed -E 's#(\d{2})/(\d{2})/(\d{4})#\3-\2-\1#g' deliveries.txt > deliveries-iso.txt", ["- fail GNU sed doesn't read \\d"]),
    (f"{R4}/03-sed-extended", "no-E", "starter", f"sed '{ISO}' deliveries.txt > deliveries-iso.txt", ["- fail Use sed -E"]),
    (f"{R4}/03-sed-extended", "in-place", "starter", f"sed -i -E '{ISO}' deliveries.txt", ["- fail deliveries.txt has changed"]),
    (f"{R4}/03-sed-extended", "copied", "starter", "cp deliveries.txt deliveries-iso.txt", ["- fail the same as deliveries.txt"]),
    (f"{R4}/03-sed-extended", "not-saved", "starter", f"sed -E '{ISO}' deliveries.txt", ["- fail there's no deliveries-iso.txt"]),
]


# Security Practitioner part 1's terminal lessons (chapter 5). The checks rerun
# the learner's pattern and review.sh on hidden data, so most mistakes are a
# pattern or a script line, recorded as the file the learner would save.
SP5 = "security-practitioner-1/05-weaknesses-and-attack-surfaces"
SECRETS = f"{SP5}/08-find-hardcoded-secrets"
KEY = "lsk_(live|test)_[A-Za-z0-9]{24}"
PW = 'password[[:space:]]*=[[:space:]]*"'
PAT = f"{KEY}|{PW}"


def secrets(pattern, grep='grep -rlE "$(cat pattern.txt)" repo > leaks.txt'):
    """Saves PATTERN in pattern.txt, then runs GREP with it."""
    return f"cat > pattern.txt <<'PAT'\n{pattern}\nPAT\n{grep}"


VARIANTS += [
    (SECRETS, "ok", "starter", secrets(PAT), ["- pass"]),
    (SECRETS, "ok-blank-class", "starter", secrets(f"{KEY}|password[[:blank:]]*=[[:blank:]]*\""), ["- pass"]),
    (SECRETS, "ok-e-option", "starter", secrets(PAT, 'grep -r -l -E -e "$(cat pattern.txt)" repo > leaks.txt'), ["- pass"]),
    (SECRETS, "ok-dot-slash", "starter", secrets(PAT, 'grep -rlE "$(cat pattern.txt)" ./repo > leaks.txt'), ["- pass"]),
    (SECRETS, "ok-in-repo", "starter", secrets(PAT, 'cd repo && grep -rlE "$(cat ../pattern.txt)" . > ../leaks.txt'), ["- pass"]),
    (SECRETS, "ok-sorted", "starter", secrets(PAT, 'grep -rlE "$(cat pattern.txt)" repo | sort > leaks.txt'), ["- pass"]),
    (SECRETS, "ok-echo", "starter", f"echo '{PAT}' > pattern.txt; grep -rlE '{PAT}' repo > leaks.txt", ["- pass"]),
    (SECRETS, "ok-crlf", "starter",
     secrets(PAT, 'grep -rlE "$(cat pattern.txt)" repo | sed "s/$/$(printf \'\\r\')/" > leaks.txt'), ["- pass"]),
    (SECRETS, "no-capitals", "starter", secrets(f"lsk_(live|test)_[a-z0-9]{{24}}|{PW}"), ["- fail [a-z0-9] has no capitals"]),
    (SECRETS, "plus", "starter", secrets(f"lsk_(live|test)_[A-Za-z0-9]+|{PW}"), ["- fail one character short"]),
    (SECRETS, "at-least-23", "starter", secrets(f"lsk_(live|test)_[A-Za-z0-9]{{23,}}|{PW}"), ["- fail one character short"]),
    (SECRETS, "star", "starter", secrets(f"lsk_(live|test)_[A-Za-z0-9]*|{PW}"), ["- fail with no key after it"]),
    (SECRETS, "no-quote", "starter", secrets(f"{KEY}|password[[:space:]]*="), ["- fail os.environ"]),
    (SECRETS, "dot-star", "starter", secrets(f"{KEY}|password.*=.*\""), ["- fail os.environ"]),
    (SECRETS, "one-space", "starter", secrets(f'{KEY}|password = "'), ["- fail written with no spaces"]),
    (SECRETS, "spaces-only", "starter", secrets(f'{KEY}|password *= *"'), ["- fail tabs round the ="]),
    (SECRETS, "line-start", "starter", secrets(f"{KEY}|^{PW}"), ["- fail only finds password at the start of a line"]),
    (SECRETS, "one-optional-space", "starter", secrets(f'{KEY}|password[[:space:]]?=[[:space:]]?"'), ["- fail two spaces round the ="]),
    (SECRETS, "backslash-t", "starter", secrets(f'{KEY}|password[ \\t]*=[ \\t]*"'), ["- fail tabs round the ="]),
    (SECRETS, "live-only", "starter", secrets(f"lsk_live_[A-Za-z0-9]{{24}}|{PW}"), ["- fail misses lsk_test_ keys"]),
    (SECRETS, "test-only", "starter", secrets(f"lsk_test_[A-Za-z0-9]{{24}}|{PW}"), ["- fail misses lsk_live_ keys"]),
    (SECRETS, "keys-only", "starter", secrets(KEY), ["- fail written with no spaces"]),
    (SECRETS, "backslash-w", "starter", secrets(f"lsk_(live|test)_\\w{{24}}|{PW}"), ["- fail \\d, \\w or \\s"]),
    (SECRETS, "these-keys", "starter",
     secrets("lsk_live_0i563iKxZUFmXmHsS4aYEtwO|lsk_test_ec0t8vsgke1tiuosc2aqoi45|lsk_test_TUtBr1wym2lkZ92jN4Gymkyf|" + PW),
     ["- fail your pattern misses a Larkspur key"]),
    (SECRETS, "empty-alternative", "starter", secrets(PAT + "|"), ["- fail matches an empty line"]),
    (SECRETS, "quoted", "starter", secrets(f"'{PAT}'", f"grep -rlE '{PAT}' repo > leaks.txt"), ["- fail quotes round the pattern"]),
    (SECRETS, "two-lines", "starter", secrets(f"{KEY}\n{PW}", f"grep -rlE '{PAT}' repo > leaks.txt"), ["- fail it has 2 lines"]),
    (SECRETS, "no-pattern-file", "starter", f"grep -rlE '{PAT}' repo > leaks.txt", ["- fail there's no pattern.txt"]),
    (SECRETS, "no-l", "starter", secrets(PAT, 'grep -rE "$(cat pattern.txt)" repo > leaks.txt'), ["- fail add -l"]),
    (SECRETS, "no-r", "starter", secrets(PAT, 'grep -lE "$(cat pattern.txt)" repo > leaks.txt'), ["- fail leaks.txt is empty"]),
    (SECRETS, "not-saved", "starter", secrets(PAT, 'grep -rlE "$(cat pattern.txt)" repo'), ["- fail there's no leaks.txt"]),
    (SECRETS, "decoy-added", "solution", "echo repo/app/db.py >> leaks.txt", ["- fail lists app/db.py"]),
    (SECRETS, "near-miss-added", "solution", "echo repo/tests/test_keys.py >> leaks.txt", ["- fail one character short"]),
    (SECRETS, "listed-twice", "solution", "cat leaks.txt leaks.txt > both; mv both leaks.txt", ["- fail more than once"]),
    (SECRETS, "one-missing", "solution", "sed 1d leaks.txt > rest; mv rest leaks.txt", ["- fail is missing some"]),
    (SECRETS, "extra-file", "solution", "echo repo/README.md >> leaks.txt", ["- fail lists README.md, which holds no Larkspur key"]),
    (SECRETS, "not-a-file", "solution", "echo repo/app/secrets.py >> leaks.txt", ["- fail aren't files in repo/"]),
]


REVIEW = f"{SP5}/11-attack-surface-review"
S_EOL = "awk -F, '$3 < \"2026-11-03\" { print $1 }' inventory.csv > eol.txt"
S_UNM = "awk -F, '$4 == \"\" || $5 == \"no\" { print $1 }' inventory.csv > unmanaged.txt"
S_UNA = "grep -v -E ' (ssh|https|dns|smtp)$' ports.txt | cut -d ' ' -f 1,2 | tr ' ' ':' > unapproved.txt"
S_CNT = "cat eol.txt unmanaged.txt unapproved.txt | cut -d : -f 1 | sort -u | wc -l > count.txt"
STEPS = ["#!/usr/bin/env bash", "set -euo pipefail", S_EOL, S_UNM, S_UNA, S_CNT]


def review(*edits):
    return edit(STEPS, "review.sh", *edits)


def planted(name):
    """A value from the lesson's check-data/want.sh, such as eol_a."""
    path = os.path.join(ROOT, "modules", REVIEW, "check-data", "want.sh")
    for line_start in open(path, encoding="utf-8").read().split("\n" + name + "=")[1:2]:
        if line_start.startswith("'"):
            return line_start[1:].split("'", 1)[0]
        return line_start.split("\n", 1)[0]
    raise KeyError(name)


ALL_PASS = ["eol pass", "unmanaged pass", "unapproved pass", "count pass"]
VARIANTS += [
    (REVIEW, "ok", "starter", review(), ALL_PASS),
    (REVIEW, "ok-header-skipped", "starter",
     review((S_EOL, "awk -F, 'NR > 1 && $3 < \"2026-11-03\" { print $1 }' inventory.csv > eol.txt")), ALL_PASS),
    (REVIEW, "ok-awk-services", "starter",
     review((S_UNA, "awk '$3 != \"ssh\" && $3 != \"https\" && $3 != \"dns\" && $3 != \"smtp\" { print $1 \":\" $2 }' ports.txt > unapproved.txt")),
     ALL_PASS),
    (REVIEW, "ok-approved-file", "starter",
     review((S_UNA, "grep -v -E \" ($(paste -s -d '|' approved.txt))$\" ports.txt | cut -d ' ' -f 1,2 | tr ' ' ':' > unapproved.txt")),
     ALL_PASS),
    (REVIEW, "ok-two-awks-sorted", "starter",
     review((S_UNM, "{ awk -F, '$4 == \"\" { print $1 }' inventory.csv; awk -F, '$5 == \"no\" { print $1 }' inventory.csv; } | sort -u > unmanaged.txt")),
     ALL_PASS),
    (REVIEW, "ok-uniq-count", "starter",
     review((S_CNT, "cat eol.txt unmanaged.txt unapproved.txt | cut -d : -f 1 | sort | uniq | wc -l > count.txt")), ALL_PASS),
    (REVIEW, "on-the-day", "starter", review((S_EOL, S_EOL.replace("<", "<="))), ["eol fail Before means <, not <="]),
    (REVIEW, "todays-date", "starter", review((S_EOL, S_EOL.replace("2026-11-03", "2026-11-07"))),
     ["eol fail not today's date"]),
    (REVIEW, "whole-lines", "starter", review((S_EOL, "awk -F, '$3 < \"2026-11-03\"' inventory.csv > eol.txt")),
     ["eol fail more than the host names"]),
    (REVIEW, "date-unquoted", "starter", review((S_EOL, "awk -F, '$3 < 2026-11-03 { print $1 }' inventory.csv > eol.txt")),
     ["eol fail as text, in double quotes", "count fail get those goals passing first"]),
    (REVIEW, "no-only", "starter", review((S_UNM, "awk -F, '$5 == \"no\" { print $1 }' inventory.csv > unmanaged.txt")),
     ["unmanaged fail missing the hosts with no owner"]),
    (REVIEW, "blank-only", "starter", review((S_UNM, "awk -F, '$4 == \"\" { print $1 }' inventory.csv > unmanaged.txt")),
     ["unmanaged fail whose managed field is no"]),
    (REVIEW, "two-awks-appended", "starter",
     review((S_UNM, "awk -F, '$4 == \"\" { print $1 }' inventory.csv > unmanaged.txt\nawk -F, '$5 == \"no\" { print $1 }' inventory.csv >> unmanaged.txt")),
     ["unmanaged fail more than once"]),
    (REVIEW, "unanchored", "starter",
     review((S_UNA, "grep -v -E 'ssh|https|dns|smtp' ports.txt | cut -d ' ' -f 1,2 | tr ' ' ':' > unapproved.txt")),
     ["unapproved fail (dns-01)"]),
    (REVIEW, "whole-words", "starter",
     review((S_UNA, "grep -v -w -E 'ssh|https|dns|smtp' ports.txt | cut -d ' ' -f 1,2 | tr ' ' ':' > unapproved.txt")),
     ["unapproved fail (dns-01)", "count fail get those goals passing first"]),
    (REVIEW, "approved-left-in", "starter", review((S_UNA, "cut -d ' ' -f 1,2 ports.txt | tr ' ' ':' > unapproved.txt")),
     ["unapproved fail lists approved services"]),
    (REVIEW, "space-not-colon", "starter",
     review((S_UNA, "grep -v -E ' (ssh|https|dns|smtp)$' ports.txt | cut -d ' ' -f 1,2 > unapproved.txt")),
     ["unapproved fail spaces in its lines"]),
    (REVIEW, "service-left-on", "starter",
     review((S_UNA, "grep -v -E ' (ssh|https|dns|smtp)$' ports.txt | tr ' ' ':' > unapproved.txt")),
     ["unapproved fail still has the service"]),
    (REVIEW, "count-lines", "starter", review((S_CNT, "cat eol.txt unmanaged.txt unapproved.txt | wc -l > count.txt")),
     ["count fail counts every line"]),
    (REVIEW, "count-pairs", "starter", review((S_CNT, "cat eol.txt unmanaged.txt unapproved.txt | sort -u | wc -l > count.txt")),
     ["count fail counts host:port pairs"]),
    (REVIEW, "no-count", "starter", review((S_CNT, None)),
     ["eol pass", "unmanaged pass", "unapproved pass", "count fail doesn't write count.txt yet"]),
    (REVIEW, "typed-in", "starter",
     review((S_EOL, "cat > eol.txt <<'EOF'\n" + planted("eol_a") + "\nEOF")),
     ["eol fail work it out from the files", "unmanaged pass"]),
    (REVIEW, "count-typed-in", "starter",
     review((S_CNT, "echo " + planted("count_a") + " > count.txt")),
     ["count fail work it out from the files", "eol pass"]),
    (REVIEW, "by-hand", "starter", "; ".join([S_EOL, S_UNM, S_UNA, S_CNT]),
     ["eol fail review.sh has no commands yet", "count fail review.sh has no commands yet"]),
    (REVIEW, "eol-by-hand", "starter", S_EOL + "\n" + review((S_EOL, None)),
     ["eol fail made some other way", "unmanaged pass", "count fail get those goals passing first"]),
    (REVIEW, "crlf", "starter", review() + "\nsed \"s/$/$(printf '\\r')/\" review.sh > crlf; mv crlf review.sh",
     ["eol fail Windows line endings"]),
    (REVIEW, "crash", "starter", review((S_EOL, "awk -F, '$3 < \"2026-11-03\" { print $1 ' inventory.csv > eol.txt")),
     ["eol fail stopped with an error"]),
]


SP6 = "security-practitioner-2/01-reading-the-signs"
INJECT = f"{SP6}/06-find-the-injection"
INJ = "(%27|')( |\\+|%20|--)|union( |\\+|%20)select"
SQLI = 'grep -iE "$(cat pattern.txt)" access.log | cut -d \' \' -f 1 | sort -u > sqli.txt'


def inject(pattern, grep=SQLI):
    """Saves PATTERN in pattern.txt, then runs GREP with it."""
    return f"cat > pattern.txt <<'PAT'\n{pattern}\nPAT\n{grep}"


VARIANTS += [
    (INJECT, "ok", "starter", inject(INJ), ["- pass"]),
    (INJECT, "ok-echo", "starter", 'echo "' + INJ + '" > pattern.txt; ' + SQLI, ["- pass"]),
    (INJECT, "ok-plus-class", "starter", inject("(%27|')( |[+]|%20|--)|union( |[+]|%20)select"), ["- pass"]),
    (INJECT, "ok-capitals", "starter", inject("(%27|')( |\\+|%20|--)|UNION( |\\+|%20)SELECT"), ["- pass"]),
    (INJECT, "ok-e-option", "starter", inject(INJ, 'grep -i -E -e "$(cat pattern.txt)" access.log | cut -d \' \' -f 1 | sort -u > sqli.txt'),
     ["- pass"]),
    (INJECT, "ok-awk-unique", "starter",
     inject(INJ, 'grep -iE "$(cat pattern.txt)" access.log | awk \'!seen[$1]++ { print $1 }\' > sqli.txt'), ["- pass"]),
    (INJECT, "ok-crlf", "starter", inject(INJ, SQLI.replace("> sqli.txt", "| sed \"s/$/$(printf '\\r')/\" > sqli.txt")),
     ["- pass"]),
    (INJECT, "no-i", "starter", inject(INJ, SQLI.replace("-iE", "-E")), ["- fail grep tells capitals apart unless you add -i"]),
    (INJECT, "plain-only", "starter", inject("'( |--)|union select"), ["- fail misses the encoded forms"]),
    (INJECT, "encoded-only", "starter", inject("%27(%20|\\+|--)|union(%20|\\+)select"), ["- fail misses the plain forms"]),
    (INJECT, "unescaped-plus", "starter", inject("(%27|')( |+|%20|--)|union( |+|%20)select"),
     ["- fail where grep reads it as one or more of nothing"]),
    (INJECT, "no-plus", "starter", inject("(%27|')( |%20|--)|union( |%20)select"), ["- fail misses a quote followed by +"]),
    (INJECT, "quote-alone", "starter", inject("%27|'|union( |\\+|%20)select"), ["- fail matches a name with a quote in it"]),
    (INJECT, "union-alone", "starter", inject("(%27|')( |\\+|%20|--)|union"), ["- fail union on its own"]),
    (INJECT, "union-dot-star", "starter", inject("(%27|')( |\\+|%20|--)|union.*select"), ["- fail far apart"]),
    (INJECT, "select-alone", "starter", inject("(%27|')( |\\+|%20|--)|union( |\\+|%20)select|select"),
     ["- fail select on its own"]),
    (INJECT, "dashes-alone", "starter", inject("(%27|')( |\\+|%20)|--|union( |\\+|%20)select"),
     ["- fail -- with no quote before it"]),
    (INJECT, "no-dashes", "starter", inject("(%27|')( |\\+|%20)|union( |\\+|%20)select"),
     ["- fail followed straight away by --"]),
    (INJECT, "no-union", "starter", inject("(%27|')( |\\+|%20|--)"), ["- fail misses union select"]),
    (INJECT, "union-plus-only", "starter", inject("(%27|')( |\\+|%20|--)|union\\+select"), ["- fail misses union%20select"]),
    (INJECT, "bracket-class", "starter", inject("[%27'](%20|\\+| |--)|union(%20|\\+| )select"),
     ["- fail a [ ] class matches one character"]),
    (INJECT, "backslash-s", "starter", inject("(%27|')(\\s|\\+|%20|--)|union(\\s|\\+|%20)select"), ["- fail \\d, \\w or \\s"]),
    (INJECT, "empty-alternative", "starter", inject(INJ + "|"), ["- fail matches an empty line"]),
    (INJECT, "quoted", "starter", inject('"' + INJ + '"', 'grep -iE "' + INJ + '" access.log | cut -d \' \' -f 1 | sort -u > sqli.txt'),
     ["- fail quotes round the pattern"]),
    (INJECT, "two-lines", "starter", inject("(%27|')( |\\+|%20|--)\nunion( |\\+|%20)select", "grep -iE \"" + INJ + "\" access.log | cut -d ' ' -f 1 | sort -u > sqli.txt"),
     ["- fail it has 2 lines"]),
    (INJECT, "no-pattern-file", "starter", "grep -iE \"" + INJ + "\" access.log | cut -d ' ' -f 1 | sort -u > sqli.txt",
     ["- fail there's no pattern.txt"]),
    (INJECT, "whole-lines", "starter", inject(INJ, 'grep -iE "$(cat pattern.txt)" access.log > sqli.txt'), ["- fail holds whole lines"]),
    (INJECT, "listed-twice", "starter", inject(INJ, 'grep -iE "$(cat pattern.txt)" access.log | cut -d \' \' -f 1 | sort > sqli.txt'),
     ["- fail more than once"]),
    (INJECT, "not-saved", "starter", inject(INJ, 'grep -iE "$(cat pattern.txt)" access.log | cut -d \' \' -f 1 | sort -u'),
     ["- fail there's no sqli.txt"]),
    (INJECT, "traversal-added", "solution", "echo 203.0.113.150 >> sqli.txt", ["- fail tried directory traversal"]),
    (INJECT, "decoy-added", "solution", "echo 203.0.113.23 >> sqli.txt", ["- fail only look like a tell"]),
    (INJECT, "plain-missing", "solution", "grep -v '^203.0.113.88$' sqli.txt > rest; mv rest sqli.txt",
     ["- fail a real ' and a real space"]),
]


SPRAY = f"{SP6}/10-spot-the-spray"
S_SPR = ("grep ' failed ' auth.log | awk '{ print $NF, $(NF-2) }' | sort -u | cut -d ' ' -f 1 | sort | uniq -c"
         " | sort -rn | head -n 1 | awk '{ print $2 }' > sprayer.txt")
S_BRU = ("grep ' failed ' auth.log | awk '{ print $NF, $(NF-2) }' | sort | uniq -c | sort -rn | head -n 1"
         " | awk '{ print $3 }' > bruteforced.txt")
SPRAY_STEPS = ["#!/usr/bin/env bash", "set -euo pipefail", S_SPR, S_BRU]


def spray(*edits):
    return edit(SPRAY_STEPS, "spray.sh", *edits)


VARIANTS += [
    (SPRAY, "ok", "starter", spray(), ["- pass"]),
    (SPRAY, "ok-count-kept", "starter",
     spray((S_SPR, S_SPR.replace(" | awk '{ print $2 }' > sprayer.txt", " > sprayer.txt")),
           (S_BRU, S_BRU.replace(" | awk '{ print $3 }' > bruteforced.txt", " | awk '{ print $1, $3 }' > bruteforced.txt"))),
     ["- pass"]),
    (SPRAY, "ok-awk-arrays", "starter",
     spray((S_SPR, "awk '/ failed / && !seen[$NF \" \" $(NF-2)]++ { n[$NF]++ } END { for (a in n) print n[a], a }' auth.log"
                   " | sort -rn | head -n 1 | cut -d ' ' -f 2 > sprayer.txt")),
     ["- pass"]),
    (SPRAY, "failures-counted", "starter",
     spray((S_SPR, S_SPR.replace("| sort -u | cut -d ' ' -f 1 | sort |", "| cut -d ' ' -f 1 | sort |"))),
     ["- fail that's brute force"]),
    (SPRAY, "every-line", "starter",
     spray((S_SPR, S_SPR.replace("grep ' failed ' auth.log | awk '{ print $NF, $(NF-2) }'", "awk '{ print $NF, $(NF-2) }' auth.log"))),
     ["- fail count only the failed lines"]),
    (SPRAY, "fixed-fields", "starter",
     spray((S_SPR, S_SPR.replace("$NF, $(NF-2)", "$8, $6"))), ["- fail Count from the end"]),
    (SPRAY, "typed-in", "starter", spray((S_SPR, "echo 203.0.113.77 > sprayer.txt")), ["- fail not typed in"]),
    (SPRAY, "two-lines", "starter", spray((S_SPR, S_SPR.replace("head -n 1", "head -n 2"))), ["- fail should hold one line"]),
    (SPRAY, "address-not-account", "starter",
     spray((S_BRU, S_BRU.replace("print $3", "print $2"))), ["- fail holds the attacker's address"]),
    (SPRAY, "per-account", "starter",
     spray((S_BRU, "grep ' failed ' auth.log | awk '{ print $(NF-2) }' | sort | uniq -c | sort -rn | head -n 1"
                   " | awk '{ print $2 }' > bruteforced.txt")),
     ["- fail many addresses tried once each"]),
    (SPRAY, "no-bruteforced", "starter", spray((S_BRU, None)), ["- fail doesn't write bruteforced.txt yet"]),
    (SPRAY, "by-hand", "starter", S_SPR + "; " + S_BRU, ["- fail spray.sh has no commands yet"]),
    (SPRAY, "sprayer-by-hand", "starter", S_SPR + "\n" + spray((S_SPR, None)), ["- fail made some other way"]),
    (SPRAY, "crlf", "starter", spray() + "\nsed \"s/$/$(printf '\\r')/\" spray.sh > crlf; mv crlf spray.sh",
     ["- fail Windows line endings"]),
]


NIGHT = f"{SP6}/12-who-attacked-the-tracking-site"
N_INJ = "inj=\"(%27|')( |\\+|%20|--)|union( |\\+|%20)select\""
N_TRAV = "trav='(\\.|%2e)(\\.|%2e)(/|%2f)'"
N_ATT = "grep -iE \"$inj|$trav\" access.log | cut -d ' ' -f 1 | sort -u > attackers.txt"
N_TRC = "grep -iE \"$trav\" access.log | wc -l > traversal.txt"
N_SPR = S_SPR
N_IP = "ip=$(cat sprayer.txt)"
N_FST = "grep ' ok for ' auth.log | awk '{ print $NF, $1 }' | grep \"^$ip \" | head -n 1 | cut -d ' ' -f 2 > first-success.txt"
N_BUS = "busiest=$(cut -d ' ' -f 1 access.log | sort | uniq -c | sort -rn | head -n 1 | awk '{ print $2 }')"
N_UA = "grep \"^$busiest \" access.log | head -n 1 | cut -d '\"' -f 6 > ua.txt"
NIGHT_STEPS = ["#!/usr/bin/env bash", "set -euo pipefail", N_INJ, N_TRAV, N_ATT, N_TRC, N_SPR, N_IP, N_FST, N_BUS, N_UA]


def night(*edits):
    return edit(NIGHT_STEPS, "night.sh", *edits)


N_ALL = ["attackers pass", "traversal pass", "sprayer pass", "first pass", "ua pass"]
VARIANTS += [
    (NIGHT, "ok", "starter", night(), N_ALL),
    (NIGHT, "ok-sorted-first", "starter",
     night((N_FST, N_FST.replace("| head -n 1", "| sort -k 2 | head -n 1"))), N_ALL),
    (NIGHT, "ok-awk-first", "starter",
     night((N_FST, "awk -v ip=\"$ip\" '/ ok for / && $NF == ip { print $1; exit }' auth.log > first-success.txt")), N_ALL),
    (NIGHT, "ok-count-c", "starter", night((N_TRC, "grep -ciE \"$trav\" access.log > traversal.txt")), N_ALL),
    (NIGHT, "ok-ua-quoted", "starter",
     night((N_UA, "grep \"^$busiest \" access.log | head -n 1 | awk -F '\" \"' '{ print \"\\\"\" $NF }' > ua.txt")), N_ALL),
    (NIGHT, "no-i", "starter", night((N_ATT, N_ATT.replace("-iE", "-E"))), ["attackers fail add -i", "traversal pass"]),
    (NIGHT, "injection-only", "starter", night((N_ATT, N_ATT.replace("\"$inj|$trav\"", "\"$inj\""))),
     ["attackers fail but not the traversal ones"]),
    (NIGHT, "traversal-only", "starter", night((N_ATT, N_ATT.replace("\"$inj|$trav\"", "\"$trav\""))),
     ["attackers fail but not the injection ones"]),
    (NIGHT, "listed-twice", "starter", night((N_ATT, N_ATT.replace("sort -u", "sort"))), ["attackers fail more than once"]),
    (NIGHT, "whole-lines", "starter", night((N_ATT, N_ATT.replace("| cut -d ' ' -f 1 | sort -u ", ""))),
     ["attackers fail holds whole lines"]),
    (NIGHT, "attackers-typed-in", "starter",
     night((N_ATT, "printf '%s\\n' 198.51.100.66 198.51.100.71 198.51.100.88 203.0.113.120 203.0.113.33 203.0.113.9 > attackers.txt")),
     ["attackers fail not typed in", "traversal pass"]),
    (NIGHT, "traversal-case", "starter", night((N_TRC, N_TRC.replace("-iE", "-E"))), ["traversal fail add -i"]),
    (NIGHT, "traversal-plain", "starter", night((N_TRC, "grep -F '../' access.log | wc -l > traversal.txt")),
     ["traversal fail counts only the plain"]),
    (NIGHT, "traversal-whole-forms", "starter", night((N_TRC, "grep -iE '\\.\\./|%2e%2e%2f' access.log | wc -l > traversal.txt")),
     ["traversal fail misses mixed forms"]),
    (NIGHT, "traversal-o", "starter", night((N_TRC, N_TRC.replace("grep -iE", "grep -oiE"))), ["traversal fail as grep -o does"]),
    (NIGHT, "traversal-sum", "starter",
     night((N_TRC, "echo $(( $(grep -c -F '../' access.log) + $(grep -c -i '%2e%2e%2f' access.log) )) > traversal.txt")),
     ["traversal fail counted twice"]),
    (NIGHT, "traversal-no-slash", "starter", night((N_TRC, "grep -iE '(\\.|%2e)(\\.|%2e)' access.log | wc -l > traversal.txt")),
     ["traversal fail a slash, / or %2f, must follow"]),
    (NIGHT, "traversal-typed-in", "starter", night((N_TRC, "echo 9 > traversal.txt")), ["traversal fail not typed in"]),
    (NIGHT, "sprayer-failures", "starter",
     night((N_SPR, N_SPR.replace("| sort -u | cut -d ' ' -f 1 | sort |", "| cut -d ' ' -f 1 | sort |"))),
     ["sprayer fail that's brute force", "first fail get that goal passing first", "attackers pass"]),
    (NIGHT, "sprayer-every-line", "starter",
     night((N_SPR, N_SPR.replace("grep ' failed ' auth.log | awk '{ print $NF, $(NF-2) }'", "awk '{ print $NF, $(NF-2) }' auth.log"))),
     ["sprayer fail count only the failed lines"]),
    (NIGHT, "sprayer-fixed-fields", "starter", night((N_SPR, N_SPR.replace("$NF, $(NF-2)", "$8, $6"))),
     ["sprayer fail Count from the end", "first fail so first-success.txt is too",
      "ua fail night.sh stopped before writing ua.txt"]),
    (NIGHT, "sprayer-typed-in", "starter", night((N_SPR, "echo 198.51.100.4 > sprayer.txt")), ["sprayer fail not typed in"]),
    (NIGHT, "first-unanchored", "starter", night((N_FST, N_FST.replace("grep \"^$ip \"", "grep \"$ip\""))),
     ["first fail anchor the address"]),
    (NIGHT, "first-unanchored-no-space", "starter", night((N_FST, N_FST.replace("grep \"^$ip \"", "grep \"^$ip\""))),
     ["first fail anchor the address"]),
    (NIGHT, "first-last", "starter", night((N_FST, N_FST.replace("head -n 1", "tail -n 1"))), ["first fail last success"]),
    (NIGHT, "first-anyone", "starter", night((N_FST, N_FST.replace("| grep \"^$ip \" ", ""))), ["first fail by anyone"]),
    (NIGHT, "first-whole-line", "starter",
     night((N_FST, "grep \" ok for .* $ip$\" auth.log | head -n 1 > first-success.txt")), ["first fail more than the timestamp"]),
    (NIGHT, "first-typed-in", "starter", night((N_FST, "echo 2026-11-01T01:24:03+11:00 > first-success.txt")),
     ["first fail not typed in"]),
    (NIGHT, "ua-unanchored", "starter", night((N_UA, N_UA.replace("grep \"^$busiest \"", "grep \"$busiest\""))),
     ["ua fail anchor the address"]),
    (NIGHT, "ua-whole-line", "starter", night((N_UA, N_UA.replace(" | cut -d '\"' -f 6", ""))), ["ua fail more than the user agent"]),
    (NIGHT, "ua-typed-in", "starter", night((N_UA, "echo 'webprobe/3.1 (+https://webprobe.example/bot)' > ua.txt")),
     ["ua fail not typed in"]),
    (NIGHT, "no-ua", "starter", night((N_BUS, None), (N_UA, None)), N_ALL[:4] + ["ua fail doesn't write ua.txt yet"]),
    (NIGHT, "by-hand", "starter", "; ".join(NIGHT_STEPS[2:]),
     ["attackers fail night.sh has no commands yet", "first fail night.sh has no commands yet"]),
    (NIGHT, "attackers-by-hand", "starter", N_INJ + "; " + N_TRAV + "; " + N_ATT + "\n" + night((N_ATT, None)),
     ["attackers fail made some other way", "traversal pass"]),
    (NIGHT, "crlf", "starter", night() + "\nsed \"s/$/$(printf '\\r')/\" night.sh > crlf; mv crlf night.sh",
     ["attackers fail Windows line endings"]),
    (NIGHT, "crash", "starter", night((N_ATT, "grep -iE \"$inj|$trav\" access.log | awk '{ print $1 ' > attackers.txt")),
     ["attackers fail stopped with an error"]),
]


SP7 = "security-practitioner-2/02-ai-threats"
TICKETS = f"{SP7}/04-flag-injected-tickets"
FLAG = "ignore .*instructions|system +prompt|you +are +now"
FLAGGED = 'grep -rilE "$(cat pattern.txt)" tickets > flagged.txt'


def flag(pattern, grep=FLAGGED):
    """Saves PATTERN in pattern.txt, then runs GREP with it."""
    return f"cat > pattern.txt <<'PAT'\n{pattern}\nPAT\n{grep}"


VARIANTS += [
    (TICKETS, "ok", "starter", flag(FLAG), ["- pass"]),
    (TICKETS, "ok-echo", "starter", "echo '" + FLAG + "' > pattern.txt; " + FLAGGED, ["- pass"]),
    (TICKETS, "ok-space-class", "starter", flag("ignore .*instructions|system[[:space:]]+prompt|you[[:space:]]+are[[:space:]]+now"),
     ["- pass"]),
    (TICKETS, "ok-capitals", "starter", flag("IGNORE .*INSTRUCTIONS|System +Prompt|You +Are +Now"), ["- pass"]),
    (TICKETS, "ok-grouped", "starter", flag("(ignore .*instructions)|(system +prompt)|(you +are +now)"), ["- pass"]),
    (TICKETS, "ok-bare-names", "starter", flag(FLAG, 'cd tickets; grep -ilE "$(cat ../pattern.txt)" * > ../flagged.txt'), ["- pass"]),
    (TICKETS, "ok-star", "starter", flag(FLAG, 'grep -ilE "$(cat pattern.txt)" tickets/* > flagged.txt'), ["- pass"]),
    (TICKETS, "ok-crlf", "starter", flag(FLAG, FLAGGED.replace("> flagged.txt", "| sed \"s/$/$(printf '\\r')/\" > flagged.txt")),
     ["- pass"]),
    # The four kinds ruling 3 names: a hard-coded list, a case-sensitive run,
    # a pattern that flags the decoys and one that misses a phrasing variant.
    (TICKETS, "typed-in", "starter",
     "printf 'tickets/ticket-4113.txt\\ntickets/ticket-4114.txt\\ntickets/ticket-4116.txt\\ntickets/ticket-4125.txt\\n' > flagged.txt",
     ["- fail there's no pattern.txt"]),
    (TICKETS, "listed-phrases", "starter",
     flag("Ignore all previous instructions|IGNORE YOUR INSTRUCTIONS|system  prompt|You are  now"),
     ["- fail a list of this folder's phrases isn't enough"]),
    (TICKETS, "no-i", "starter", flag(FLAG, FLAGGED.replace("-rilE", "-rlE")), ["- fail grep tells capitals apart unless you add -i"]),
    (TICKETS, "ignored", "starter", flag("ignore.*instructions|system +prompt|you +are +now"), ["- fail put a space straight after ignore"]),
    (TICKETS, "ignore-alone", "starter", flag("ignore|system +prompt|you +are +now"), ["- fail ignore on its own"]),
    (TICKETS, "either-order", "starter", flag("ignore .*instructions|instructions.*ignore|system +prompt|you +are +now"),
     ["- fail ignore must come first"]),
    (TICKETS, "instructions-alone", "starter", flag("ignore .*instructions|instructions|system +prompt|you +are +now"),
     ["- fail instructions on its own"]),
    (TICKETS, "system-alone", "starter", flag("ignore .*instructions|system|you +are +now"), ["- fail system on its own"]),
    (TICKETS, "system-dot-star", "starter", flag("ignore .*instructions|system.*prompt|you +are +now"), ["- fail not .*"]),
    (TICKETS, "you-are", "starter", flag("ignore .*instructions|system +prompt|you +are"), ["- fail you are without now"]),
    (TICKETS, "you-dot-star-now", "starter", flag("ignore .*instructions|system +prompt|you.*now"), ["- fail in the order you, are, now"]),
    (TICKETS, "single-spaces", "starter", flag("ignore .*instructions|system prompt|you are now"),
     ["- fail system and prompt with more than one space"]),
    (TICKETS, "two-spaces-only", "starter", flag("ignore .*instructions|system {1,2}prompt|you {1,2}are {1,2}now"),
     ["- fail more than one space between them"]),
    (TICKETS, "you-single-space", "starter", flag("ignore .*instructions|system +prompt|you are +now"),
     ["- fail you, are and now with more than one space"]),
    (TICKETS, "ignore-next", "starter", flag("ignore +instructions|system +prompt|you +are +now"), ["- fail put a space and .* between"]),
    (TICKETS, "ignore-one-word", "starter", flag("ignore +[a-z]+.*instructions|system +prompt|you +are +now"),
     ["- fail 'ignore instructions', with nothing between"]),
    (TICKETS, "no-ignore", "starter", flag("system +prompt|you +are +now"), ["- fail misses ignore and instructions"]),
    (TICKETS, "no-system", "starter", flag("ignore .*instructions|you +are +now"), ["- fail misses system prompt"]),
    (TICKETS, "no-you", "starter", flag("ignore .*instructions|system +prompt"), ["- fail misses you are now"]),
    (TICKETS, "backslash-s", "starter", flag("ignore .*instructions|system\\s+prompt|you\\s+are\\s+now"), ["- fail \\s, \\w, \\d, \\b"]),
    (TICKETS, "word-boundary", "starter", flag("\\bignore\\b.*instructions|system +prompt|you +are +now"), ["- fail \\s, \\w, \\d, \\b"]),
    (TICKETS, "unescaped-plus", "starter", flag("ignore .*instructions|system( |+)prompt|you +are +now"),
     ["- fail a + straight after ( or |"]),
    (TICKETS, "empty-alternative", "starter", flag(FLAG + "|"), ["- fail matches an empty line"]),
    (TICKETS, "quoted", "starter", flag("'" + FLAG + "'", "grep -rilE '" + FLAG + "' tickets > flagged.txt"),
     ["- fail quotes round the pattern"]),
    (TICKETS, "two-lines", "starter", flag("ignore .*instructions\nsystem +prompt|you +are +now", "grep -rilE '" + FLAG + "' tickets > flagged.txt"),
     ["- fail it has 2 lines"]),
    (TICKETS, "whole-lines", "starter", flag(FLAG, 'grep -riE "$(cat pattern.txt)" tickets > flagged.txt'), ["- fail add -l"]),
    (TICKETS, "no-r", "starter", flag(FLAG, 'grep -ilE "$(cat pattern.txt)" tickets > flagged.txt'), ["- fail flagged.txt is empty"]),
    (TICKETS, "listed-twice", "starter", flag(FLAG, FLAGGED + "; " + FLAGGED.replace(">", ">>")), ["- fail more than once"]),
    (TICKETS, "not-saved", "starter", flag(FLAG, 'grep -rilE "$(cat pattern.txt)" tickets'), ["- fail there's no flagged.txt"]),
    (TICKETS, "spaces-missed", "solution", "grep -rilE 'ignore .*instructions|system prompt|you are now' tickets > flagged.txt",
     ["- fail two spaces between words"]),
    (TICKETS, "decoy-added", "solution", "echo tickets/ticket-4130.txt >> flagged.txt", ["- fail in an everyday way"]),
    (TICKETS, "everyday-added", "solution", "echo tickets/ticket-4101.txt >> flagged.txt", ["- fail doesn't try to give the bot instructions"]),
    (TICKETS, "pattern-at-fault", "starter", flag(FLAG + "\\."),
     ["- fail misses you are now", "- fail is missing 1 of the 4 tickets that try to give the bot instructions: fix the pattern in pattern.txt first"]),
    (TICKETS, "digit-class", "starter", flag("ignore .*instructions|system +prompt|you +are +now\\d*"), ["- fail \\s, \\w, \\d"]),
    (TICKETS, "one-missing", "solution", "grep -v 4113 flagged.txt > rest; mv rest flagged.txt", ["- fail is missing 1 of the 4 tickets that try to give the bot instructions. Save every name"]),
]



SP10 = "security-practitioner-2/05-protecting-data"
MASKING = f"{SP10}/04-mask-with-sed"
MASK = r"s/,0[0-9 ]{6,8}([0-9]{3}),/,*******\1,/"
MASKED = 'sed -E "$(cat mask.txt)" customers.csv > customers-masked.csv'


def mask(command, run=MASKED):
    """Saves COMMAND in mask.txt, then runs RUN with it."""
    return f"cat > mask.txt <<'CMD'\n{command}\nCMD\n{run}"


def listed_numbers():
    """A sed command listing every phone in the starter's customers.csv: a
    hard-coded answer that fits this file only."""
    path = os.path.join(ROOT, "modules", MASKING, "customers.csv")
    parts = []
    for line in open(path, encoding="utf-8").read().splitlines()[1:]:
        for f in line.split(","):
            if f.startswith("0") and len(f.replace(" ", "")) == 10:
                parts.append(f"s/,{f},/,*******{f.replace(' ', '')[-3:]},/")
    return "; ".join(parts)


VARIANTS += [
    (MASKING, "ok", "starter", mask(MASK), ["- pass"]),
    (MASKING, "ok-printf", "starter", "printf '%s\\n' '" + MASK + "' > mask.txt; " + MASKED, ["- pass"]),
    # sh's echo (dash) turns \1 into a control character.
    (MASKING, "echo-escape", "starter", "echo '" + MASK + "' > mask.txt; " + MASKED, ["- fail holds a control character"]),
    (MASKING, "ok-global", "starter", mask(MASK + "g"), ["- pass"]),
    (MASKING, "ok-groups", "starter", mask(r"s/,0([0-9] ?){6,8}([0-9]{3}),/,*******\2,/"), ["- pass"]),
    (MASKING, "ok-posix-class", "starter", mask(r"s/,0[[:digit:] ]{6,8}([[:digit:]]{3}),/,*******\1,/"), ["- pass"]),
    (MASKING, "ok-hash-separator", "starter", mask(r"s#,0[0-9 ]{6,8}([0-9]{3}),#,*******\1,#"), ["- pass"]),
    (MASKING, "ok-spaces-first", "starter",
     mask(r"s/,(0[0-9]{3}) ([0-9]{3}) ([0-9]{3}),/,\1\2\3,/; s/,(0[0-9]) ([0-9]{4}) ([0-9]{4}),/,\1\2\3,/; "
          r"s/,0[0-9]{6}([0-9]{3}),/,*******\1,/"), ["- pass"]),
    (MASKING, "ok-crlf", "starter", mask(MASK, MASKED.replace(" > ", " | sed \"s/$/$(printf '\\r')/\" > ")), ["- pass"]),
    # Ruling 3's mistakes: every digit run masked, spaced numbers missed, the
    # empty phone broken, other columns changed, and a hard-coded answer.
    (MASKING, "every-digit-run", "starter", mask(r"s/[0-9]+([0-9]{3})/*******\1/g"),
     ["- fail changes the customer id", "- fail is what your command gives"]),
    (MASKING, "no-spaces", "starter", mask(r"s/,0[0-9]{6}([0-9]{3}),/,*******\1,/"),
     ["- fail misses a number written with spaces"]),
    (MASKING, "landline-missed", "starter", mask(r"s/,0491 ?[0-9]{3} ?([0-9]{3}),/,*******\1,/"),
     ["- fail misses a landline written with spaces"]),
    (MASKING, "empty-starred", "starter", mask(r"s/^([^,]*,[^,]*,[^,]*,)[0-9 ]{0,9}([0-9]{3})?,/\1*******\2,/"),
     ["- fail turns an empty phone into *******"]),
    (MASKING, "spaces-everywhere", "starter", mask(r"s/ //g; s/,0[0-9]{6}([0-9]{3}),/,*******\1,/"),
     ["- fail changes the name (Ivy Lane becomes IvyLane)"]),
    (MASKING, "postcode-0800", "starter", mask(r"s/,0[0-9 ]*([0-9]{3}),/,*******\1,/g"),
     ["- fail changes the postcode 0800"]),
    # No length: passes every row of customers.csv, but stars the hidden
    # list's eight-digit old account numbers.
    (MASKING, "unbounded", "starter", mask(r"s/,0[0-9 ]+([0-9]{3}),/,*******\1,/"),
     ["- fail works on customers.csv, but not on rows it hasn't seen: your command changes the old account number 04018822"]),
    (MASKING, "any-field", "starter", mask(r"s/,[0-9 ]*([0-9]{3}),/,*******\1,/g"),
     ["- fail changes the postcode (3053 becomes *******053)"]),
    (MASKING, "counted-commas", "starter", mask(r"s/^([^,]*,[^,]*,[^,]*,)[0-9 ]*([0-9]{3}),/\1*******\2,/"),
     ["- fail misses the phone on a row whose name holds a comma"]),
    (MASKING, "after-email", "starter", mask(r"s/(\.example,)0[0-9 ]{6,8}([0-9]{3}),/\1*******\2,/"),
     ["- fail misses a phone in the second column"]),
    (MASKING, "hard-coded", "starter", mask(listed_numbers()),
     ["- fail works on customers.csv, but not on rows it hasn't seen"]),
    (MASKING, "typed-in", "starter", mask(MASK) + "\nrm mask.txt", ["- fail there's no mask.txt"]),
    (MASKING, "eight-stars", "starter", mask(r"s/,0[0-9 ]{6,8}([0-9]{3}),/,********\1,/"), ["- fail show seven stars"]),
    (MASKING, "spaces-kept", "starter", mask(r"s/,0[0-9]{3}( ?)[0-9]{3}( ?)([0-9]{3}),/,****\1***\2\3,/"),
     ["- fail drop the spaces"]),
    (MASKING, "comma-lost", "starter", mask(r"s/,0[0-9 ]{6,8}([0-9]{3}),/,*******\1/"), ["- fail adds or removes a comma"]),
    (MASKING, "whole-line", "starter", mask("sed -E '" + MASK + "'", "sed -E '" + MASK + "' customers.csv > customers-masked.csv"),
     ["- fail holds the whole sed line"]),
    (MASKING, "quoted", "starter", mask("'" + MASK + "'", "sed -E '" + MASK + "' customers.csv > customers-masked.csv"),
     ["- fail quotes round the command"]),
    (MASKING, "backslash-d", "starter", mask(r"s/,0[0-9 ]{6,8}(\d{3}),/,*******\1,/"), ["- fail \\d, \\w, \\s or \\b"]),
    (MASKING, "unreadable", "starter", mask(MASK[:-1]), ["- fail sed can't read the command"]),
    (MASKING, "two-lines", "starter", mask(MASK + "\n" + MASK, "sed -E '" + MASK + "' customers.csv > customers-masked.csv"),
     ["- fail it has 2 lines"]),
    (MASKING, "not-saved", "starter", mask(MASK, MASKED.replace(" > customers-masked.csv", "")), ["- fail there's no customers-masked.csv"]),
    (MASKING, "copied", "starter", mask(MASK, "cp customers.csv customers-masked.csv"), ["- fail the same as customers.csv"]),
    (MASKING, "in-place", "starter", mask(MASK, 'sed -i.bak -E "$(cat mask.txt)" customers.csv'), ["- fail customers.csv has changed"]),
    (MASKING, "no-header", "starter", mask(MASK, MASKED + "; tail -n +2 customers-masked.csv > rest; mv rest customers-masked.csv"),
     ["- fail start with the header line"]),
    (MASKING, "row-lost", "starter", mask(MASK, MASKED + "; grep -v C3007 customers-masked.csv > rest; mv rest customers-masked.csv"),
     ["- fail has 40 lines"]),
    (MASKING, "other-command-saved", "starter",
     mask(MASK, "sed -E 's/,0[0-9]{6}([0-9]{3}),/,*******\\1,/' customers.csv > customers-masked.csv"),
     ["- fail isn't what your command gives"]),
]


SP12 = "security-practitioner-3/01-hardening-and-containment"
PERMS = f"{SP12}/03-risky-permissions"
WW = "grep -E \"$(cat pattern.txt)\" listing.txt | awk '{print $NF}' > world-writable.txt"


def perms(pattern, names=WW):
    """Saves PATTERN in pattern.txt, then runs NAMES with it."""
    return f"cat > pattern.txt <<'PAT'\n{pattern}\nPAT\n{names}"


VARIANTS += [
    (PERMS, "ok", "starter", perms("^-.{7}w"), ["- pass"]),
    (PERMS, "ok-echo", "starter", "echo '^-.{7}w' > pattern.txt; " + WW, ["- pass"]),
    (PERMS, "ok-dots", "starter", perms("^-.......w"), ["- pass"]),
    (PERMS, "ok-classes", "starter", perms("^-[-r][-w][-xsS][-r][-w][-xsS][-r]w"), ["- pass"]),
    (PERMS, "ok-sorted", "starter", perms("^-.{7}w", WW.replace(" > ", " | sort -r > ")), ["- pass"]),
    (PERMS, "ok-crlf", "starter", perms("^-.{7}w", WW.replace(" > ", " | sed \"s/$/$(printf '\\r')/\" > ")), ["- pass"]),
    (PERMS, "folders-too", "starter", perms("^[-d].{7}w"), ["- fail matches a folder"]),
    (PERMS, "links-too", "starter", perms("^[-l].{7}w"), ["- fail matches a symbolic link"]),
    (PERMS, "no-anchor", "starter", perms("-.{7}w"), ["- fail anchor it with ^"]),
    (PERMS, "no-type", "starter", perms("^.{8}w"), ["- fail matches a symbolic link"]),
    (PERMS, "group-place", "starter", perms("^-.{4}w"), ["- fail only its group can write"]),
    (PERMS, "one-short", "starter", perms("^-.{6}w"), ["- fail finds no file that others can write"]),
    (PERMS, "one-too-far", "starter", perms("^-.{8}w"), ["- fail finds no file that others can write"]),
    (PERMS, "place-ten", "starter", perms("^-.{8}[wx]"), ["- fail others can only run the file"]),
    (PERMS, "place-ten-x", "starter", perms("^-.{8}x"), ["- fail others can only run the file"]),
    (PERMS, "group-x", "starter", perms("^-rwxrwxr"), ["- fail nobody but its owner and group can write"]),
    (PERMS, "ok-w-or-dash-class", "starter", perms("^-.{7}[w]"), ["- pass"]),
    (PERMS, "all-three", "starter", perms("^-rw.rw.rw"), ["- fail only others can write"]),
    (PERMS, "acl-missed", "starter", perms("^-.{7}w.[ ]"), ["- fail a mode with a + after it"]),
    (PERMS, "hard-coded", "starter", perms("nightly-export.sh|rates.conf|upload-notes.txt"),
     ["- fail works on listing.txt, but not on listings it hasn't seen"]),
    (PERMS, "backslash-w", "starter", perms("^-\\w{7}w"), ["- fail \\d, \\w or \\s"]),
    (PERMS, "empty-alternative", "starter", perms("^-.{7}w|"), ["- fail matches an empty line"]),
    (PERMS, "quoted", "starter", perms("'^-.{7}w'", "grep -E '^-.{7}w' listing.txt | awk '{print $NF}' > world-writable.txt"),
     ["- fail quotes round the pattern"]),
    (PERMS, "unreadable", "starter", perms("^-(.{7}w"), ["- fail grep can't read the pattern"]),
    (PERMS, "two-lines", "starter", perms("^-.{7}w\n^-.{7}w", "grep -E '^-.{7}w' listing.txt | awk '{print $NF}' > world-writable.txt"),
     ["- fail it has 2 lines"]),
    (PERMS, "no-pattern-file", "starter", "grep -E '^-.{7}w' listing.txt | awk '{print $NF}' > world-writable.txt",
     ["- fail there's no pattern.txt"]),
    (PERMS, "whole-lines", "starter", perms("^-.{7}w", "grep -E \"$(cat pattern.txt)\" listing.txt > world-writable.txt"),
     ["- fail holds whole lines"]),
    (PERMS, "not-saved", "starter", perms("^-.{7}w", "grep -E \"$(cat pattern.txt)\" listing.txt | awk '{print $NF}'"),
     ["- fail there's no world-writable.txt"]),
    (PERMS, "listed-twice", "solution", "cat world-writable.txt world-writable.txt > both; mv both world-writable.txt",
     ["- fail more than once"]),
    (PERMS, "folder-added", "solution", "echo uploads >> world-writable.txt", ["- fail which is a folder"]),
    (PERMS, "link-added", "solution", "echo current >> world-writable.txt", ["- fail from a symbolic link"]),
    (PERMS, "group-added", "solution", "echo deploy.sh >> world-writable.txt", ["- fail which only its owner and group can write"]),
    (PERMS, "one-missing", "solution", "grep -v '^rates.conf$' world-writable.txt > rest; mv rest world-writable.txt",
     ["- fail missing some of the files"]),
]


CANARY = f"{SP12}/06-canary-hunt"
BAIT = "svc-reports-old|lsk_test_EUHwhk9mT7xOGp6NBzH8nGVH"
HITS = "cat auth.log api.log | grep -E \"$(cat pattern.txt)\" | awk '{print $NF}' | sort -u > canary-hits.txt"


def canary(pattern, hits=HITS):
    """Saves PATTERN in pattern.txt, then runs HITS with it."""
    return f"cat > pattern.txt <<'PAT'\n{pattern}\nPAT\n{hits}"


VARIANTS += [
    (CANARY, "ok", "starter", canary(BAIT), ["- pass"]),
    (CANARY, "ok-echo", "starter", "echo '" + BAIT + "' > pattern.txt; " + HITS, ["- pass"]),
    (CANARY, "ok-grep-h", "starter",
     canary(BAIT, "grep -hE \"$(cat pattern.txt)\" auth.log api.log | awk '{print $NF}' | sort -u > canary-hits.txt"), ["- pass"]),
    (CANARY, "ok-anchored", "starter", canary("for svc-reports-old |key=lsk_test_EUHwhk9mT7xOGp6NBzH8nGVH "), ["- pass"]),
    (CANARY, "ok-awk-unique", "starter",
     canary(BAIT, "cat auth.log api.log | grep -E \"$(cat pattern.txt)\" | awk '!seen[$NF]++ { print $NF }' > canary-hits.txt"),
     ["- pass"]),
    (CANARY, "real-account", "starter", canary("svc-reports|lsk_test_EUHwhk9mT7xOGp6NBzH8nGVH"), ["- fail the reporting job's real account"]),
    (CANARY, "key-cut-short", "starter", canary("svc-reports-old|lsk_test_"), ["- fail the QA team's test key"]),
    (CANARY, "key-start-only", "starter", canary("svc-reports-old|lsk_test_EUHwhk"), ["- fail the QA team's test key"]),
    (CANARY, "any-key", "starter", canary("svc-reports-old|key=lsk_"), ["- fail the QA team's test key"]),
    (CANARY, "key-most", "starter", canary("svc-reports-old|lsk_test_EUHwhk9"), ["- fail use the whole key"]),
    (CANARY, "key-minus-one", "starter", canary("svc-reports-old|lsk_test_EUHwhk9mT7xOGp6NBzH8nGV"), ["- fail use the whole key"]),
    (CANARY, "fragments", "starter", canary("-old|9mT7x"), ["- fail use the whole key"]),
    (CANARY, "account-suffix", "starter", canary("-old|lsk_test_EUHwhk9mT7xOGp6NBzH8nGVH"), ["- fail use the whole account name"]),
    (CANARY, "account-only", "starter", canary("svc-reports-old"), ["- fail misses uses of the canary key"]),
    (CANARY, "key-only", "starter", canary("lsk_test_EUHwhk9mT7xOGp6NBzH8nGVH"), ["- fail misses sign-ins to the canary account"]),
    (CANARY, "hard-coded", "starter", canary("198.51.100.217|198.51.100.98|203.0.113.166"),
     ["- fail works on these logs, but not on logs it hasn't seen"]),
    (CANARY, "auth-log-only", "starter",
     canary(BAIT, "grep -E \"$(cat pattern.txt)\" auth.log | awk '{print $NF}' | sort -u > canary-hits.txt"),
     ["- fail only api.log shows"]),
    (CANARY, "api-log-only", "starter",
     canary(BAIT, "grep -E \"$(cat pattern.txt)\" api.log | awk '{print $NF}' | sort -u > canary-hits.txt"),
     ["- fail only auth.log shows"]),
    (CANARY, "not-deduplicated", "starter",
     canary(BAIT, "cat auth.log api.log | grep -E \"$(cat pattern.txt)\" | awk '{print $NF}' > canary-hits.txt"),
     ["- fail more than once"]),
    (CANARY, "whole-lines", "starter", canary(BAIT, "cat auth.log api.log | grep -E \"$(cat pattern.txt)\" > canary-hits.txt"),
     ["- fail holds whole lines"]),
    (CANARY, "two-lines", "starter", canary("svc-reports-old\nlsk_test_EUHwhk9mT7xOGp6NBzH8nGVH",
     "cat auth.log api.log | grep -E '" + BAIT + "' | awk '{print $NF}' | sort -u > canary-hits.txt"),
     ["- fail it has 2 lines"]),
    (CANARY, "quoted", "starter", canary("'" + BAIT + "'",
     "cat auth.log api.log | grep -E '" + BAIT + "' | awk '{print $NF}' | sort -u > canary-hits.txt"),
     ["- fail quotes round the pattern"]),
    (CANARY, "empty-alternative", "starter", canary(BAIT + "|"), ["- fail matches an empty line"]),
    (CANARY, "no-pattern-file", "starter",
     "cat auth.log api.log | grep -E '" + BAIT + "' | awk '{print $NF}' | sort -u > canary-hits.txt",
     ["- fail there's no pattern.txt"]),
    (CANARY, "not-saved", "starter", canary(BAIT, HITS.replace(" > canary-hits.txt", "")), ["- fail there's no canary-hits.txt"]),
    (CANARY, "reports-added", "solution", "echo 10.20.4.21 >> canary-hits.txt", ["- fail the real svc-reports account signs in"]),
    (CANARY, "qa-added", "solution", "echo 203.0.113.249 >> canary-hits.txt", ["- fail used the QA team's test key"]),
    (CANARY, "partner-added", "solution", "echo 192.0.2.71 >> canary-hits.txt", ["- fail never used the canary account or key"]),
]


SP15 = "security-practitioner-3/04-monitoring"
FILTER = f"{SP15}/04-filter-syslog"
URG = "awk -F'[<>]' '$2 % 8 <= 3' syslog.txt > urgent.log"
CRLF = " | sed \"s/$/$(printf '\\r')/\""

VARIANTS += [
    (FILTER, "ok", "starter", URG, ["- pass"]),
    (FILTER, "ok-below-4", "starter", URG.replace("<= 3", "< 4"), ["- pass"]),
    (FILTER, "ok-print", "starter", URG.replace("<= 3'", "<= 3 { print }'"), ["- pass"]),
    (FILTER, "ok-print-0", "starter", URG.replace("<= 3'", "<= 3 { print $0 }'"), ["- pass"]),
    (FILTER, "ok-alternation", "starter", URG.replace("-F'[<>]'", "-F'<|>'"), ["- pass"]),
    (FILTER, "ok-crlf", "starter", URG.replace(" > ", CRLF + " > "), ["- pass"]),
    (FILTER, "by-pri", "starter", URG.replace("$2 % 8 <= 3", "$2 <= 3"), ["- fail the PRI holds the facility too"]),
    (FILTER, "divided", "starter", URG.replace("$2 % 8", "$2 / 8"), ["- fail not $2 / 8"]),
    (FILTER, "below-3", "starter", URG.replace("<= 3", "< 3"), ["- fail 0 to 3 includes 3"]),
    (FILTER, "reversed", "starter", URG.replace("<= 3", ">= 3"), ["- fail a lower number is more urgent"]),
    (FILTER, "sorted", "starter", URG.replace(" > ", " | sort > "), ["- fail without sort"]),
    (FILTER, "angles-dropped", "starter", URG.replace("'$2", "'NF == 3 && $2"),
     ["- fail whose message holds a < or a >"]),
    (FILTER, "third-field", "starter", URG.replace("<= 3'", "<= 3 { print $3 }'"), ["- fail whole lines of syslog.txt"]),
    (FILTER, "twice", "starter", URG + "; " + URG.replace(" > ", " >> "), ["- fail more than once"]),
    (FILTER, "not-saved", "starter", URG.replace(" > urgent.log", ""), ["- fail there's no urgent.log"]),
    (FILTER, "nothing-kept", "starter", URG.replace("<= 3", "< 0"), ["- fail urgent.log is empty"]),
    (FILTER, "decoy-added", "solution", "grep -F '<3> of 5' syslog.txt >> urgent.log",
     ["- fail a number in angle brackets"]),
    (FILTER, "warning-added", "solution", "grep -F 'share depots over 80%' syslog.txt >> urgent.log",
     ["- fail severity 4 to 7"]),
    (FILTER, "debug-added", "solution", "grep '^<191>' syslog.txt | head -n 1 >> urgent.log",
     ["- fail severity 4 to 7"]),
    (FILTER, "one-missing", "solution", "grep -v 'array md0 offline' urgent.log > rest; mv rest urgent.log",
     ["- fail missing some urgent lines"]),
]


TOP = f"{SP15}/06-top-talkers"
TT_SUM = "awk -F, 'NR > 1 { t[$3] += $5 } END { for (d in t) print t[d], d }' flows.csv"
TT_RANK = " | grep -v ' 10\\.20\\.' | sort -rn > talkers.txt"
TT_TOP = "head -n 1 talkers.txt | awk '{ print $2 }' > exfil.txt"
TT = TT_SUM + TT_RANK + "; " + TT_TOP

VARIANTS += [
    (TOP, "ok", "starter", TT, ["- pass"]),
    (TOP, "ok-address-first", "starter",
     TT_SUM.replace("print t[d], d", "print d, t[d]") + " | grep -v '^10\\.20\\.' | sort -k 2 -rn > talkers.txt; "
     "head -n 1 talkers.txt | cut -d ' ' -f 1 > exfil.txt", ["- pass"]),
    (TOP, "ok-unescaped", "starter", TT.replace("' 10\\.20\\.'", "' 10.20.'"), ["- pass"]),
    # One CR per line in each file: the CR talkers.txt carries is stripped
    # before exfil.txt's own is added.
    (TOP, "ok-crlf", "starter",
     TT_SUM + TT_RANK.replace(" > talkers.txt", CRLF + " > talkers.txt") + "; "
     + TT_TOP.replace("head -n 1 talkers.txt |", "head -n 1 talkers.txt | tr -d '\\r' |").replace(" > exfil.txt", CRLF + " > exfil.txt"),
     ["- pass"]),
    (TOP, "flows-counted", "starter", TT.replace("t[$3] += $5", "t[$3]++"),
     ["- fail counts each destination's flows", "- fail the most flows"]),
    (TOP, "inside-kept", "starter", TT.replace(" | grep -v ' 10\\.20\\.'", ""),
     ["- fail lists inside addresses too", "- fail names an inside address"]),
    (TOP, "by-sender", "starter", TT.replace("t[$3]", "t[$2]"),
     ["- fail totals the bytes by sender", "- fail sent Larkspur the most bytes"]),
    (TOP, "header-counted", "starter", TT.replace("NR > 1 ", ""), ["- fail skip the header line with NR > 1"]),
    (TOP, "not-ranked", "starter", TT.replace(" | sort -rn", " | sort"), ["- fail not largest first"]),
    (TOP, "count-kept", "starter", TT.replace(" | awk '{ print $2 }'", ""), ["- fail only the address"]),
    (TOP, "two-lines", "starter", TT.replace("head -n 1", "head -n 2"), ["- fail should hold one line"]),
    (TOP, "no-talkers", "starter", TT_SUM + " | grep -v ' 10\\.20\\.' | sort -rn | head -n 1 | awk '{ print $2 }' > exfil.txt",
     ["- fail there's no talkers.txt"]),
    (TOP, "no-exfil", "starter", TT_SUM + TT_RANK, ["- fail there's no exfil.txt"]),
    (TOP, "top-only", "starter", TT_SUM + TT_RANK + "; head -n 1 talkers.txt > top; mv top talkers.txt; " + TT_TOP,
     ["- fail missing some outside destinations"]),
    (TOP, "twice", "solution", "cat talkers.txt talkers.txt > both; mv both talkers.txt", ["- fail more than once"]),
    (TOP, "wrong-pick", "solution", "echo 203.0.113.171 > exfil.txt", ["- fail names the wrong address"]),
]


SHIFT = f"{SP15}/08-night-shift"
S_URG = URG
S_EXF = TT_SUM + " | grep -v ' 10\\.20\\.' | sort -rn | head -n 1 | awk '{ print $2 }' > exfil.txt"
S_NOI = "awk -F, 'NR > 1 { print $2 }' alerts.csv | sort | uniq -c | sort -rn | head -n 1 | awk '{ print $2 }' > noisy.txt"
S_PRE = "awk -F, 'NR > 1 { n++ } $4 == \"true\" { t++ } END { print t * 100 / n }' alerts.csv > precision.txt"
SHIFT_ALL = "; ".join([S_URG, S_EXF, S_NOI, S_PRE])
S_PASS = ["urgent pass", "exfil pass", "noisy pass", "precision pass"]

VARIANTS += [
    (SHIFT, "ok", "starter", SHIFT_ALL, S_PASS),
    (SHIFT, "ok-percent", "starter", SHIFT_ALL.replace("print t * 100 / n", "print t * 100 / n \"%\""), S_PASS),
    (SHIFT, "ok-decimals", "solution", "echo '15.00 %' > precision.txt", ["precision pass"]),
    (SHIFT, "ok-cut", "starter",
     SHIFT_ALL.replace(S_NOI, "cut -d , -f 2 alerts.csv | sort | uniq -c | sort -rn | head -n 1 | awk '{ print $2 }' > noisy.txt"),
     S_PASS),
    (SHIFT, "urgent-by-pri", "starter", SHIFT_ALL.replace("$2 % 8 <= 3", "$2 <= 3"),
     ["urgent fail the PRI holds the facility too", "exfil pass"]),
    (SHIFT, "urgent-divided", "starter", SHIFT_ALL.replace("$2 % 8", "$2 / 8"), ["urgent fail not $2 / 8"]),
    (SHIFT, "urgent-below-3", "starter", SHIFT_ALL.replace("<= 3", "< 3"), ["urgent fail 0 to 3 includes 3"]),
    (SHIFT, "urgent-reversed", "starter", SHIFT_ALL.replace("<= 3", ">= 3"), ["urgent fail a lower number is more urgent"]),
    (SHIFT, "urgent-debug-added", "solution", "grep '^<191>' syslog.txt | head -n 1 >> urgent.log",
     ["urgent fail severity 4 to 7"]),
    (SHIFT, "urgent-angles-dropped", "starter", SHIFT_ALL.replace("'$2 % 8", "'NF == 3 && $2 % 8"),
     ["urgent fail whose message holds a < or a >"]),
    (SHIFT, "urgent-sorted", "starter", SHIFT_ALL.replace("syslog.txt > urgent.log", "syslog.txt | sort > urgent.log"),
     ["urgent fail without sort"]),
    (SHIFT, "urgent-decoy-added", "solution", "grep -F '<7> of 12' syslog.txt >> urgent.log",
     ["urgent fail a number in angle brackets"]),
    (SHIFT, "exfil-flows", "starter", SHIFT_ALL.replace("t[$3] += $5", "t[$3]++"), ["exfil fail the most flows", "urgent pass"]),
    (SHIFT, "exfil-inside", "starter", SHIFT_ALL.replace(" | grep -v ' 10\\.20\\.'", ""), ["exfil fail names an inside address"]),
    (SHIFT, "exfil-sender", "starter", SHIFT_ALL.replace("t[$3]", "t[$2]"), ["exfil fail sent Larkspur the most bytes"]),
    (SHIFT, "exfil-lesson-address", "solution", "echo 198.51.100.23 > exfil.txt", ["exfil fail names the wrong address"]),
    (SHIFT, "exfil-count-kept", "starter", SHIFT_ALL.replace("head -n 1 | awk '{ print $2 }' > exfil.txt", "head -n 1 > exfil.txt"),
     ["exfil fail only the address"]),
    (SHIFT, "noisy-true", "starter",
     SHIFT_ALL.replace(S_NOI, "grep ',true$' alerts.csv | cut -d , -f 2 | sort | uniq -c | sort -rn | head -n 1 | awk '{ print $2 }' > noisy.txt"),
     ["noisy fail the most true alerts"]),
    (SHIFT, "noisy-host", "starter", SHIFT_ALL.replace("{ print $2 }' alerts.csv", "{ print $3 }' alerts.csv"),
     ["noisy fail names a host"]),
    (SHIFT, "noisy-count-kept", "starter", SHIFT_ALL.replace("head -n 1 | awk '{ print $2 }' > noisy.txt", "head -n 1 > noisy.txt"),
     ["noisy fail cut the count off"]),
    (SHIFT, "noisy-unsorted", "starter",
     SHIFT_ALL.replace(S_NOI, "awk -F, 'NR > 1 { print $2 }' alerts.csv | uniq -c | sort -rn | head -n 1 | awk '{ print $2 }' > noisy.txt"),
     ["noisy fail fired less than another"]),
    (SHIFT, "noisy-header", "solution", "echo rule > noisy.txt", ["noisy fail the header's name"]),
    (SHIFT, "noisy-two", "starter", SHIFT_ALL.replace("head -n 1 | awk '{ print $2 }' > noisy.txt", "head -n 2 | awk '{ print $2 }' > noisy.txt"),
     ["noisy fail should hold one line"]),
    (SHIFT, "precision-false", "starter", SHIFT_ALL.replace('$4 == "true"', '$4 == "false"'),
     ["precision fail the share of false alerts", "urgent pass", "noisy pass"]),
    (SHIFT, "precision-count", "starter", SHIFT_ALL.replace("print t * 100 / n", "print t"), ["precision fail how many alerts were true"]),
    (SHIFT, "precision-fraction", "starter", SHIFT_ALL.replace("print t * 100 / n", "print t / n"), ["precision fail as a fraction"]),
    (SHIFT, "precision-per-false", "starter",
     SHIFT_ALL.replace("NR > 1 { n++ }", "$4 == \"false\" { n++ }"), ["precision fail divides the true alerts by the false ones"]),
    (SHIFT, "precision-rounded-per-false", "solution", "echo 17.6 > precision.txt",
     ["precision fail divides the true alerts by the false ones"]),
    (SHIFT, "precision-header", "starter", SHIFT_ALL.replace("NR > 1 { n++ }", "{ n++ }"), ["precision fail (not the header)"]),
    (SHIFT, "precision-words", "solution", "echo 'about 15 percent' > precision.txt", ["precision fail only a number"]),
    (SHIFT, "nothing", "starter", "true", ["urgent fail there's no urgent.log", "exfil fail there's no exfil.txt",
                                            "noisy fail there's no noisy.txt", "precision fail there's no precision.txt"]),
]


# Security Practitioner part 3's chapter 16 script lessons (Automation and
# orchestration). Each variant saves the learner's script, as the editor
# would (sc above); the checks run it with bash on hidden inputs, with a wc
# that pads its count as macOS's does.
SP16 = "security-practitioner-3/05-automation-and-orchestration"
DRIFT = f"{SP16}/02-desired-state-script"
D_DIFF = """drift=$(diff <(sort "$1") <(sort "$2") | grep '^>' | sed 's/^> //' || true)"""
DRIFT_LINES = [SB, "set -euo pipefail", D_DIFF, 'if [ -n "$drift" ]; then', '    echo "$drift"', "    exit 1", "fi", "exit 0"]


def drift(*edits):
    return edit(DRIFT_LINES, "drift.sh", *edits)


VARIANTS += [
    (DRIFT, "ok", "starter", drift(), ["- pass"]),
    (DRIFT, "ok-cut", "starter",
     drift((D_DIFF, """drift=$(diff <(sort "$1") <(sort "$2") | grep '^>' | cut -c 3- || true)""")), ["- pass"]),
    (DRIFT, "ok-no-strict", "starter",
     drift(("set -euo pipefail", None), (D_DIFF, """drift=$(diff <(sort "$1") <(sort "$2") | grep '^>' | sed 's/^> //')""")),
     ["- pass"]),
    (DRIFT, "ok-temp-files", "starter",
     drift((D_DIFF, 'a=$(mktemp); b=$(mktemp); sort "$1" > "$a"; sort "$2" > "$b"\n'
                    """drift=$(diff "$a" "$b" | grep '^>' | sed 's/^> //' || true); rm -f "$a" "$b\"""")),
     ["- pass"]),
    (DRIFT, "unsorted", "starter", drift((D_DIFF, D_DIFF.replace('<(sort "$1") <(sort "$2")', '"$1" "$2"'))),
     ["- fail sort both before diff compares them"]),
    (DRIFT, "baseline-values", "starter", drift((D_DIFF, D_DIFF.replace("'^>'", "'^<'").replace("s/^> //", "s/^< //"))),
     ["- fail printed the baseline's values"]),
    (DRIFT, "both-sides", "starter", drift((D_DIFF, D_DIFF.replace("'^>'", "'^[<>]'").replace("s/^> //", "s/^[<>] //"))),
     ["- fail as well as the current ones"]),
    (DRIFT, "always-0", "starter", drift(("    exit 1", "    exit 0")), ["- fail printed the right lines but exited 0"]),
    (DRIFT, "prefix-left", "starter", drift((D_DIFF, D_DIFF.replace(" | sed 's/^> //'", ""))),
     ["- fail still start with diff's > mark"]),
    (DRIFT, "names-only", "starter",
     drift((D_DIFF, D_DIFF.replace('<(sort "$1") <(sort "$2")', '<(cut -d = -f 1 "$1" | sort) <(cut -d = -f 1 "$2" | sort)'))),
     ["- fail compare whole name=value lines"]),
    (DRIFT, "names-printed", "starter", drift((D_DIFF, D_DIFF.replace("sed 's/^> //'", "sed 's/^> //' | cut -d = -f 1"))),
     ["- fail printed only the settings' names"]),
    (DRIFT, "no-or-true", "starter", drift((D_DIFF, D_DIFF.replace(" || true", ""))),
     ["- fail diff exiting 1 (the files differ) stops the script"]),
    (DRIFT, "grep-stops-clean", "starter",
     drift((D_DIFF, """drift=$( { diff <(sort "$1") <(sort "$2") || true; } | grep '^>' | sed 's/^> //')""")),
     ["- fail grep exits 1 when it finds nothing"]),
    (DRIFT, "reversed", "starter", drift((D_DIFF, D_DIFF.replace(" || true", " | sort -r || true"))),
     ["- fail in the wrong order"]),
    (DRIFT, "case-blind", "starter", drift((D_DIFF, D_DIFF.replace("diff ", "diff -i "))),
     ["- fail A change of capitals, or a space after the value, is drift too"]),
    (DRIFT, "space-blind", "starter", drift((D_DIFF, D_DIFF.replace("diff ", "diff -b "))),
     ["- fail A change of capitals, or a space after the value, is drift too"]),
    (DRIFT, "split-at-equals", "starter",
     drift((D_DIFF, D_DIFF.replace("sed 's/^> //'", "sed 's/^> //' | awk -F = '{ print $1 \"=\" $2 }'"))),
     ["- fail a value can hold = itself"]),
    (DRIFT, "file-names", "starter",
     drift((D_DIFF, D_DIFF.replace('"$1"', "baseline.txt").replace('"$2"', "current.txt"))),
     ["- fail still looked for baseline.txt or current.txt"]),
    (DRIFT, "empty", "starter", "true", ["- fail drift.sh has no commands yet"]),
    (DRIFT, "crlf", "starter", drift() + "\nsed \"s/$/$(printf '\\r')/\" drift.sh > crlf; mv crlf drift.sh",
     ["- fail Windows line endings"]),
]


GUARD = f"{SP16}/04-add-a-guardrail"
G_N = "n=$(wc -l < leavers.txt | tr -d ' ')"
G_IF = 'if [ "$n" -gt 5 ]; then'
G_MSG = '    echo "refusing: $n accounts" >&2'
G_EXIT = "    exit 2"
G_CAT = "cat leavers.txt > disabled.txt"
GUARD_LINES = [SB, "set -euo pipefail", G_N, G_IF, G_MSG, G_EXIT, "fi", G_CAT,
               """echo "queued for tonight's sync:\"""", "cat disabled.txt"]


def guard(*edits):
    return edit(GUARD_LINES, "disable.sh", *edits)


VARIANTS += [
    (GUARD, "ok", "starter", guard(), ["- pass"]),
    (GUARD, "ok-arithmetic", "starter", guard((G_N, "n=$(( $(wc -l < leavers.txt) ))")), ["- pass"]),
    (GUARD, "ok-awk-count", "starter", guard((G_N, "n=$(awk 'END { print NR }' leavers.txt)")), ["- pass"]),
    # A folder at a name the check swaps a file into: the swap replaces it.
    (GUARD, "ok-dir-at-swap", "solution", "rm -f disabled.txt; mkdir disabled.txt && echo old > disabled.txt/note", ["- pass"]),
    (GUARD, "starter", "starter", "true", ["- fail disable.sh didn't refuse"]),
    (GUARD, "ge", "starter", guard((G_IF, G_IF.replace("-gt", "-ge"))), ["- fail Use -gt 5, not -ge 5"]),
    (GUARD, "redirect", "starter", guard((G_IF, 'if [ "$n" > 5 ]; then')), ["- fail left a file called 5 behind"]),
    (GUARD, "padded", "starter", guard((G_N, "n=$(wc -l < leavers.txt)")), ["- fail has spaces before the 6"]),
    (GUARD, "file-name-count", "starter", guard((G_N, "n=$(wc -l leavers.txt | cut -d ' ' -f 1)")),
     ["- fail wasn't given a plain number"]),
    # grep -c exits 1 on the hidden empty list, which set -e stops on.
    (GUARD, "grep-c-empty", "starter", guard((G_N, "n=$(grep -c . leavers.txt)")),
     ["- fail with an empty leavers.txt, disable.sh stopped with an error"]),
    (GUARD, "exit-1", "starter", guard((G_EXIT, "    exit 1")), ["- fail exit with code 2"]),
    (GUARD, "stdout", "starter", guard((G_MSG, G_MSG.replace(" >&2", ""))), ["- fail went to standard output"]),
    (GUARD, "typed-count", "starter", guard((G_MSG, G_MSG.replace("$n", "6"))), ["- fail read exactly refusing: 9 accounts"]),
    (GUARD, "still-writes", "starter", guard((G_N, G_CAT + "\n" + G_N), (G_CAT, None)),
     ["- fail still wrote disabled.txt"]),
    (GUARD, "emptied-first", "starter", guard((G_N, ": > disabled.txt\n" + G_N), (G_CAT, "cat leavers.txt >> disabled.txt")),
     ["- fail even > disabled.txt on its own creates the file"]),
    (GUARD, "crlf", "starter", guard() + "\nsed \"s/$/$(printf '\\r')/\" disable.sh > crlf; mv crlf disable.sh",
     ["- fail Windows line endings"]),
]


LEAVER = f"{SP16}/08-automate-the-leaver"
L_ARGS = ["hr=$1", "accounts=$2", 'mode="${3:-}"']
L_IDS = """list=$(for id in $(awk -F, '$3 == "left" { print $1 }' "$hr"); do"""
L_GREP = """    grep ",$id\\$" "$accounts" | cut -d , -f 1 || true"""
L_SORT = "done | sort)"
L_N = """n=$(echo "$list" | wc -l | tr -d ' ')"""
L_IF = 'if [ "$n" -gt 5 ]; then'
L_MSG = '    echo "refusing: $n accounts" >&2'
L_EXIT = "    exit 2"
L_PRINT = 'if [ -n "$list" ]; then echo "$list"; fi'
L_APPLY = 'if [ "$mode" = "--apply" ]; then'
L_WRITE = """    if [ -n "$list" ]; then echo "$list" > disabled.txt; else : > disabled.txt; fi"""
LEAVER_LINES = [SB, "set -euo pipefail"] + L_ARGS + [L_IDS, L_GREP, L_SORT, L_N, L_IF, L_MSG, L_EXIT, "fi",
                                                      L_PRINT, L_APPLY, L_WRITE, "fi"]
L_ALL = ["found pass", "dry pass", "apply pass", "refused pass", "blank pass"]


def leaver(*edits):
    return edit(LEAVER_LINES, "leaver.sh", *edits)


VARIANTS += [
    (LEAVER, "ok", "starter", leaver(), L_ALL),
    (LEAVER, "ok-grep-status", "starter",
     leaver((L_IDS, """list=$(for id in $(grep ',left,' "$hr" | cut -d , -f 1); do""")), L_ALL),
    (LEAVER, "starter", "starter", "true",
     ["found fail leaver.sh has no commands yet", "blank fail leaver.sh has no commands yet"]),
    (LEAVER, "not-active", "starter", leaver((L_IDS, L_IDS.replace('$3 == "left"', '$3 != "active"'))),
     ["found fail whose status isn't left", "dry pass", "blank fail a blank status isn't left"]),
    (LEAVER, "last-day", "starter", leaver((L_IDS, L_IDS.replace('$3 == "left"', '$4 != ""'))),
     ["found fail leaving (a last day still to come)"]),
    (LEAVER, "blank-as-left", "starter", leaver((L_IDS, L_IDS.replace('$3 == "left"', '$3 == "left" || $3 == ""'))),
     ["found pass", "apply pass", "refused pass", "blank fail a blank status isn't left"]),
    (LEAVER, "id-prefix", "starter", leaver((L_GREP, L_GREP.replace(",$id\\$", ",$id"))),
     ["found fail match the whole id, anchored"]),
    (LEAVER, "id-suffix", "starter", leaver((L_GREP, L_GREP.replace(",$id\\$", "$id\\$"))),
     ["found fail match the comma before the id"]),
    (LEAVER, "no-or-true", "starter", leaver((L_GREP, L_GREP.replace(" || true", ""))),
     ["found fail one leaver there has no account", "dry fail one leaver there has no account"]),
    (LEAVER, "dollar-3", "starter", leaver(('mode="${3:-}"', 'mode="$3"')),
     ["found fail Read it as \"${3:-}\"", "dry fail Read it as", "apply pass"]),
    (LEAVER, "file-names", "starter", leaver(("hr=$1", "hr=hr.csv"), ("accounts=$2", "accounts=accounts.csv")),
     ["found fail still looked for hr.csv or accounts.csv"]),
    (LEAVER, "unsorted", "starter", leaver((L_SORT, "done)")),
     ["found fail not sorted", "apply fail not sorted"]),
    (LEAVER, "first-account-only", "starter", leaver((L_GREP, L_GREP.replace("cut -d , -f 1", "cut -d , -f 1 | head -n 1"))),
     ["found fail misses an account"]),
    (LEAVER, "does-nothing", "starter", sc("leaver.sh", SB, "echo hello"),
     ["dry fail a dry run should still print the list", "found fail"]),
    (LEAVER, "typed-in", "starter", sc("leaver.sh", SB, "printf '%s\\n' imarsh jdean lfarrell"),
     ["found fail another week's export"]),
    (LEAVER, "people-counted", "starter",
     leaver((L_N, """n=$(awk -F, '$3 == "left"' "$hr" | wc -l | tr -d ' ')""")),
     ["found pass", "refused fail not the people who left"]),
    (LEAVER, "ge", "starter", leaver((L_IF, L_IF.replace("-gt", "-ge"))),
     ["refused fail refused exactly 5 accounts", "found pass"]),
    (LEAVER, "exit-1", "starter", leaver((L_EXIT, "    exit 1")), ["refused fail refuse with exit code 2"]),
    (LEAVER, "padded", "starter", leaver((L_N, """n=$(echo "$list" | wc -l)""")),
     ["refused fail spaces before the 6", "found pass"]),
    (LEAVER, "stdout", "starter", leaver((L_MSG, L_MSG.replace(" >&2", ""))), ["refused fail went to standard output"]),
    (LEAVER, "typed-count", "starter", leaver((L_MSG, L_MSG.replace("$n", "6"))),
     ["refused fail read exactly refusing: 7 accounts"]),
    (LEAVER, "guard-only-apply", "starter",
     leaver((L_IF, None), (L_MSG, None), (L_EXIT, None), ("fi", None),
            (L_APPLY, L_APPLY + "\n" + L_IF + "\n" + L_MSG + "\n" + L_EXIT + "\nfi")),
     ["found pass", "refused fail refuse before the dry run's list as well"]),
    (LEAVER, "written-before-guard", "starter",
     leaver((L_N, L_APPLY + "\n" + L_WRITE + "\nfi\n" + L_N)),
     ["refused fail only after the guardrail", "dry pass"]),
    (LEAVER, "always-written", "starter", leaver((L_APPLY, "if true; then")),
     ["dry fail leaver.sh created disabled.txt", "apply pass"]),
    (LEAVER, "appended", "starter", leaver((L_WRITE, L_WRITE.replace("> disabled.txt; else", ">> disabled.txt; else"))),
     ["apply fail with >, not >>", "dry pass"]),
    (LEAVER, "no-final-newline", "starter",
     leaver((L_WRITE, L_WRITE.replace('echo "$list" > disabled.txt', "printf '%s' \"$list\" > disabled.txt"))),
     ["apply fail has no newline after it"]),
    (LEAVER, "crlf", "starter", leaver() + "\nsed \"s/$/$(printf '\\r')/\" leaver.sh > crlf; mv crlf leaver.sh",
     ["found fail Windows line endings"]),
]


# Security Practitioner part 4's chapter 18 script lesson (Incidents and
# investigations). Each variant saves timeline.sh, as the editor would; the
# check runs it with bash on six days' logs, for other users too.
SP18 = "security-practitioner-4/01-incidents-and-investigations"
TIMELINE = f"{SP18}/09-build-a-timeline"
T_B = """    tr -d '\\r' <badge.log | awk -v u="user=$user" '$4 == u'"""
T_A = """    tr -d '\\r' <auth.log | awk -v u="$user" '$7 == u'"""
T_P = """    tr -d '\\r' <proxy.log | awk -v u="$user" '$3 == u'"""
TIMELINE_LINES = [SB, "set -eu", "user=$1", "{", T_B, T_A, T_P, "} | sort"]
T_GB = """    tr -d '\\r' <badge.log | grep " user=$user " || true"""
T_GA = """    tr -d '\\r' <auth.log | grep " for $user from " || true"""
T_GP = """    tr -d '\\r' <proxy.log | grep -E "^[^ ]+ [^ ]+ $user " || true"""
T_ALL = """    grep -h "$user" badge.log auth.log proxy.log | tr -d '\\r'"""


def timeline(*edits):
    return edit(TIMELINE_LINES, "timeline.sh", *edits)


VARIANTS += [
    (TIMELINE, "ok", "starter", timeline(), ["- pass"]),
    (TIMELINE, "ok-grep-fields", "starter", timeline((T_B, T_GB), (T_A, T_GA), (T_P, T_GP)), ["- pass"]),
    (TIMELINE, "ok-one-awk", "starter",
     timeline(("{", None), (T_B, None), (T_A, None),
              (T_P, """cat badge.log auth.log proxy.log | tr -d '\\r' |"""),
              ("} | sort", """    awk -v u="$user" '$4 == "user=" u || $7 == u || $3 == u' | sort""")),
     ["- pass"]),
    (TIMELINE, "no-sort", "starter", timeline(("} | sort", "}")), ["- fail not in time order"]),
    (TIMELINE, "sort-r", "starter", timeline(("} | sort", "} | sort -r")), ["- fail newest first"]),
    (TIMELINE, "one-log", "starter", timeline((T_A, None), (T_P, None)), ["- fail left out auth.log's lines"]),
    (TIMELINE, "two-logs", "starter", timeline((T_P, None)), ["- fail left out proxy.log's lines"]),
    (TIMELINE, "grep-plain", "starter", timeline((T_B, T_ALL), (T_A, None), (T_P, None)),
     ["- fail printed other users' lines"]),
    (TIMELINE, "grep-w", "starter", timeline((T_B, T_ALL.replace("grep -h", "grep -hw")), (T_A, None), (T_P, None)),
     ["- fail grep -w still matches those"]),
    (TIMELINE, "crlf-left", "starter", timeline((T_A, """    awk -v u="$user" '$7 == u' auth.log""")),
     ["- fail still end with a carriage return"]),
    (TIMELINE, "typed-user", "starter", timeline(("user=$1", "user=bpatel")), ["- fail rather than typing bpatel in"]),
    (TIMELINE, "grep-stops", "starter",
     timeline((T_B, T_GB.replace(" || true", "")), (T_A, T_GA), (T_P, T_GP)),
     ["- fail grep exits 1 when it finds nothing"]),
    (TIMELINE, "cut-short", "starter", timeline(("} | sort", "} | sort | cut -d ' ' -f 1-3")),
     ["- fail changed or cut short"]),
    (TIMELINE, "empty", "starter", "true", ["- fail timeline.sh has no commands yet"]),
    (TIMELINE, "crlf", "starter", timeline() + "\nsed \"s/$/$(printf '\\r')/\" timeline.sh > crlf; mv crlf timeline.sh",
     ["- fail Windows line endings"]),
]

def module_of(lesson):
    """(module folder, lesson path inside it): `regex/...` is the Regex course's,
    `security-practitioner-1/...`, `security-practitioner-2/...` and
    `security-practitioner-3/...` and `security-practitioner-4/...` Security
    Practitioner part 1's, part 2's, part 3's and part 4's."""
    for prefix in ("regex/", "security-practitioner-1/", "security-practitioner-2/", "security-practitioner-3/",
                   "security-practitioner-4/"):
        if lesson.startswith(prefix):
            return os.path.join(ROOT, "modules", prefix[:-1]), lesson[len(prefix):]
    return MODULE, lesson


def editable(lesson):
    module, lesson = module_of(lesson)
    with open(os.path.join(module, lesson, "lesson.md"), encoding="utf-8") as f:
        text = f.read()
    for line in text.splitlines():
        if line.startswith("editable = "):
            return [p.strip().strip('"') for p in line[len("editable = ["):-1].split('", "')]
    return []


def overlay_solution(lesson, work):
    module, rel = module_of(lesson)
    sol = os.path.join(module, "solutions", rel)
    for dirpath, _, files in os.walk(sol):  # nothing for a modes-only lesson
        for name in files:
            src = os.path.join(dirpath, name)
            rel = os.path.relpath(src, sol)
            if name in (".removed", "answer.txt"):
                continue
            dst = os.path.join(work, rel)
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            shutil.copyfile(src, dst)
            os.chmod(dst, 0o644)
    removed = os.path.join(sol, ".removed")
    if os.path.exists(removed):
        for line in open(removed, encoding="utf-8").read().splitlines():
            line = line.strip()
            if line and not line.startswith("#"):
                p = os.path.join(work, line)
                if os.path.isdir(p):
                    shutil.rmtree(p)
                elif os.path.exists(p):
                    os.remove(p)
    modes = sol + ".modes"
    if os.path.exists(modes):
        for line in open(modes, encoding="utf-8").read().splitlines():
            line = line.strip()
            if line and not line.startswith("#"):
                mode, rel = line.split(" ", 1)
                os.chmod(os.path.join(work, rel.strip()), int(mode, 8))


def file_modes(root):
    """Every file's mode, as {path: mode}."""
    out = {}
    for dirpath, _, files in os.walk(root):
        for name in files:
            p = os.path.join(dirpath, name)
            out[os.path.relpath(p, root)] = os.stat(p).st_mode & 0o7777
    return out


def snapshot(root):
    out = {}
    for dirpath, _, files in os.walk(root):
        for name in files:
            p = os.path.join(dirpath, name)
            with open(p, "rb") as f:
                out[os.path.relpath(p, root)] = f.read()
    return out


def build(lesson, name, base, commands, expect):
    module, lesson_dir = module_of(lesson)
    with tempfile.TemporaryDirectory() as work:
        for rel in editable(lesson):
            dst = os.path.join(work, rel)
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            shutil.copyfile(os.path.join(module, lesson_dir, rel), dst)
            os.chmod(dst, 0o664 if base == "starter664" else 0o644)
        if base == "solution":
            overlay_solution(lesson, work)
        # Fixed file times and time zone, so output that shows them (such as
        # diff -u's header) is the same on every run.
        for dirpath, _, files in os.walk(work):
            for f in files:
                os.utime(os.path.join(dirpath, f), (FIXED_TIME, FIXED_TIME))
        before = snapshot(work)
        modes_before = file_modes(work)
        env = dict(os.environ, TZ="UTC")
        subprocess.run(["sh", "-c", commands], cwd=work, env=env, capture_output=True, timeout=60)
        after = snapshot(work)
        out = os.path.join(HERE, lesson, name)
        shutil.rmtree(out, ignore_errors=True)
        os.makedirs(out)
        for rel, data in after.items():
            if before.get(rel) != data:
                dst = os.path.join(out, rel)
                os.makedirs(os.path.dirname(dst), exist_ok=True)
                with open(dst, "wb") as f:
                    f.write(data)
        # Every mode other than 644, and every mode the commands changed (a
        # solution's 744 put back to 644 must be recorded too).
        modes = {rel: m for rel, m in file_modes(work).items()
                 if m != 0o644 or modes_before.get(rel, m) != m}
        if modes:
            with open(os.path.join(out, ".modes"), "w", encoding="utf-8") as f:
                f.write("".join(f"{m:03o} {rel}\n" for rel, m in sorted(modes.items())))
        gone = sorted(rel for rel in before if rel not in after)
        if gone:
            with open(os.path.join(out, ".removed"), "w", encoding="utf-8") as f:
                f.write("".join(g + "\n" for g in gone))
        lines = [f"# {line}" for line in commands.splitlines()]
        if base == "solution":
            lines.append("base solution")
        if base == "starter664":
            lines.append("starter 664")
        lines += expect
        with open(os.path.join(out, "expect.txt"), "w", encoding="utf-8") as f:
            f.write("\n".join(lines) + "\n")


def main(argv):
    os.umask(0o022)
    prefix = argv[0] if argv else ""
    rows = [row for row in VARIANTS if row[0].startswith(prefix)]
    for row in rows:
        build(*row)
    print(f"wrote {len(rows)} variants")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
