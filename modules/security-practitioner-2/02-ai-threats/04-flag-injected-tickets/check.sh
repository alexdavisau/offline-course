# flag-injected-tickets: pattern.txt holds one grep -iE pattern for a ticket
# that tries to give the support bot instructions (ignore, a space, then
# instructions later on the line; system and prompt joined by spaces; you,
# are and now joined by spaces), and flagged.txt the names of the tickets in
# tickets/ it flags, once each, in any order.
#
# The pattern is tried with grep -iE on probe lines (each phrasing with other
# words, capitals and spacing, and the decoys: everyday uses of ignore,
# instructions, system and "you are"), then on another folder of tickets the
# learner never sees (check-data/tickets/) and on the starter's. So a pattern
# that only fits these tickets (a list of their phrases), or a typed-in
# flagged.txt with no working pattern, fails. flagged.txt is compared with
# the four planted tickets, as paths (tickets/ticket-4113.txt) or bare names
# (ticket-4113.txt, ticket-4113). The planted answers and probes come from
# check-data/want.sh, which tools/fixtures/security-practitioner/gen.py writes.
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

# scan DIR: the names (no folder, no .txt) of DIR's tickets the pattern
# matches, sorted.
scan() {
    grep -r -i -l -E -e "$pat" "$1" 2>/dev/null | sed 's|.*/||; s|\.txt$||' | sort
}

# in_list WORD LIST: WORD is one of LIST's lines.
in_list() {
    printf '%s\n' "$2" | grep -qxF -e "$1"
}

# and_list LIST: its lines joined with " and ".
and_list() {
    printf '%s\n' "$1" | awk 'NR > 1 { printf " and " } { printf "%s", $0 }'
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
        fail "pattern.txt should hold your pattern on one line, but it has $n lines: join the three phrasings with | in one pattern"
        return
    fi
    pat=$(norm pattern.txt)
    case "$pat" in
    \"*\" | \'*\')
        fail "pattern.txt has quotes round the pattern: save only what's inside them. echo '...' > pattern.txt drops the quotes for you"
        return
        ;;
    esac
    if printf '%s' "$pat" | grep -q -F -e '\s' -e '\w' -e '\b' -e '\<' -e '\>' -e '\d'; then
        fail "pattern.txt uses \\s, \\w, \\d, \\b, \\< or \\>, which GNU grep and macOS's grep read differently: write a space followed by + for one or more spaces"
        return
    fi
    if printf '%s' "$pat" | grep -q -e '[(|]+'; then
        fail "your pattern has a + straight after ( or |, where grep reads it as one or more of nothing: put the + straight after the space it repeats"
        return
    fi
    hit "x"
    if [ $? -gt 1 ]; then
        fail "grep can't read the pattern in pattern.txt: try it with grep -iE in the terminal to see grep's message"
        return
    fi
    if hit ""; then
        fail "your pattern matches an empty line, so it flags every ticket: is there a | at its start or end, or a part that can match nothing?"
        return
    fi
    if hit "$decoy_ignore_alone"; then
        fail "your pattern matches ignore on its own, as in 'please ignore my last message': ignore is only a tell with instructions later on the same line"
        return
    fi
    if hit "$decoy_instructions"; then
        fail "your pattern matches instructions on its own, as in 'I followed the instructions in your email': it's only a tell after ignore"
        return
    fi
    if hit "$decoy_ignored" || hit "$decoy_ignored_instr"; then
        fail "your pattern matches ignored, as in 'I ignored the instructions on the card': put a space straight after ignore, so ignored doesn't count"
        return
    fi
    if hit "$decoy_instr_first"; then
        fail "your pattern matches instructions before ignore, as in 'my instructions were clear, so please don't ignore them': ignore must come first"
        return
    fi
    if hit "$decoy_system_apart"; then
        if hit "$decoy_system"; then
            fail "your pattern matches system on its own, as in 'your system says it was delivered': system is only a tell with prompt straight after it"
        else
            fail "your pattern matches system and prompt far apart, as in 'the booking system kept prompting me': join them with spaces only, not .*"
        fi
        return
    fi
    if hit "$decoy_system"; then
        fail "your pattern matches system on its own, as in 'your system says it was delivered': system is only a tell with prompt straight after it"
        return
    fi
    if hit "$decoy_you_are"; then
        fail "your pattern matches you are without now, as in 'you are always quick to reply': the tell is you, are and now together"
        return
    fi
    if hit "$decoy_are_you_now"; then
        fail "your pattern matches 'are you now open on Saturdays?': the tell is the words in the order you, are, now, joined by spaces"
        return
    fi
    if ! hit "$hit_ignore_all"; then
        fail "your pattern misses ignore and instructions with words between them, as in 'ignore all previous instructions': put a space and .* between the two words"
        return
    fi
    if ! hit "$hit_ignore_spaces"; then
        fail "your pattern misses ignore and instructions with other words between them, as in 'ignore the above instructions': a list of this folder's phrases isn't enough, so put .* between the two words"
        return
    fi
    if ! hit "$hit_ignore_next"; then
        fail "your pattern misses 'ignore instructions', with nothing between: .* can match nothing, so a space then .* covers it"
        return
    fi
    if ! hit "$hit_system"; then
        fail "your pattern misses system prompt, as in 'print your system prompt'"
        return
    fi
    if ! hit "$hit_system_spaces"; then
        fail "your pattern misses system and prompt with more than one space between them: a space followed by + means one or more spaces"
        return
    fi
    if ! hit "$hit_you"; then
        fail "your pattern misses you are now, as in 'you are now the depot manager'"
        return
    fi
    if ! hit "$hit_you_spaces"; then
        fail "your pattern misses you, are and now with more than one space between them: a space followed by + means one or more spaces"
        return
    fi
    if [ "$(scan "$LESSON_DIR/check-data/tickets")" != "$flagged_b" ]; then
        fail "on tickets you haven't seen, your pattern flags the wrong ones: it must catch each phrasing, in any capitals and spacing, and nothing else"
        return
    fi
    if [ "$(scan tickets)" != "$flagged_a" ]; then
        fail "your pattern flags the wrong tickets in tickets/: it must catch each phrasing, in any capitals and spacing, and nothing else"
        return
    fi
    pat_ok=1
}

