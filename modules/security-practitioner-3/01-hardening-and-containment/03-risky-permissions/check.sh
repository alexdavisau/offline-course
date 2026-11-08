# risky-permissions: pattern.txt holds one grep -E pattern for a regular file
# that others can write (- in place one, w in place nine), and
# world-writable.txt the names of those files in listing.txt, once each, in
# any order.
#
# The pattern is tried with grep -E on probe lines (each kind of o+w file,
# and the decoys: an o+w folder, a sticky folder, a link, group-writable
# files, others' execute, a www-data owner and the total line), then on
# another server's listing the learner never sees (check-data/listing.txt)
# and on the starter's. So a pattern that lists this listing's names, or a
# typed-in world-writable.txt with no working pattern, fails. The planted
# answers and probes come from check-data/want.sh, which
# tools/fixtures/security-practitioner/gen.py writes.
# POSIX sh only (sh, dash, bash, macOS sh); BSD and GNU grep alike.
set -f
LC_ALL=C
export LC_ALL
. "$LESSON_DIR/check-data/want.sh"

fail() {
    printf '{"fail": "%s"}\n' "$(printf '%s' "$1" | tr '\n\t\r' '   ' | sed 's/\\/\\\\/g; s/"/\\"/g')"
}

# norm FILE: carriage returns and blanks at line ends gone, blanks at line
# starts gone, blank lines dropped.
norm() {
    tr -d '\r' <"$1" | sed 's/[[:space:]]*$//; s/^[[:space:]]*//' | awk 'NF'
}

# hit TEXT: 0 if the pattern matches TEXT (one line), 1 if not, 2 if grep
# can't read the pattern.
hit() {
    printf '%s\n' "$1" | grep -E -e "$pat" >/dev/null 2>&1
}

# scan FILE: the last field of the lines the pattern matches, sorted.
scan() {
    grep -E -e "$pat" "$1" 2>/dev/null | awk '{ print $NF }' | sort -u
}

# in_list WORD LIST: WORD is one of LIST's lines.
in_list() {
    printf '%s\n' "$2" | grep -qxF -e "$1"
}

