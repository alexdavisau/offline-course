# cat: whole.txt, next to poem, must hold first.txt's line then second.txt's.
# The lines are written here, not read from the fixtures.
. "$MODULE_DIR/_lib/shellcheck.sh"

a="Roses are red,"
b="Violets are blue."
f=whole.txt
if ! has_file "$f"; then
    if has_file poem/whole.txt; then
        fail "whole.txt should be next to the poem folder, not inside it — make it from the work folder"
    elif has_any_case . whole.txt; then
        fail "the new file's name has different capital letters — names are case-sensitive, so call it whole.txt in lower case"
    else
        fail "whole.txt doesn't exist yet — save cat's output in it with >"
    fi
    exit 0
fi
text=$(norm "$f")
if [ "$text" = "$(printf '%s\n%s' "$a" "$b")" ]; then
    exit 0
fi
if is_blank "$f"; then
    fail "whole.txt is empty — check the paths you gave cat: from the work folder, both files are inside poem"
elif [ "$text" = "$(printf '%s\n%s' "$b" "$a")" ]; then
    fail "whole.txt has the two lines in the wrong order — first.txt goes first"
elif [ "$text" = "$b" ]; then
    fail "whole.txt is missing the line from first.txt — if you ran cat twice, the second > replaced what the first saved"
elif [ "$text" = "$a" ]; then
    fail "whole.txt is missing the line from second.txt"
else
    fail "whole.txt should hold the line from first.txt, then the line from second.txt, and nothing else"
fi
exit 0
