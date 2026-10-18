# rm: junk.txt is gone; keep.txt is unchanged.
# The line is written here, not read from the starter.
. "$MODULE_DIR/_lib/shellcheck.sh"

keep="Phone numbers to keep"
junk_there=no
has_any_case . junk.txt && junk_there=yes
if ! has_file keep.txt; then
    if [ $junk_there = no ]; then
        fail "keep.txt was deleted too, and rm has no undo. Press Reset to get it back (only the course can do that)"
    else
        fail "keep.txt was deleted instead of junk.txt, and rm has no undo. Press Reset to get it back (only the course can do that)"
    fi
elif ! holds keep.txt "$keep"; then
    fail "keep.txt has changed — press Reset to start again"
elif [ $junk_there = yes ]; then
    fail "junk.txt is still there — delete it with rm"
fi
exit 0
