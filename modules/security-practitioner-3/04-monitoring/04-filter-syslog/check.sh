# filter-syslog: urgent.log holds every line of syslog.txt whose severity
# (its PRI's remainder after dividing by 8) is 0 to 3, whole and unchanged,
# in syslog.txt's order.
#
# urgent.log is compared with check-data/urgent.txt, and then with what each
# listed mistake keeps, so each gets its own message: the whole PRI tested
# ($2 <= 3), / for % ($2 / 8 <= 3), < 3 for <= 3, and the urgent lines whose
# message holds a < or > dropped. Lines out of order, lines from severity 4
# to 7 (and the line whose message holds <3>, from want.sh), lines that
# aren't syslog.txt's as they are, and repeated lines each get one too.
# check-data's files come from tools/fixtures/security-practitioner/gen.py.
# A trailing newline, carriage returns, blanks at either end of a line and
# blank lines are allowed. The working copy is never changed.
# POSIX sh only (sh, dash, bash, macOS sh); BSD and GNU tools alike.
set -f
LC_ALL=C
export LC_ALL

fail() {
    printf '{"fail": "%s"}\n' "$(printf '%s' "$1" | tr '\n\t\r' '   ' | sed 's/\\/\\\\/g; s/"/\\"/g')"
}

# norm FILE: carriage returns and blanks at either end of a line gone,
# blank lines dropped.
norm() {
    tr -d '\r' <"$1" | sed 's/[[:space:]]*$//; s/^[[:space:]]*//' | awk 'NF'
}

TMP=$(mktemp -d "${TMPDIR:-/tmp}/monitor.XXXXXX" 2>/dev/null) || {
    fail "couldn't make a folder for the check"
    exit 0
}
trap 'rm -rf "$TMP"' EXIT
D="$LESSON_DIR/check-data"
. "$D/want.sh"

# check_urgent DATA: urgent.log against DATA/urgent.txt (the lines of the
# lesson's own syslog.txt with severity 0 to 3, in order) and against what
# each listed mistake keeps (DATA/by-pri.txt: $2 <= 3; divided.txt:
# $2 / 8 <= 3; below-3.txt: < 3; no-angle.txt: the lines whose message holds
# a < or > dropped). DECOY is the line whose message holds a <digit>.
check_urgent() {
    if [ ! -f urgent.log ]; then
        fail "there's no urgent.log in the work folder yet: save the urgent lines in it, ending the command with > urgent.log"
        return
    fi
    norm urgent.log >"$TMP/got"
    if [ ! -s "$TMP/got" ]; then
        fail "urgent.log is empty: keep the lines whose severity is 0 to 3, and end the command with > urgent.log"
        return
    fi
    if cmp -s "$TMP/got" "$1/urgent.txt"; then
        return
    fi
    sort "$TMP/got" >"$TMP/got.sorted"
    sort "$LESSON_DIR/syslog.txt" >"$TMP/all.sorted"
    sort "$1/urgent.txt" >"$TMP/want.sorted"
    if [ -n "$(uniq -d "$TMP/got.sorted" | head -n 1)" ]; then
        fail "urgent.log holds some lines more than once: save each urgent line once, with > (which replaces the file), not >>"
        return
    fi
    if [ -n "$(comm -23 "$TMP/got.sorted" "$TMP/all.sorted" | head -n 1)" ]; then
        if grep -qv '^<[0-9][0-9]*>' "$TMP/got"; then
            fail "urgent.log's lines should be whole lines of syslog.txt, each starting with its <PRI>: a condition with no { } prints the whole line, as it was"
        else
            fail "urgent.log has lines that aren't in syslog.txt as they are: save whole lines, unchanged"
        fi
        return
    fi
    for mistake in by-pri divided below-3 no-angle; do
        if cmp -s "$TMP/got" "$1/$mistake.txt"; then
            case $mistake in
            by-pri) fail "urgent.log keeps the lines whose whole PRI is 3 or less, but the PRI holds the facility too: the severity is the remainder after dividing by 8, \$2 % 8" ;;
            divided) fail "urgent.log tests the PRI divided by 8, which is the facility, not the severity: the severity is the remainder, \$2 % 8, not \$2 / 8" ;;
            below-3) fail "urgent.log is missing the severity 3 (Error) lines: 0 to 3 includes 3, so test <= 3, not < 3" ;;
            no-angle) fail "urgent.log is missing the urgent lines whose message holds a < or a >: they split into more fields, but \$2 is still the PRI, so test only \$2 and print the whole line" ;;
            esac
            return
        fi
    done
    if cmp -s "$TMP/got.sorted" "$TMP/want.sorted"; then
        fail "urgent.log holds the right lines, but not in syslog.txt's order: keep them in the order they came, without sort"
        return
    fi
    extra=$(comm -23 "$TMP/got.sorted" "$TMP/want.sorted")
    if [ -n "$extra" ]; then
        if [ "$extra" = "$2" ]; then
            fail "urgent.log holds a line whose message has a number in angle brackets, but only the PRI at the very start of a line gives its severity, and that line's isn't 0 to 3"
        elif ! awk -F'[<>]' '$2 % 8 <= 2 { f = 1 } END { exit !f }' "$TMP/got"; then
            fail "urgent.log holds lines with severity 4 to 7 and none of 0 to 2: a lower number is more urgent (0 is Emergency, 7 is Debug), so keep 0 to 3 with <= 3"
        else
            fail "urgent.log holds lines with severity 4 to 7 (Warning to Debug): keep only the lines whose severity is 0 to 3"
        fi
        return
    fi
    fail "urgent.log is missing some urgent lines: keep every line whose severity, \$2 % 8, is 0 to 3"
}

check_urgent "$D" "$decoy"
exit 0
