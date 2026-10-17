# redirect: status.txt must hold the single word ready.
. "$MODULE_DIR/_lib/shellcheck.sh"

f=status.txt
if ! has_file "$f"; then
    fail "status.txt doesn't exist any more — press Reset to get it back, then save into it with >"
    exit 0
fi
text=$(norm "$f")
lower=$(printf '%s' "$text" | tr '[:upper:]' '[:lower:]')
if [ "$text" = "ready" ]; then
    exit 0
elif is_blank "$f"; then
    fail "status.txt is empty — the word to save goes between echo and >"
elif [ "$text" = "draft" ]; then
    fail "status.txt still holds the old text — add > status.txt to the end of the command to save into it"
elif [ "$lower" = "ready" ]; then
    fail "status.txt should hold just the word ready, in lower case"
elif [ "$(printf '%s\n' "$text" | head -n 1)" = "draft" ]; then
    fail "status.txt should hold only ready — > replaces the old text, so draft shouldn't be left in it"
else
    fail "status.txt should hold just the word ready, on one line"
fi
exit 0
