# mv: archive/letter.txt holds the letter, no letter.txt at the top, archive/old.txt unchanged.
# The lines are written here, not read from the starter.
. "$MODULE_DIR/_lib/shellcheck.sh"

letter="Dear Gran, thanks for the scarf."
old="Last year's notes"
if ! has_dir archive; then
    fail "the archive folder has gone — press Reset to get it back"
    exit 0
fi
if has_file archive/letter.txt; then
    if has_any_case . letter.txt; then
        fail "letter.txt is still at the top: mv moves, cp copies. Press Reset and move it with mv"
    elif ! holds archive/letter.txt "$letter"; then
        fail "letter.txt in archive doesn't hold the letter's text — move the starting file with mv rather than making a new one. Press Reset to start again"
    fi
elif holds archive/old.txt "$letter"; then
    fail "letter.txt replaced archive/old.txt — when the last word names a file, mv overwrites it. Press Reset, then give mv the folder's name"
elif has_any_case archive letter.txt; then
    fail "the moved file has different capital letters — names are case-sensitive, so keep it as letter.txt"
elif has_any_case . letter.txt; then
    fail "letter.txt is still at the top — move it into archive with mv"
elif [ -n "$(find . -mindepth 1 -maxdepth 1 -type f ! -name '.*' -exec grep -qxF "$letter" {} \; -print | head -n 1)" ]; then
    fail "letter.txt was renamed, not moved: the last word didn't name the archive folder, so mv used it as a new name. Check the folder's spelling, then press Reset and try again"
else
    fail "letter.txt has gone from the top, but it isn't in archive — press Reset, then put archive last"
fi
if ! has_file archive/old.txt; then
    fail "archive/old.txt has gone — press Reset to get it back"
elif ! holds archive/old.txt "$old" && ! holds archive/old.txt "$letter"; then
    fail "archive/old.txt has changed — press Reset to start again"
fi
exit 0
