# Checks one goal of the build-the-trip-folder project, named by the first argument.
# Every path is relative to the work folder; names are compared case-exactly.
# The expected lines are written here, never read from the starter files.
. "$MODULE_DIR/_lib/shellcheck.sh"

case_note="names are case-sensitive, so type every name in lower case"

# need_dir PARENT NAME: PARENT (already checked) holds a folder called exactly NAME.
need_dir() {
    if [ "$1" = . ]; then _p=$2; else _p=$1/$2; fi
    if has_dir "$_p"; then
        return 0
    fi
    if has_any_case "$1" "$2"; then
        fail "the $2 folder has different capital letters — $case_note"
    elif [ "$1" = . ]; then
        fail "no folder called $2 yet"
    else
        fail "$1 is there, but it has no $2 folder inside"
    fi
    return 1
}

# count_items N: "1 item that isn't" or "N items that aren't".
count_items() { if [ "$1" -eq 1 ]; then echo "1 item that isn't"; else echo "$1 items that aren't"; fi; }

# empty_file PATH WRONG...: PATH must be an empty file; WRONG are places it might
# have been made by mistake instead.
empty_file() {
    _f=$1
    shift
    if has_file "$_f"; then
        if ! is_blank "$_f"; then
            fail "$_f should be empty — touch makes an empty file"
        fi
        return
    fi
    for _w in "$@"; do
        if has_file "$_w"; then
            case $_w in
            */*) _where=${_w%/*} ;;
            *) _where="the work folder" ;;
            esac
            fail "${_f##*/} is in $_where, but it belongs in ${_f%/*}"
            return
        fi
    done
    if has_dir "${_f%/*}" && has_any_case "${_f%/*}" "${_f##*/}"; then
        fail "$_f has different capital letters — $case_note"
    else
        fail "$_f doesn't exist yet"
    fi
}

case "$1" in
folders)
    if need_dir . trip; then
        need_dir trip packing
        need_dir trip maps
    fi
    ;;
empty-files)
    empty_file trip/notes.txt notes.txt trip/packing/notes.txt trip/maps/notes.txt
    empty_file trip/maps/route.txt route.txt trip/route.txt trip/packing/route.txt
    ;;
packing-list)
    f=trip/packing/list.txt
    head="Packing list for the trip"
    items=$(printf 'tent\ntorch\nstove')
    if ! has_file "$f"; then
        if has_file list.txt || has_file trip/list.txt || has_file trip/maps/list.txt; then
            fail "list.txt is in the wrong place — it belongs inside trip/packing"
        else
            fail "trip/packing/list.txt doesn't exist yet"
        fi
        exit 0
    fi
    text=$(norm "$f")
    if [ "$text" = "$(printf '%s\n%s' "$head" "$items")" ]; then
        exit 0
    fi
    if is_blank "$f"; then
        fail "list.txt is empty — check the paths you gave cat"
    elif [ "$text" = "$head" ]; then
        fail "list.txt is missing the items"
    elif [ "$text" = "$items" ]; then
        fail "list.txt is missing the heading line"
    elif [ "$text" = "$(printf '%s\n%s' "$items" "$head")" ]; then
        fail "list.txt should start with the heading line, then the items"
    else
        fail "list.txt should hold the heading line, then the three items, and nothing else"
    fi
    ;;
index)
    f=index.txt
    want="maps notes.txt packing"
    if ! has_file "$f"; then
        if has_file trip/index.txt; then
            fail "index.txt is inside trip — it belongs next to trip, in the work folder"
        else
            fail "index.txt doesn't exist yet"
        fi
        exit 0
    fi
    if same_names "$f" "$want"; then
        exit 0
    fi
    missing=$(missing_names "$f" "$want")
    extra=$(extra_count "$f" "$want")
    if is_blank "$f" && [ "$(stray_count trip "")" -gt 0 ]; then
        fail "index.txt is empty, but trip isn't — save the list again now that trip is finished"
    elif is_blank "$f"; then
        fail "index.txt is empty — save the names inside trip in it"
    elif [ -z "$(missing_names "$f" "trip")" ] || [ -z "$(missing_names "$f" "head.txt")" ]; then
        fail "index.txt should list what is inside trip — it lists the folder you were in"
    elif [ -n "$missing" ] && [ "$extra" -eq 0 ]; then
        later=
        for n in $missing; do
            if [ -e "trip/$n" ]; then
                later=yes
            fi
        done
        if [ -n "$later" ]; then
            fail "index.txt was saved before trip was finished — save the list again now"
        else
            fail "index.txt is missing $missing"
        fi
    else
        if [ -n "$missing" ]; then
            fail "index.txt is missing $missing"
        fi
        if [ "$extra" -eq 1 ]; then
            fail "index.txt has 1 name that isn't inside trip"
        elif [ "$extra" -gt 1 ]; then
            fail "index.txt has $extra names that aren't inside trip"
        fi
    fi
    ;;
tidy)
    if ! has_dir trip; then
        fail "no folder called trip yet"
        exit 0
    fi
    for n in packing maps notes.txt route.txt list.txt; do
        if has_dir "$n" || has_file "$n"; then
            case $n in
            route.txt) home=trip/maps ;;
            list.txt) home=trip/packing ;;
            *) home=trip ;;
            esac
            fail "$n is in the work folder — it belongs inside $home; press Reset to start again"
        fi
    done
    if has_dir trip/trip; then
        fail "there is a trip folder inside trip — press Reset to start again"
    fi
    n=$(stray_count . "head.txt items.txt trip index.txt packing maps notes.txt route.txt list.txt")
    [ "$n" -gt 0 ] && fail "the work folder has $(count_items "$n") in the plan — it should hold only head.txt, items.txt, trip and index.txt; press Reset to start again"
    n=$(stray_count trip "notes.txt packing maps trip")
    [ "$n" -gt 0 ] && fail "trip has $(count_items "$n") in the plan — it should hold only notes.txt, packing and maps; press Reset to start again"
    if has_dir trip/packing; then
        n=$(stray_count trip/packing "list.txt")
        [ "$n" -gt 0 ] && fail "trip/packing has $(count_items "$n") in the plan — it should hold only list.txt; press Reset to start again"
    fi
    if has_dir trip/maps; then
        n=$(stray_count trip/maps "route.txt")
        [ "$n" -gt 0 ] && fail "trip/maps has $(count_items "$n") in the plan — it should hold only route.txt; press Reset to start again"
    fi
    has_file head.txt || fail "head.txt has gone from the work folder — press Reset to get it back"
    has_file items.txt || fail "items.txt has gone from the work folder — press Reset to get it back"
    ;;
*)
    fail "unknown goal $1"
    ;;
esac
exit 0
