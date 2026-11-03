# append: shift-notes.txt keeps its two lines and gains a third.
# The lines are written here, never read from the starter.
. "$MODULE_DIR/_lib/shellcheck.sh"

l1="22:00 night shift starts: Ngoc and Kenji"
l2="03:10 scanner 7 restarted"
new="14:00 handover to Ben"
f=shift-notes.txt

if ! has_file "$f"; then
    fail "shift-notes.txt has gone — press Reset to get it back"
    exit 0
fi
got=$(norm "$f")
first=$(norm "$f" | sed -n 1p)
second=$(norm "$f" | sed -n 2p)
n=$(norm "$f" | wc -l | tr -d ' ')
if [ "$got" = "$l1
$l2
$new" ]; then
    exit 0
elif [ "$got" = "$new" ]; then
    fail "the first two lines are gone: >> adds to a file, > replaces it. Press Reset and try again with >>"
elif [ "$got" = "$l1
$l2" ]; then
    fail "shift-notes.txt still holds only its two lines — add the new one with >>"
elif [ "$first" != "$l1" ] || [ "$second" != "$l2" ]; then
    fail "the first two lines have changed — press Reset, then add the new line with >>"
elif [ "$got" = "$l1
$l2
$new
$new" ]; then
    fail "the new line is there twice — press Reset and add it once"
elif [ "$n" -ne 3 ]; then
    fail "shift-notes.txt should end with exactly one new line after the first two"
else
    fail "the third line isn't exactly 14:00 handover to Ben — check spaces and capitals"
fi
exit 0
