# ls: listing.txt must hold the names inside pantry, and nothing else.
. "$MODULE_DIR/_lib/shellcheck.sh"

f=listing.txt
want="flour.txt salt.txt sugar.txt"
if ! has_file "$f"; then
    fail "listing.txt doesn't exist any more — press Reset to get it back, then save the list into it with >"
    exit 0
fi
if same_names "$f" "$want"; then
    exit 0
fi
if is_blank "$f"; then
    fail "listing.txt is empty — check the folder name after ls (it's pantry, in lower case)"
elif same_names "$f" "TODO"; then
    fail "listing.txt should hold the names inside pantry — it's still the placeholder"
elif [ -z "$(missing_names "$f" "listing.txt pantry")" ]; then
    fail "listing.txt lists the folder you were in, not pantry — put pantry after ls"
else
    missing=$(missing_names "$f" "$want")
    extra=$(extra_count "$f" "$want")
    if [ -n "$missing" ]; then
        fail "listing.txt is missing $missing"
    fi
    if [ "$extra" -eq 1 ]; then
        fail "listing.txt has 1 name that isn't inside pantry"
    elif [ "$extra" -gt 1 ]; then
        fail "listing.txt has $extra names that aren't inside pantry"
    fi
fi
exit 0
