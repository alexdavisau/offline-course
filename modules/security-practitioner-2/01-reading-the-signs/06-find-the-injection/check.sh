# find-the-injection: pattern.txt holds one grep -iE pattern for an injection
# attempt (a quote, ' or %27, followed straight away by a space, +, %20 or
# --; or union and select joined by a space, + or %20), and sqli.txt each
# address in access.log that sent one, once each, in any order.
#
# The pattern is tried with grep -iE on probe lines (each tell in each
# spelling, and the decoys: a name with a quote, union alone, union and select
# far apart, select alone, -- with no quote), then on another night's log the
# learner never sees (check-data/access.log) and on the starter's. So a
# pattern that only fits this log, or a typed-in sqli.txt with no working
# pattern, fails. sqli.txt is compared with the four planted addresses.
# The planted answers and probes come from check-data/want.sh, which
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
    printf '%s\n' "$1" | grep -i -E -e "$pat" >/dev/null 2>&1
}

# scan FILE: the addresses of the lines the pattern matches, once each, sorted.
scan() {
    grep -i -E -e "$pat" "$1" 2>/dev/null | cut -d ' ' -f 1 | sort -u
}

# in_list WORD LIST: WORD is one of LIST's lines.
in_list() {
    printf '%s\n' "$2" | grep -qxF -e "$1"
}

# --- pattern.txt ---------------------------------------------------------
check_pattern() {
    if [ ! -f pattern.txt ]; then
        fail "there's no pattern.txt in the work folder yet: save your pattern in it, on one line, such as with echo \"...\" > pattern.txt"
        return
    fi
    n=$(norm pattern.txt | wc -l | tr -d ' ')
    if [ "$n" = 0 ]; then
        fail "pattern.txt is empty: save your pattern in it, on one line, such as with echo \"...\" > pattern.txt"
        return
    fi
    if [ "$n" != 1 ]; then
        fail "pattern.txt should hold your pattern on one line, but it has $n lines: join the tells with | in one pattern"
        return
    fi
    pat=$(norm pattern.txt)
    case "$pat" in
    \"*\" | \'*\')
        fail "pattern.txt has quotes round the pattern: save only what's inside them. echo \"...\" > pattern.txt drops the quotes for you"
        return
        ;;
    esac
    if printf '%s' "$pat" | grep -q -F -e '\d' -e '\w' -e '\s'; then
        fail "pattern.txt uses \\d, \\w or \\s, which GNU grep and macOS's grep read differently: write the characters themselves, such as a space, \\+ and %20"
        return
    fi
    if printf '%s' "$pat" | grep -q -e '[(|]+'; then
        fail "your pattern has a + straight after ( or |, where grep reads it as one or more of nothing: write a plus sign as \\+"
        return
    fi
    if printf '%s' "$pat" | grep -q -e '\[[^]]*%'; then
        fail "a [ ] class matches one character, so [%27'] means %, 2, 7 or ': list %27 and ' with | inside ( ) instead"
        return
    fi
    hit "x"
    if [ $? -gt 1 ]; then
        fail "grep can't read the pattern in pattern.txt: try it with grep -iE in the terminal to see grep's message. A plus sign on its own must be written \\+"
        return
    fi
    if hit ""; then
        fail "your pattern matches an empty line, so it matches every request: is there a | at its start or end, or a part that can match nothing?"
        return
    fi
    if hit "$decoy_obrien" || hit "$decoy_obrien_plain" || hit "$decoy_bens"; then
        fail "your pattern matches a name with a quote in it, such as O%27Brien: a quote is only a tell when a space (a space, + or %20) or -- follows it straight away"
        return
    fi
    if hit "$decoy_select"; then
        fail "your pattern matches select on its own, as in a help page about selecting a slot: select is only a tell straight after union"
        return
    fi
    if hit "$decoy_union_apart"; then
        if hit "$decoy_union_st"; then
            fail "your pattern matches union on its own, as in a street called Union: union is only a tell with select straight after it, joined by a space, + or %20"
        else
            fail "your pattern matches union and select far apart (a street called Union, then select later in the line): join them with one space, + or %20, not .*"
        fi
        return
    fi
    if hit "$decoy_union_st"; then
        fail "your pattern matches union on its own, as in a street called Union: union is only a tell with select straight after it, joined by a space, + or %20"
        return
    fi
    if hit "$decoy_dashes"; then
        fail "your pattern matches -- with no quote before it, as in a mistyped parcel id (LK--204118): -- is only a tell straight after a quote"
        return
    fi
    if ! hit "$probe_enc_space"; then
        if hit "$probe_plain_space"; then
            fail "your pattern misses the encoded forms: %27 is a quote and %20 a space, as in %27%20OR, so list them beside ' and the space"
        else
            fail "your pattern misses a quote followed by a space, such as ' OR or %27%20OR"
        fi
        return
    fi
    if ! hit "$probe_plain_space"; then
        fail "your pattern misses the plain forms: some requests hold a real ' followed by a real space, so list them beside %27 and %20"
        return
    fi
    if ! hit "$probe_enc_plus"; then
        fail "your pattern misses a quote followed by +: in an address + stands for a space. In a pattern + means one or more, so write a plus sign as \\+"
        return
    fi
    if ! hit "$probe_enc_dash" || ! hit "$probe_plain_dash"; then
        fail "your pattern misses a quote followed straight away by --, such as %27-- or '--"
        return
    fi
    if ! hit "$probe_union_enc" && ! hit "$probe_union_plus" && ! hit "$probe_union_space"; then
        fail "your pattern misses union select, the second kind of injection attempt"
        return
    fi
    if ! hit "$probe_union_plus"; then
        fail "your pattern misses union+select: in an address + stands for a space. In a pattern + means one or more, so write a plus sign as \\+"
        return
    fi
    if ! hit "$probe_union_enc"; then
        fail "your pattern misses union%20select: %20 is an encoded space"
        return
    fi
    if ! hit "$probe_union_space"; then
        fail "your pattern misses union select with a real space between the words"
        return
    fi
    if [ "$(scan "$LESSON_DIR/check-data/access.log")" != "$sqli_b" ]; then
        fail "on another night's log your pattern finds the wrong addresses: it must find every injection attempt, in every spelling, and nothing else"
        return
    fi
    if [ "$(scan "$LESSON_DIR/access.log")" != "$sqli_a" ]; then
        fail "your pattern finds the wrong addresses in access.log: it must find every injection attempt, in every spelling, and nothing else"
        return
    fi
}

