# parent-folder: garden/roses/here.txt must hold a path, saved from pwd, that
# ends in /garden/roses. Only the ending is tested: the rest differs per computer.
. "$MODULE_DIR/_lib/shellcheck.sh"

f=garden/roses/here.txt
if ! has_file "$f"; then
    fail "garden/roses/here.txt doesn't exist any more — press Reset to get it back"
    exit 0
fi
if ends_with "$f" garden/roses; then
    exit 0
fi
if is_blank "$f"; then
    fail "here.txt in roses is empty — save the output of pwd in it with >"
elif same_names "$f" "TODO" && [ "$(line_count "$f")" -eq 1 ]; then
    if has_file garden/tulips/here.txt || has_file garden/here.txt || has_file here.txt; then
        fail "here.txt was saved in another folder — move across to roses, then run pwd > here.txt there"
    else
        fail "here.txt in roses still holds the placeholder — move across to roses, then run pwd > here.txt there"
    fi
elif [ "$(line_count "$f")" -gt 1 ]; then
    fail "here.txt should hold exactly one line: the path that pwd prints — save with > so it replaces what's there"
elif ! path_line "$f" | grep -q '^/'; then
    fail "here.txt should hold the full path that pwd prints, starting with /"
elif ends_with_any_case "$f" garden/roses; then
    fail "that path has the right folders but different capital letters — names are case-sensitive, so type roses and garden exactly"
elif ends_with "$f" garden/tulips; then
    fail "that path ends in tulips — you ran pwd before moving across to roses"
elif ends_with "$f" garden; then
    fail "that path stops at garden — go down into roses"
else
    fail "here.txt names the wrong folder — it should be the path of roses, inside garden"
fi
exit 0
