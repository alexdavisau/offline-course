# env-file: a clean sh that loads ./env.sh passes DEPOT=sydney to a program it
# starts, and child.txt holds sydney. env.sh is the learner's own file, run in a
# shell with an empty environment, so nothing of the check's leaks in or out.
. "$MODULE_DIR/_lib/shellcheck.sh"

if ! has_file env.sh; then
    fail "there's no env.sh in the work folder yet — save the export line into it first"
    exit 0
fi

# What the loading shell sees, and what a program it starts sees.
CHILD='printf "%s" "${DEPOT-}"'
here=$(env -i PATH="$PATH" sh -c '. ./env.sh >/dev/null 2>&1; printf "%s" "${DEPOT-}"' 2>/dev/null </dev/null)
child=$(env -i PATH="$PATH" CHILD="$CHILD" sh -c '. ./env.sh >/dev/null 2>&1; sh -c "$CHILD"' 2>/dev/null </dev/null)

if [ "$child" != sydney ]; then
    if [ -z "$child" ] && [ "$here" = sydney ]; then
        fail "the child saw nothing: env.sh sets DEPOT but doesn't export it"
    elif [ -z "$child" ] && [ -z "$here" ]; then
        fail "loading env.sh sets no DEPOT — it should hold one line: export DEPOT=sydney"
    else
        fail "DEPOT should be sydney, all in lower case"
    fi
    exit 0
fi

if ! has_file child.txt; then
    fail "there's no child.txt yet — run sh show-depot.sh and save what it prints with > child.txt"
elif is_blank child.txt; then
    fail "child.txt is empty: show-depot.sh got no DEPOT. Load env.sh into this shell with . ./env.sh (sh env.sh runs it in a shell of its own), then run sh show-depot.sh > child.txt again"
elif [ "$(norm child.txt)" != sydney ]; then
    fail "child.txt should hold just what show-depot.sh prints: sydney"
fi
exit 0
