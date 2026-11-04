# grep-extended: dates.txt holds every ISO date in logs/app.log, one per
# line, in order, repeats included: what grep -oE prints. Eight lines start
# with an ISO timestamp (a date then T), four messages hold another date,
# and the log also holds an invoice number, a phone number, a version, a
# manifest number and a dd/mm/yyyy date that aren't ISO dates.
# POSIX sh only (sh, dash, bash, macOS sh); BSD and GNU tools alike.
set -f

fail() {
    printf '{"fail": "%s"}\n' "$(printf '%s' "$1" | tr '\n\t\r' '   ' | sed 's/\\/\\\\/g; s/"/\\"/g')"
}

# norm FILE: carriage returns and blanks at line ends gone, blank lines at the end dropped.
norm() {
    tr -d '\r' <"$1" | sed 's/[[:space:]]*$//' | awk '{ a[NR] = $0 } $0 != "" { last = NR } END { for (i = 1; i <= last; i++) print a[i] }'
}

log='2026-11-02T22:14:07+11:00 INFO tracker 2.10-rc-01 started, manifest 0042-17 loaded
2026-11-02T22:15:30+11:00 INFO parcel LF-2041 booked for delivery on 2026-11-04
2026-11-02T22:16:02+11:00 WARN depot SYD closed 2026-11-03, parcels moved to 2026-11-04
2026-11-02T22:17:45+11:00 INFO invoice 2026-118 sent to kmori
2026-11-02T22:18:11+11:00 ERROR upload date 03/11/2026 isn'"'"'t ISO, line skipped
2026-11-02T22:19:00+11:00 INFO callback for tellery on 02-5550-0199
2026-11-02T23:59:58+11:00 INFO nightly report queued
2026-11-03T00:00:03+11:00 INFO retention keeps logs since 2026-10-04'
want='2026-11-02
2026-11-02
2026-11-04
2026-11-02
2026-11-03
2026-11-04
2026-11-02
2026-11-02
2026-11-02
2026-11-02
2026-11-03
2026-10-04'
# The timestamps' dates alone (a ^ in the pattern), and the messages' dates
# alone (-w, which needs a non-word character after the date, not a T).
starts='2026-11-02
2026-11-02
2026-11-02
2026-11-02
2026-11-02
2026-11-02
2026-11-02
2026-11-03'
inside='2026-11-04
2026-11-03
2026-11-04
2026-10-04'

f=dates.txt
if [ ! -f logs/app.log ] || [ "$(norm logs/app.log)" != "$log" ]; then
    fail "logs/app.log has changed: press Reset, and leave it as it is. Save grep's output in a new file with > dates.txt"
    exit 0
fi
if [ ! -f "$f" ]; then
    fail "there's no dates.txt in the work folder yet: save grep's output with > dates.txt"
    exit 0
fi
got=$(norm "$f")
if [ "$got" = "$want" ]; then
    exit 0
fi
if ! grep -q '[^[:space:]]' "$f"; then
    fail "dates.txt is empty: grep found nothing. Without -E, {4} isn't a count. On Linux grep -E reads \\d as a plain d, so write [0-9] or [[:digit:]]; and -P, where \\d works, is GNU grep's only, so macOS's grep refuses it"
elif printf '%s\n' "$got" | grep -q 'app\.log:'; then
    fail "each line of dates.txt starts with the file's name: grep adds it when it searches a folder (-r) or several files. Search logs/app.log alone"
elif printf '%s\n' "$got" | grep -qE 'INFO|WARN|ERROR'; then
    fail "dates.txt holds whole lines of the log: add -o, so grep prints only the part that matched, one per line"
elif printf '%s\n' "$got" | grep -q '^[0-9][0-9]*:[0-9]'; then
    fail "each line of dates.txt starts with a line number and a colon: drop -n, so grep prints only the dates"
elif [ "$(printf '%s\n' "$got" | grep -c '^[0-9][0-9]*$')" = 1 ] && [ "$(printf '%s\n' "$got" | wc -l | tr -d ' ')" = 1 ]; then
    fail "dates.txt holds a single number: -c counts the matching lines rather than printing the matches. Drop -c and use -o"
elif printf '%s\n' "$got" | grep -qv '^[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]$'; then
    fail "dates.txt has lines that aren't ISO dates, such as part of an invoice, phone or version number: an ISO date is four digits, a hyphen, two digits, a hyphen and two digits"
elif [ "$got" = "$starts" ]; then
    fail "dates.txt has only the dates that start each line: the four dates inside the messages are missing. Is there a ^ in your pattern?"
elif [ "$got" = "$inside" ]; then
    fail "dates.txt is missing the dates in the timestamps at the start of each line: a date with a T straight after it is still a date. Did you use -w, or \\b after the date?"
elif [ "$(printf '%s\n' "$got" | sort -u)" = "$(printf '%s\n' "$want" | sort -u)" ]; then
    fail "dates.txt has the right dates, but not each one as often as it appears, in the order it appears: keep grep -o's output as it is, without sort or uniq"
else
    fail "dates.txt should hold the 12 ISO dates in logs/app.log, one per line, in the order they appear, repeats included"
fi
exit 0