# --- pattern.txt ---------------------------------------------------------
check_pattern() {
    if [ ! -f pattern.txt ]; then
        fail "there's no pattern.txt in the work folder yet: save your pattern in it, on one line, such as with echo '...' > pattern.txt"
        return
    fi
    n=$(norm pattern.txt | wc -l | tr -d ' ')
    if [ "$n" = 0 ]; then
        fail "pattern.txt is empty: save your pattern in it, on one line, such as with echo '...' > pattern.txt"
        return
    fi
    if [ "$n" != 1 ]; then
        fail "pattern.txt should hold your pattern on one line, but it has $n lines"
        return
    fi
    pat=$(norm pattern.txt)
    case "$pat" in
    \"*\" | \'*\')
        fail "pattern.txt has quotes round the pattern: save only what's inside them. echo '...' > pattern.txt drops the quotes for you"
        return
        ;;
    esac
    if printf '%s' "$pat" | grep -q -F -e '\d' -e '\w' -e '\s'; then
        fail "pattern.txt uses \\d, \\w or \\s, which GNU grep and macOS's grep read differently: use a dot for any character, as in .{7}"
        return
    fi
    hit "x"
    if [ $? -gt 1 ]; then
        fail "grep can't read the pattern in pattern.txt: try it with grep -E in the terminal to see grep's message"
        return
    fi
    if hit ""; then
        fail "your pattern matches an empty line, so it matches every line: is there a | at its start or end, or a part that can match nothing?"
        return
    fi
    if hit "$decoy_total"; then
        fail "your pattern matches the total line at the top of the listing: anchor it to a regular file's mode, starting ^-"
        return
    fi
    if hit "$decoy_link"; then
        fail "your pattern matches a symbolic link: on Linux a link always shows lrwxrwxrwx and its own mode is never used, so leave links out by starting with ^-"
        return
    fi
    if hit "$decoy_folder" || hit "$decoy_sticky"; then
        fail "your pattern matches a folder (drwxrwxrwx or drwxrwxrwt): only regular files count here, so start with ^-"
        return
    fi
    if hit "$decoy_owner"; then
        fail "your pattern matches a line whose only w after the permissions is in the owner, www-data: anchor it with ^ so it reads the mode string from place one"
        return
    fi
    if hit "$decoy_others_x"; then
        fail "your pattern matches -rw-r--r-x, where others can only run the file: others' w is in place nine, one before their x"
        return
    fi
    if hit "$decoy_group"; then
        fail "your pattern matches a file only its group can write (-rw-rw-r--): others' w is in place nine, so -, then seven characters, then w"
        return
    fi
    if hit "$decoy_group_x"; then
        fail "your pattern matches -rwxrwxr-x, which nobody but its owner and group can write: others' w is in place nine, not their x in place ten"
        return
    fi
    if ! hit "$probe_rw" && ! hit "$probe_rwx" && ! hit "$probe_others"; then
        if [ "$(scan "$LESSON_DIR/listing.txt")" = "$files_a" ]; then
            fail "your pattern works on listing.txt, but not on listings it hasn't seen: write a rule for the mode string (place one, then place nine), not this listing's names"
            return
        fi
        fail "your pattern finds no file that others can write, such as -rw-rw-rw-: count the places again, starting at 1 for the type character, and look for w in place nine"
        return
    fi
    if ! hit "$probe_others"; then
        fail "your pattern misses -rw-r---w-, where only others can write: look at place nine alone, whatever the owner and group have"
        return
    fi
    if ! hit "$probe_rw" || ! hit "$probe_rwx"; then
        fail "your pattern misses a file everyone can write, such as -rw-rw-rw- or -rwxrwxrwx: look at place nine alone"
        return
    fi
    if ! hit "$probe_acl"; then
        fail "your pattern misses a mode with a + after it (the file has an access list): don't anchor the end of the mode"
        return
    fi
    if [ "$(scan "$LESSON_DIR/check-data/listing.txt")" != "$files_b" ]; then
        fail "on another server's listing your pattern finds the wrong files: it must find every regular file whose place nine is w, and nothing else"
        return
    fi
    if [ "$(scan "$LESSON_DIR/listing.txt")" != "$files_a" ]; then
        fail "your pattern finds the wrong files in listing.txt: it must find every regular file whose place nine is w, and nothing else"
        return
    fi
}

# --- world-writable.txt --------------------------------------------------
check_names() {
    if [ ! -f world-writable.txt ]; then
        fail "there's no world-writable.txt in the work folder yet: save the names in it, with > world-writable.txt"
        return
    fi
    if [ -z "$(norm world-writable.txt)" ]; then
        fail "world-writable.txt is empty: grep found nothing. Is the pattern in quotes, as \"\$(cat pattern.txt)\", and did you give grep listing.txt?"
        return
    fi
    if norm world-writable.txt | grep -q -e '^[-dl][-rwxsStT]\{9\}' -e ' '; then
        fail "world-writable.txt holds whole lines of the listing: keep only the name, the last field, with awk '{print \$NF}'"
        return
    fi
    got=$(norm world-writable.txt | sort)
    if [ "$got" = "$files_a" ]; then
        return
    fi
    if [ -n "$(printf '%s\n' "$got" | uniq -d)" ]; then
        fail "a name appears more than once in world-writable.txt: list each file once"
        return
    fi
    for name in $got; do
        if in_list "$name" "$files_a"; then
            continue
        fi
        if in_list "$name" "$folders_a"; then
            fail "world-writable.txt lists $name, which is a folder: only regular files (- in place one) count here"
        elif in_list "$name" "$links_a" || in_list "$name" "$targets_a"; then
            fail "world-writable.txt lists $name, from a symbolic link: on Linux a link always shows lrwxrwxrwx, and its own mode is never used, so leave links out"
        elif in_list "$name" "$group_a"; then
            fail "world-writable.txt lists $name, which only its owner and group can write: others' w is in place nine"
        elif grep -q -e " $name\$" "$LESSON_DIR/listing.txt" 2>/dev/null; then
            fail "world-writable.txt lists $name, which others can't write"
        else
            fail "world-writable.txt has a line that isn't a name in listing.txt: save only the last field of each matching line"
        fi
        return
    done
    fail "world-writable.txt is missing some of the files that others can write"
}

pat=
check_pattern
check_names
exit 0
