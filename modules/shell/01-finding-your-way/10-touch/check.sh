# touch: an empty file ideas.txt inside desk (whitespace-only counts as empty).
. "$MODULE_DIR/_lib/shellcheck.sh"

if has_file desk/ideas.txt; then
    if ! is_blank desk/ideas.txt; then
        fail "ideas.txt should be empty — touch makes an empty file. Press Reset and start again"
    fi
    exit 0
fi
if ! has_dir desk; then
    fail "the desk folder isn't there any more — press Reset to get it back"
elif has_dir desk/ideas.txt; then
    fail "ideas.txt inside desk is a folder, not a file — press Reset, then make it with touch"
elif has_file ideas.txt; then
    fail "ideas.txt is next to desk, not inside it — put desk/ in front of the name, or cd into desk first"
elif has_any_case desk ideas.txt; then
    fail "the file inside desk has different capital letters — names are case-sensitive, so use ideas.txt in lower case"
else
    fail "no file called ideas.txt inside desk yet"
fi
exit 0
