#!/usr/bin/env python3
"""make_variants.py: builds the shell lessons' mistake variants by running them.

Each variant below is the commands a learner might type. They run under `sh` in a
fresh working copy (the starter, plus the solution for `base solution`), and the
result is saved as an overlay: new and changed files, and a `.removed` list for
files that went. So each variant is a real working copy, not a hand-made guess.
tests/shell_lessons.rs then checks each one under sh, dash, bash and bash --posix.

Usage, from the repository root:  python3 tests/fixtures_shell_variants/make_variants.py
It rewrites every variant folder it lists (and only those). Add rows to VARIANTS
for new lessons.
"""

import os
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
MODULE = os.path.join(ROOT, "modules", "shell")
HERE = os.path.join(ROOT, "tests", "fixtures_shell_variants")

C3 = "03-reading-and-redirecting"
C4 = "04-pipes-and-filters"
C5 = "05-finding-things"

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


def editable(lesson):
    with open(os.path.join(MODULE, lesson, "lesson.md"), encoding="utf-8") as f:
        text = f.read()
    for line in text.splitlines():
        if line.startswith("editable = "):
            return [p.strip().strip('"') for p in line[len("editable = ["):-1].split('", "')]
    return []


def overlay_solution(lesson, work):
    sol = os.path.join(MODULE, "solutions", lesson)
    for dirpath, _, files in os.walk(sol):
        for name in files:
            src = os.path.join(dirpath, name)
            rel = os.path.relpath(src, sol)
            if name in (".removed", "answer.txt"):
                continue
            dst = os.path.join(work, rel)
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            shutil.copyfile(src, dst)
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


def snapshot(root):
    out = {}
    for dirpath, _, files in os.walk(root):
        for name in files:
            p = os.path.join(dirpath, name)
            with open(p, "rb") as f:
                out[os.path.relpath(p, root)] = f.read()
    return out


def build(lesson, name, base, commands, expect):
    with tempfile.TemporaryDirectory() as work:
        for rel in editable(lesson):
            dst = os.path.join(work, rel)
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            shutil.copyfile(os.path.join(MODULE, lesson, rel), dst)
        if base == "solution":
            overlay_solution(lesson, work)
        before = snapshot(work)
        subprocess.run(["sh", "-c", commands], cwd=work, capture_output=True, timeout=60)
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
        gone = sorted(rel for rel in before if rel not in after)
        if gone:
            with open(os.path.join(out, ".removed"), "w", encoding="utf-8") as f:
                f.write("".join(g + "\n" for g in gone))
        lines = [f"# {commands}"]
        if base == "solution":
            lines.append("base solution")
        lines += expect
        with open(os.path.join(out, "expect.txt"), "w", encoding="utf-8") as f:
            f.write("\n".join(lines) + "\n")


def main():
    for row in VARIANTS:
        build(*row)
    print(f"wrote {len(VARIANTS)} variants")
    return 0


if __name__ == "__main__":
    sys.exit(main())
