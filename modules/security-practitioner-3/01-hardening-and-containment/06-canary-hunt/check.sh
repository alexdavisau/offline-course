# canary-hunt: pattern.txt holds one grep -E pattern that finds the lines
# where the canary account (svc-reports-old) or the honeytoken key was used,
# in either log, and canary-hits.txt the addresses those lines came from,
# once each, in any order.
#
# The pattern is tried with grep -E on probe lines (the canary account and
# key from addresses that appear in no log, and the decoys: the real
# svc-reports account, the QA team's test key that starts the same way, a
# key that differs only in its last two characters, another account ending
# -old, a live key), then on two other logs the learner never sees
# (check-data/auth.log and check-data/api.log) and on the starter's. So a
# pattern that lists this night's addresses, or a typed-in canary-hits.txt
# with no working pattern, fails. The planted answers and probes come from
# check-data/want.sh, which tools/fixtures/security-practitioner/gen.py
# writes.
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

# scan DIR: the last field (the address) of the lines the pattern matches in
# DIR's two logs, sorted, each once.
scan() {
    cat "$1/auth.log" "$1/api.log" 2>/dev/null | grep -E -e "$pat" 2>/dev/null | awk '{ print $NF }' | sort -u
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
        fail "pattern.txt should hold your pattern on one line, but it has $n lines: join the two baits with |"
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
        fail "pattern.txt uses \\d, \\w or \\s, which GNU grep and macOS's grep read differently: write the account and key out in full"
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
    if hit "$decoy_reports" || hit "$decoy_reports_failed"; then
        fail "your pattern matches svc-reports, the reporting job's real account, which signs in every night: the canary is svc-reports-old, so include the -old"
        return
    fi
    if hit "$decoy_qa"; then
        fail "your pattern matches the QA team's test key, which starts the same way as the canary key: use the whole canary key"
        return
    fi
    if hit "$decoy_near_key" || hit "$decoy_last_char"; then
        fail "your pattern matches a key that differs from the canary key only in its last characters: use the whole key, all 33 characters"
        return
    fi
    if hit "$decoy_old_account"; then
        fail "your pattern matches svc-scan-old, another account whose name ends the same way: use the whole account name, svc-reports-old"
        return
    fi
    if hit "$decoy_live"; then
        fail "your pattern matches a partner's live key: only the canary key counts"
        return
    fi
    if ! hit "$probe_account" && ! hit "$probe_key"; then
        if [ "$(scan "$LESSON_DIR")" = "$hits_a" ]; then
            fail "your pattern works on these logs, but not on logs it hasn't seen: match the two baits, the account and the key, not tonight's addresses"
            return
        fi
        fail "your pattern finds neither bait: match the account name svc-reports-old and the canary key, joined with |"
        return
    fi
    if ! hit "$probe_account"; then
        fail "your pattern misses sign-ins to the canary account, svc-reports-old, in auth.log: add it, joined to the key with |"
        return
    fi
    if ! hit "$probe_key"; then
        fail "your pattern misses uses of the canary key in api.log: add the whole key, joined to the account with |"
        return
    fi
    if [ "$(scan "$LESSON_DIR/check-data")" != "$hits_b" ]; then
        fail "on another night's logs your pattern finds the wrong addresses: it must match every use of the account or the key, and nothing else"
        return
    fi
    if [ "$(scan "$LESSON_DIR")" != "$hits_a" ]; then
        fail "your pattern finds the wrong addresses in these logs: it must match every use of the account or the key, and nothing else"
        return
    fi
}

# --- canary-hits.txt -----------------------------------------------------
check_hits() {
    if [ ! -f canary-hits.txt ]; then
        fail "there's no canary-hits.txt in the work folder yet: save the addresses in it, with > canary-hits.txt"
        return
    fi
    if [ -z "$(norm canary-hits.txt)" ]; then
        fail "canary-hits.txt is empty: grep found nothing. Is the pattern in quotes, as \"\$(cat pattern.txt)\", and did you give grep both logs?"
        return
    fi
    if norm canary-hits.txt | grep -q -e ' ' -e 'auth:' -e 'api:'; then
        fail "canary-hits.txt holds whole lines of the logs: keep only the address, the last field, with awk '{print \$NF}'"
        return
    fi
    got=$(norm canary-hits.txt)
    if [ -n "$(printf '%s\n' "$got" | sort | uniq -d)" ]; then
        fail "an address appears more than once in canary-hits.txt: list each address once, with sort -u"
        return
    fi
    got=$(printf '%s\n' "$got" | sort)
    if [ "$got" = "$hits_a" ]; then
        return
    fi
    for addr in $got; do
        if in_list "$addr" "$hits_a"; then
            continue
        fi
        if in_list "$addr" "$reports_a"; then
            fail "canary-hits.txt lists $addr, where the real svc-reports account signs in: only svc-reports-old is the canary"
        elif in_list "$addr" "$qa_a"; then
            fail "canary-hits.txt lists $addr, which used the QA team's test key: only the whole canary key counts"
        elif grep -q -F -e " $addr" "$LESSON_DIR/auth.log" "$LESSON_DIR/api.log" 2>/dev/null; then
            fail "canary-hits.txt lists $addr, which never used the canary account or key"
        else
            fail "canary-hits.txt has a line that isn't an address in the logs: save only the last field of each matching line"
        fi
        return
    done
    if ! in_list "$api_only_a" "$got"; then
        fail "canary-hits.txt is missing an address that only api.log shows: did you give grep both logs?"
        return
    fi
    if ! in_list "$auth_only_a" "$got"; then
        fail "canary-hits.txt is missing an address that only auth.log shows: did you give grep both logs?"
        return
    fi
    fail "canary-hits.txt is missing some of the addresses that used the account or the key"
}

pat=
check_pattern
check_hits
exit 0