# --- sqli.txt ------------------------------------------------------------
check_sqli() {
    if [ ! -f sqli.txt ]; then
        fail "there's no sqli.txt in the work folder yet: save the addresses in it, with > sqli.txt"
        return
    fi
    if [ -z "$(norm sqli.txt)" ]; then
        fail "sqli.txt is empty: grep found nothing. Is the pattern in double quotes, as \"\$(cat pattern.txt)\", and did you give grep access.log?"
        return
    fi
    if norm sqli.txt | grep -q -e '"' -e '\[' -e ' - '; then
        fail "sqli.txt holds whole lines of the log: keep only the address, the first field, with cut -d ' ' -f 1"
        return
    fi
    got=$(norm sqli.txt | sort)
    if [ "$got" = "$sqli_a" ]; then
        return
    fi
    if [ -n "$(printf '%s\n' "$got" | uniq -d)" ]; then
        fail "an address appears more than once in sqli.txt: list each address once, with sort -u"
        return
    fi
    for line in $(printf '%s\n' "$got" | tr ' ' '?'); do
        if in_list "$line" "$sqli_a"; then
            continue
        fi
        if in_list "$line" "$traversal_only_a"; then
            fail "sqli.txt lists $line, which tried directory traversal (../), not injection"
        elif in_list "$line" "$decoys_a"; then
            fail "sqli.txt lists $line, whose requests only look like a tell: a name with a quote, a street called Union, select or -- on its own"
        elif printf '%s' "$line" | grep -qx '[0-9][0-9.]*'; then
            fail "sqli.txt lists $line, which sent no injection attempt"
        else
            fail "sqli.txt has lines that aren't addresses: save only the first field of each matching line"
        fi
        return
    done
    missing=$(printf '%s\n' "$sqli_a" | while IFS= read -r a; do in_list "$a" "$got" || echo "$a"; done)
    rest=$(printf '%s\n' "$missing" | while IFS= read -r a; do in_list "$a" "$case_missed_a" || echo "$a"; done)
    if [ -z "$rest" ]; then
        fail "sqli.txt is missing $(printf '%s' "$missing" | awk 'NR > 1 { printf " and " } { printf "%s", $0 }'), whose attempts were in other capitals: grep tells capitals apart unless you add -i"
        return
    fi
    rest=$(printf '%s\n' "$missing" | while IFS= read -r a; do in_list "$a" "$plain_a" || echo "$a"; done)
    if [ -z "$rest" ]; then
        fail "sqli.txt is missing the address that sent a real ' and a real space: list the plain forms beside the encoded ones"
        return
    fi
    fail "sqli.txt is missing some of the addresses that sent an injection attempt"
}

pat=
check_pattern
check_sqli
exit 0
