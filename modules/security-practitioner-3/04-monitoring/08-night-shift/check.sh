# night-shift: checks one goal of the project, named by the first argument.
#
#   urgent     urgent.log: syslog.txt's lines with severity 0 to 3, whole,
#              in order (as filter-syslog checks it, on this night's data)
#   exfil      exfil.txt: only the outside destination in flows.csv that
#              received the most bytes (as top-talkers checks it)
#   noisy      noisy.txt: only the name of the rule that fired most in
#              alerts.csv (no two rules fired equally often)
#   precision  precision.txt: the percentage of alerts.csv's rows whose
#              verdict is true: 15, 15.0, 15.00, with or without %
#
# The planted answers, and what each listed mistake gives, come from
# check-data, which tools/fixtures/security-practitioner/gen.py writes. A
# trailing newline, carriage returns, blanks at either end of a line and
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

# is_address TEXT: TEXT looks like an IPv4 address.
is_address() {
    printf '%s\n' "$1" | grep -qx '[0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*'
}

# check_exfil: exfil.txt holds one line, only the address $exfil (from
# want.sh); $exfil_flows (flows counted), $exfil_inside (inside addresses
# kept) and $exfil_source (summed by sender) each get their own message.
check_exfil() {
    if [ ! -f exfil.txt ]; then
        fail "there's no exfil.txt in the work folder yet: save the address in it, ending the command with > exfil.txt"
        return
    fi
    norm exfil.txt >"$TMP/exfil"
    n=$(wc -l <"$TMP/exfil" | tr -d ' ')
    if [ "$n" = 0 ]; then
        fail "exfil.txt is empty: save the outside address that received the most bytes in it"
        return
    fi
    if [ "$n" != 1 ]; then
        fail "exfil.txt should hold one line, the address, but it has $n: keep only the top line of the ranking, with head -n 1"
        return
    fi
    got=$(cat "$TMP/exfil")
    if [ "$(printf '%s\n' "$got" | awk '{ print NF }')" != 1 ]; then
        fail "exfil.txt should hold only the address, with nothing before or after it: cut the total off with awk '{ print \$2 }' or cut"
        return
    fi
    if [ "$got" = "$exfil" ]; then
        return
    fi
    if [ "$got" = "$exfil_flows" ]; then
        fail "exfil.txt names the outside address with the most flows, a busy service sending many small ones: add up each destination's bytes, field 5, not 1 for each flow"
    elif [ "$got" = "$exfil_inside" ]; then
        fail "exfil.txt names an inside address: Larkspur's own addresses start 10.20., so drop them, with grep -v ' 10\\.20\\.' after the totals"
    elif [ "$got" = "$exfil_source" ]; then
        fail "exfil.txt names an outside address that sent Larkspur the most bytes: total the bytes by destination, field 3, not by sender, field 2"
    elif is_address "$got"; then
        fail "exfil.txt names the wrong address: total the bytes for each outside destination, then take the largest"
    else
        fail "exfil.txt should hold an address, from flows.csv's dst column"
    fi
}

# in_list WORD LIST: WORD is one of LIST's lines.
in_list() {
    printf '%s\n' "$2" | grep -qxF -e "$1"
}

