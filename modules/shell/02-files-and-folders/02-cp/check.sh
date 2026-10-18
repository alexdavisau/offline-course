# cp: recipes/soup-copy.txt holds soup.txt's line, and recipes/soup.txt is still there.
# The line is written here, not read from the starter.
. "$MODULE_DIR/_lib/shellcheck.sh"

line="Pumpkin soup: roast, blend, season."
if has_file recipes/soup-copy.txt; then
    if ! has_file recipes/soup.txt; then
        fail "soup.txt has gone from recipes — cp keeps the original (mv is the one that moves it). Press Reset and copy it again"
    elif ! holds recipes/soup-copy.txt "$line"; then
        fail "soup-copy.txt doesn't hold the same text as soup.txt — make it by copying soup.txt with cp, not by writing a new file. Press Reset to start again"
    elif ! holds recipes/soup.txt "$line"; then
        fail "soup.txt has changed — press Reset and copy it again"
    fi
elif has_file soup-copy.txt; then
    fail "soup-copy.txt is next to recipes, not inside it — put recipes/ in front of the new name too"
elif has_dir recipes && has_any_case recipes soup-copy.txt; then
    fail "the copy's name has different capital letters — names are case-sensitive, so call it soup-copy.txt in lower case"
elif ! has_dir recipes; then
    fail "the recipes folder has gone — press Reset to get it back"
else
    fail "there's no soup-copy.txt inside recipes yet"
fi
exit 0
