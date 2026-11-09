# top-talkers: talkers.txt holds every outside destination in flows.csv (an
# address not starting 10.20.) with the bytes it received, largest first, one
# "total address" per line (either order), and exfil.txt only the top one.
#
# talkers.txt is compared with check-data/talkers.txt, and then with the
# table each listed mistake makes, so each gets its own message: flows
# counted instead of bytes (flows.txt), inside addresses kept (inside.txt),
# bytes summed by sender (source.txt), the CSV's header counted (a dst
# line), the right totals out of order, and a repeated address. exfil.txt
# must be the address in want.sh; the top address of each mistake's table
# gets its own message, and a total left beside the address its own. No
# planted address starts 10.200., so an unescaped dot (10.20.) gives the
# same answer here. check-data's files come from
# tools/fixtures/security-practitioner/gen.py. A trailing newline, carriage
# returns, blanks at either end of a line and blank lines are allowed. The
# working copy is never changed.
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

# talker_lines FILE: FILE's lines as "total address", whichever order they
# were written in; a line that isn't a number and one other field becomes
# "? line".
talker_lines() {
    norm "$1" | awk '{
        if (NF == 2 && $1 ~ /^[0-9]+$/) print $1, $2
        else if (NF == 2 && $2 ~ /^[0-9]+$/) print $2, $1
        else print "?", $0
    }'
}

# check_talkers: talkers.txt against check-data/talkers.txt (every outside
# destination with its byte total, largest first) and the tables each
# listed mistake makes (flows.txt: flows counted; inside.txt: inside
# addresses kept; source.txt: summed by sender).
check_talkers() {
    if [ ! -f talkers.txt ]; then
        fail "there's no talkers.txt in the work folder yet: save the ranking in it, ending the command with > talkers.txt"
        return
    fi
    talker_lines talkers.txt >"$TMP/talkers"
    if [ ! -s "$TMP/talkers" ]; then
        fail "talkers.txt is empty: total the bytes for each destination, drop the inside ones and rank them"
        return
    fi
    if cmp -s "$TMP/talkers" "$D/talkers.txt"; then
        return
    fi
    if grep -q '^? ' "$TMP/talkers"; then
        fail "each line of talkers.txt should hold a byte total and an address, separated by a space"
        return
    fi
    if awk '{ print $2 }' "$TMP/talkers" | grep -qx 'dst'; then
        fail "talkers.txt has a line for dst, the header's name for the column: skip the header line with NR > 1"
        return
    fi
    sort "$TMP/talkers" >"$TMP/talkers.sorted"
    for mistake in flows inside source; do
        sort "$D/$mistake.txt" >"$TMP/$mistake.sorted"
        if cmp -s "$TMP/talkers.sorted" "$TMP/$mistake.sorted"; then
            case $mistake in
            flows) fail "talkers.txt counts each destination's flows, not its bytes: add field 5, the bytes, rather than 1 for each flow" ;;
            inside) fail "talkers.txt lists inside addresses too: Larkspur's own addresses start 10.20., so drop them with grep -v ' 10\\.20\\.'" ;;
            source) fail "talkers.txt totals the bytes by sender, field 2: the destination, the address that received them, is field 3" ;;
            esac
            return
        fi
    done
    if awk '{ print $2 }' "$TMP/talkers" | grep -q '^10\.20\.'; then
        fail "talkers.txt lists inside addresses (10.20.): keep only the outside destinations"
        return
    fi
    sort "$D/talkers.txt" >"$TMP/want.sorted"
    if cmp -s "$TMP/talkers.sorted" "$TMP/want.sorted"; then
        fail "talkers.txt holds the right totals, but not largest first: rank them with sort -rn, the total first on each line"
        return
    fi
    awk '{ print $2 }' "$TMP/talkers" | sort >"$TMP/got.addresses"
    if [ -n "$(uniq -d "$TMP/got.addresses" | head -n 1)" ]; then
        fail "talkers.txt lists some addresses more than once: one line for each destination, with its total"
        return
    fi
    awk '{ print $2 }' "$D/talkers.txt" | sort >"$TMP/want.addresses"
    if cmp -s "$TMP/got.addresses" "$TMP/want.addresses"; then
        fail "talkers.txt lists the right destinations, but some totals are wrong: add up field 5, the bytes, for each destination, field 3"
    elif [ -n "$(comm -23 "$TMP/got.addresses" "$TMP/want.addresses" | head -n 1)" ]; then
        fail "talkers.txt lists addresses that aren't outside destinations in flows.csv: total the bytes by field 3, the destination"
    else
        fail "talkers.txt is missing some outside destinations: list every one, with its total"
    fi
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

check_talkers
check_exfil
exit 0