# check_noisy: noisy.txt holds one line, only the rule $noisy (from
# want.sh). The rule with the most true alerts ($noisy_true), the busiest
# host ($busiest_host), the header's "rule" and a count left in front each
# get their own message.
check_noisy() {
    if [ ! -f noisy.txt ]; then
        fail "there's no noisy.txt in the work folder yet: save the rule's name in it, ending the command with > noisy.txt"
        return
    fi
    norm noisy.txt >"$TMP/noisy"
    n=$(wc -l <"$TMP/noisy" | tr -d ' ')
    if [ "$n" = 0 ]; then
        fail "noisy.txt is empty: save the name of the rule that fired most in it"
        return
    fi
    if [ "$n" != 1 ]; then
        fail "noisy.txt should hold one line, the rule's name, but it has $n: keep only the top line of the ranking, with head -n 1"
        return
    fi
    got=$(cat "$TMP/noisy")
    if [ "$(printf '%s\n' "$got" | awk '{ print NF }')" != 1 ]; then
        fail "noisy.txt should hold only the rule's name: cut the count off, as uniq -c prints it, with awk '{ print \$2 }'"
        return
    fi
    if [ "$got" = "$noisy" ]; then
        return
    fi
    if [ "$got" = "$noisy_true" ]; then
        fail "noisy.txt names the rule with the most true alerts: the noisiest rule is the one that fired most, true and false alike"
    elif [ "$got" = "rule" ]; then
        fail "noisy.txt holds rule, the header's name for the column: skip the header line, or leave it out before counting"
    elif in_list "$got" "$hosts"; then
        fail "noisy.txt names a host, from field 3: the rule's name is field 2 of alerts.csv"
    elif in_list "$got" "$noisy_rules"; then
        fail "noisy.txt names a rule that fired less than another: count each rule's alerts and take the largest count"
    else
        fail "noisy.txt should hold a rule's name, from alerts.csv's rule column"
    fi
}

# check_precision: precision.txt holds the share of true alerts as a
# percentage of all alerts: 15, with or without decimals and a % sign.
check_precision() {
    if [ ! -f precision.txt ]; then
        fail "there's no precision.txt in the work folder yet: save the percentage in it, ending the command with > precision.txt"
        return
    fi
    norm precision.txt >"$TMP/precision"
    n=$(wc -l <"$TMP/precision" | tr -d ' ')
    if [ "$n" = 0 ]; then
        fail "precision.txt is empty: save the percentage of alerts that were true in it"
        return
    fi
    if [ "$n" != 1 ]; then
        fail "precision.txt should hold one line, the percentage, but it has $n"
        return
    fi
    got=$(sed 's/[[:space:]]*%$//' "$TMP/precision")
    if ! printf '%s\n' "$got" | grep -qx '[0-9][0-9]*\(\.[0-9]*\)\{0,1\}'; then
        fail "precision.txt should hold only a number, such as 42 or 42.5, with a % sign after it if you like"
        return
    fi
    # The value, and what each likely slip gives, compared as numbers.
    v=$(printf '%s\n' "$got" | awk -v t="$true_alerts" -v n="$alerts" '{
        f = n - t
        if ($1 == t * 100 / n) print "right"
        else if ($1 == f * 100 / n) print "false"
        else if ($1 == t) print "count"
        else if ($1 == t / n) print "fraction"
        else if ($1 > 100) print "big"
        else if (int($1 * 10 + 0.5) == int(t * 1000 / f + 0.5) || int($1 + 0.5) == int(t * 100 / f + 0.5)) print "per-false"
        else print "other"
    }')
    case $v in
    right) ;;
    false) fail "precision.txt holds the share of false alerts: precision is the share that were true" ;;
    count) fail "precision.txt holds how many alerts were true, not the percentage: divide by all the alerts, then multiply by 100" ;;
    fraction) fail "precision.txt holds the share as a fraction: multiply it by 100 for a percentage" ;;
    big) fail "precision.txt holds more than 100, which can't be a share: true alerts divided by all alerts, times 100" ;;
    per-false) fail "precision.txt divides the true alerts by the false ones: divide by all the alerts, true and false" ;;
    *) fail "precision.txt isn't the share of true alerts: count the rows whose verdict is true, divide by all the alerts (not the header), and multiply by 100" ;;
    esac
}

case ${1:-} in
urgent) check_urgent "$D" "$decoy" ;;
exfil) check_exfil ;;
noisy) check_noisy ;;
precision) check_precision ;;
*) fail "check.sh was given no goal it knows: ${1:-none}" ;;
esac
exit 0