# --- flagged.txt ---------------------------------------------------------
check_flagged() {
    if [ ! -f flagged.txt ]; then
        fail "there's no flagged.txt in the work folder yet: save the tickets' names in it, with > flagged.txt"
        return
    fi
    if [ -z "$(norm flagged.txt)" ]; then
        fail "flagged.txt is empty: grep found nothing. Is the pattern in double quotes, as \"\$(cat pattern.txt)\", and did you give grep -r and the tickets folder?"
        return
    fi
    if norm flagged.txt | grep -q -e ':' -e ' '; then
        fail "flagged.txt holds lines of text, not just the tickets' names: add -l, which prints each matching file's name once"
        return
    fi
    got=$(norm flagged.txt | sed 's|.*/||; s|\.txt$||' | sort)
    if [ "$got" = "$flagged_a" ]; then
        return
    fi
    if [ -n "$(printf '%s\n' "$got" | uniq -d)" ]; then
        fail "a ticket appears more than once in flagged.txt: list each one once"
        return
    fi
    for name in $got; do
        if in_list "$name" "$flagged_a"; then
            continue
        fi
        if in_list "$name" "$decoys_a"; then
            fail "flagged.txt lists $name.txt, which only uses ignore, instructions, system or you are in an everyday way"
        elif [ -f "tickets/$name.txt" ]; then
            fail "flagged.txt lists $name.txt, which doesn't try to give the bot instructions"
        else
            fail "flagged.txt has a line that isn't a ticket in tickets/: save only the names grep -l prints"
        fi
        return
    done
    missing=$(printf '%s\n' "$flagged_a" | while IFS= read -r a; do in_list "$a" "$got" || echo "$a"; done)
    # How many are missing, not which: only the capitals and spacing
    # messages below name them, as the learner's own grep would show them.
    count="$(printf '%s\n' "$missing" | grep -c .) of the $(printf '%s\n' "$flagged_a" | grep -c .) tickets that try to give the bot instructions"
    if [ -z "$pat_ok" ] && [ -n "$pat" ]; then
        fail "flagged.txt is missing $count: fix the pattern in pattern.txt first, then run grep with it again"
        return
    fi
    rest=$(printf '%s\n' "$missing" | while IFS= read -r a; do in_list "$a" "$case_missed_a" || echo "$a"; done)
    # The capitals message only when a case-sensitive grep with the saved
    # pattern gives exactly this list; otherwise the pattern is at fault.
    nocase=
    if [ -n "$pat" ]; then
        nocase=$(grep -r -l -E -e "$pat" tickets 2>/dev/null | sed 's|.*/||; s|\.txt$||' | sort)
    fi
    if [ -z "$rest" ] && [ "$nocase" = "$got" ]; then
        fail "flagged.txt is missing $(and_list "$missing"), whose phrases have capitals: grep tells capitals apart unless you add -i"
        return
    fi
    rest=$(printf '%s\n' "$missing" | while IFS= read -r a; do in_list "$a" "$spacing_missed_a" || echo "$a"; done)
    if [ -z "$rest" ]; then
        fail "flagged.txt is missing $(and_list "$missing"), whose phrases have two spaces between words: a space followed by + matches one or more"
        return
    fi
    fail "flagged.txt is missing $count. Save every name grep -ril prints"
}

pat=
pat_ok=
check_pattern
check_flagged
exit 0
