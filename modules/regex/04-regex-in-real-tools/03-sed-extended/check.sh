# sed-extended: deliveries-iso.txt is deliveries.txt with every dd/mm/yyyy
# date written yyyy-mm-dd and nothing else changed. One line holds two
# dates (so g is needed), and one holds 3/4, a slash that isn't in a date.
# POSIX sh only (sh, dash, bash, macOS sh); BSD and GNU tools alike.
set -f

fail() {
    printf '{"fail": "%s"}\n' "$(printf '%s' "$1" | tr '\n\t\r' '   ' | sed 's/\\/\\\\/g; s/"/\\"/g')"
}

# norm FILE: carriage returns and blanks at line ends gone, blank lines at the end dropped.
norm() {
    tr -d '\r' <"$1" | sed 's/[[:space:]]*$//' | awk '{ a[NR] = $0 } $0 != "" { last = NR } END { for (i = 1; i <= last; i++) print a[i] }'
}

original='03/11/2026 SYD 14 parcels
04/11/2026 MEL 9 parcels, van 3/4 full
11/11/2026 BNE 22 parcels
30/11/2026 PER 5 parcels
01/12/2026 ADL 17 parcels, 1 held until 03/12/2026'
want='2026-11-03 SYD 14 parcels
2026-11-04 MEL 9 parcels, van 3/4 full
2026-11-11 BNE 22 parcels
2026-11-30 PER 5 parcels
2026-12-01 ADL 17 parcels, 1 held until 2026-12-03'

f=deliveries-iso.txt
if [ ! -f deliveries.txt ] || [ "$(norm deliveries.txt)" != "$original" ]; then
    fail "deliveries.txt has changed: press Reset, and leave it as it is. sed -i edits a file in place (and takes different options on macOS and Linux): write sed's output to a new file with > instead"
    exit 0
fi
if [ ! -f "$f" ]; then
    fail "there's no deliveries-iso.txt in the work folder yet: save sed's output with > deliveries-iso.txt"
    exit 0
fi
got=$(norm "$f")
if [ "$got" = "$want" ]; then
    exit 0
fi
if ! grep -q '[^[:space:]]' "$f"; then
    fail "deliveries-iso.txt is empty: sed printed nothing, so it probably stopped with an error. Use sed -E: without it ( ) don't make groups, so \\1 has nothing to refer to (-r is GNU sed's older name for -E, which not every sed knows)"
elif [ "$got" = "$original" ]; then
    fail "deliveries-iso.txt is the same as deliveries.txt: nothing was replaced. In sed -E a digit is [0-9] or [[:digit:]]: GNU sed doesn't read \\d as one"
elif printf '%s\n' "$got" | grep -q '3-4 full'; then
    fail "the slash in 3/4 changed too: change only the slashes inside a date, by matching the whole date"
elif printf '%s\n' "$got" | grep -q '^2026-03-11 '; then
    fail "the day and month are swapped: in 03/11/2026 the day, 03, comes first, so it goes last"
elif printf '%s\n' "$got" | grep -q '^03-11-2026 '; then
    fail "the year must come first: rearrange the groups in the replacement, \\3 for the third"
elif printf '%s\n' "$got" | grep -q '03/12/2026'; then
    fail "a line with two dates still has its second as dd/mm/yyyy: add g to change every match on a line"
elif printf '%s\n' "$got" | grep -q '[0-9]/[0-9][0-9]/[0-9]'; then
    fail "deliveries-iso.txt still has dates written dd/mm/yyyy: every one should be yyyy-mm-dd"
else
    fail "deliveries-iso.txt should hold every line of deliveries.txt, with each dd/mm/yyyy date written yyyy-mm-dd and nothing else changed"
fi
exit 0
