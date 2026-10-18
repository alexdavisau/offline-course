# rename: final.txt holds the draft's line, and draft.txt is gone.
# The line is written here, not read from the starter.
. "$MODULE_DIR/_lib/shellcheck.sh"

line="My first story, almost finished."
if has_file final.txt; then
    if holds final.txt "$line"; then
        if has_any_case . draft.txt; then
            fail "draft.txt is still there — mv renames the file, cp makes a second one. Press Reset and rename it with mv"
        fi
    elif is_blank final.txt; then
        fail "final.txt is empty: rename draft.txt rather than making a new file. Press Reset to start again"
    else
        fail "final.txt doesn't hold the draft's text — rename draft.txt with mv rather than writing a new file. Press Reset to start again"
    fi
elif has_any_case . final.txt; then
    fail "the new name has different capital letters — names are case-sensitive, so call it final.txt in lower case"
elif has_file final; then
    fail "the new name is final, without .txt — the whole name counts, so call it final.txt"
elif has_dir final.txt; then
    fail "final.txt is a folder — press Reset, then rename draft.txt with mv"
elif has_file draft.txt; then
    fail "draft.txt still has its old name — rename it with mv"
else
    fail "draft.txt has gone, but there's no final.txt — press Reset and try again"
fi
exit 0
