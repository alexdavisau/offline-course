# cd: orchard/apples/here.txt must hold a path, saved from pwd, that ends in
# /orchard/apples. Only the ending is tested: the rest differs per computer.
. "$MODULE_DIR/_lib/shellcheck.sh"

f=orchard/apples/here.txt
if ! has_file "$f"; then
    fail "orchard/apples/here.txt doesn't exist any more — press Reset to get it back"
    exit 0
fi
if ends_with "$f" orchard/apples; then
    exit 0
fi
if has_file here.txt || has_file orchard/here.txt; then
    fail "here.txt was saved in the wrong folder — run cd orchard/apples first, then save pwd in here.txt there"
elif is_blank "$f"; then
    fail "here.txt is empty — save the output of pwd in it with >"
elif same_names "$f" "TODO" && [ "$(line_count "$f")" -eq 1 ]; then
    fail "here.txt should hold the full path that pwd prints, starting with / — it's still the placeholder"
elif [ "$(line_count "$f")" -gt 1 ]; then
    fail "here.txt should hold exactly one line: the path that pwd prints — save with > so it replaces what's there"
elif ! path_line "$f" | grep -q '^/'; then
    fail "here.txt should hold the full path that pwd prints, starting with /"
elif ends_with_any_case "$f" orchard/apples; then
    fail "that path has the right folders but different capital letters — names are case-sensitive, so type orchard/apples exactly"
elif ends_with "$f" orchard; then
    fail "that path stops at orchard — go one step further in, into apples"
else
    fail "here.txt names the wrong folder — run cd orchard/apples first, then pwd > here.txt"
fi
exit 0
