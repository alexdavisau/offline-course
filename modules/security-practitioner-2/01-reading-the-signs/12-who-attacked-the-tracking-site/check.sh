# Checks one goal of the who-attacked-the-tracking-site project, named by the
# first argument: attackers, traversal, sprayer, first or ua.
#
# Every goal runs night.sh with bash, twice, each time in a fresh copy of the
# work folder with any result files removed first: run A on the starter's
# access.log and auth.log, run B with check-data's in their place (another
# night: other addresses, the same edges: injection in plain, encoded and
# mixed-capital forms, traversal in plain, encoded and mixed forms, a request
# that is both, a request holding both a plain and an encoded climb, decoys,
# a brute-forcer, a busy office address, and addresses that start with the
# sprayer's and the scanner's, seen first). So typed-in answers, files made by
# hand, and a script that knows this night's values all fail. The working copy
# is never changed. The planted answers, and what each likely mistake gives
# instead, come from check-data/want.sh, which
# tools/fixtures/security-practitioner/gen.py writes.
# POSIX sh only (sh, dash, bash, macOS sh); BSD and GNU tools alike.
set -f
LC_ALL=C
export LC_ALL
. "$LESSON_DIR/check-data/want.sh"

fail() {
    printf '{"fail": "%s"}\n' "$(printf '%s' "$1" | tr '\n\t\r' '   ' | sed 's/\\/\\\\/g; s/"/\\"/g')"
}

# lines FILE: the file's lines, carriage returns and blanks at either end
# gone, blank lines dropped.
lines() {
    tr -d '\r' <"$1" | sed 's/[[:space:]]*$//; s/^[[:space:]]*//' | awk 'NF'
}

# one FILE: the file's one line; "" if it's empty, "+" if it has more.
one() {
    n=$(lines "$1" | wc -l | tr -d ' ')
    if [ "$n" = 0 ]; then
        echo ""
    elif [ "$n" != 1 ]; then
        echo "+"
    else
        lines "$1"
    fi
}

# last FILE: the last word of the file's one line (a count in front allowed).
last() {
    v=$(one "$1")
    case "$v" in
    "" | "+") echo "$v" ;;
    *) printf '%s\n' "$v" | awk '{ print $NF }' ;;
    esac
}

# number FILE: the first word of the file's one line (wc -l's padding allowed).
number() {
    v=$(one "$1")
    case "$v" in
    "" | "+") echo "$v" ;;
    *) printf '%s\n' "$v" | awk '{ print $1 }' ;;
    esac
}

# unquoted FILE: the file's one line, one pair of wrapping double quotes gone.
unquoted() {
    one "$1" | sed 's/^"\(.*\)"$/\1/'
}

goal=$1
case "$goal" in
attackers) out=attackers.txt ;;
traversal) out=traversal.txt ;;
sprayer) out=sprayer.txt ;;
first) out=first-success.txt ;;
ua) out=ua.txt ;;
*)
    fail "unknown goal $goal"
    exit 0
    ;;
esac

if [ ! -f night.sh ]; then
    fail "there's no night.sh in the work folder: press Reset to get it back"
    exit 0
fi
if [ -z "$(grep -v '^[[:space:]]*#' night.sh | grep -v '^[[:space:]]*set ' | tr -d ' \t\r\n')" ]; then
    fail "night.sh has no commands yet: write the steps in it, then press Run to try it"
    exit 0
fi
if LC_ALL=C grep -q "$(printf '\r')" night.sh; then
    fail "night.sh has Windows line endings, which bash can't read: save it with Unix (LF) line endings"
    exit 0
fi
if ! command -v bash >/dev/null 2>&1; then
    fail "couldn't find bash to run night.sh"
    exit 0
fi

TOP=$(mktemp -d "${TMPDIR:-/tmp}/night.XXXXXX" 2>/dev/null) || {
    fail "couldn't copy the work folder"
    exit 0
}
trap 'rm -rf "$TOP"' EXIT

# run NAME: copies the work folder to $TOP/NAME, removes the result files,
# swaps in check-data's logs for run b, and runs bash night.sh there.
run() {
    mkdir "$TOP/$1" && cp -R . "$TOP/$1/work" 2>/dev/null || {
        fail "couldn't copy the work folder"
        exit 0
    }
    (
        cd "$TOP/$1/work" || exit 1
        rm -f attackers.txt traversal.txt sprayer.txt first-success.txt ua.txt
        if [ "$1" = b ]; then
            cp "$LESSON_DIR/check-data/access.log" access.log
            cp "$LESSON_DIR/check-data/auth.log" auth.log
        fi
        bash night.sh </dev/null >"$TOP/$1/out" 2>"$TOP/$1/err"
        echo $? >"$TOP/$1/status"
    )
}
run a
run b
A=$TOP/a/work
B=$TOP/b/work

# missing: run A wrote no $out; says why.
missing() {
    if ! grep -v '^[[:space:]]*#' night.sh | grep -qE "(>|tee[^|]*)[[:space:]]*[\"']?(\./)?${out%.txt}\.txt"; then
        if [ -f "$out" ]; then
            fail "night.sh doesn't write $out: the $out in the work folder was made some other way. Put the command that makes it in night.sh, ending > $out"
        else
            fail "night.sh doesn't write $out yet: end the step's command with > $out"
        fi
    elif [ -s "$TOP/a/err" ]; then
        fail "night.sh stopped with an error before writing $out: press Run to see it"
    elif [ "$(cat "$TOP/a/status")" != 0 ]; then
        fail "night.sh stopped before writing $out: with set -e, a command that fails, such as a grep that finds nothing, ends the script. Check the earlier steps' files"
    else
        fail "night.sh ran, but left no $out in the work folder: write it there, ending the command with > $out"
    fi
}

# empty MESSAGE: run A's $out is empty; says why, an error first.
empty() {
    if [ -s "$TOP/a/err" ]; then
        fail "$out is empty, and night.sh stopped with an error: press Run to see it"
    else
        fail "$1"
    fi
}

typed_in() {
    fail "with another night's logs, night.sh still writes this night's $out: work it out from the files, not typed in"
}

[ -f "$A/$out" ] || {
    missing
    exit 0
}

# stopped_b: run B wrote no $out because night.sh stopped early; says so.
stopped_b() {
    [ ! -f "$B/$out" ] || return 1
    fail "with another night's logs, night.sh stopped before writing $out: an earlier step fails there, so get the goals before this one passing first"
}

case "$goal" in
attackers)
    got=$(lines "$A/attackers.txt" | sort)
    if [ "$got" = "$attackers_a" ]; then
        got_b=$(lines "$B/attackers.txt" 2>/dev/null | sort)
        if stopped_b; then
            :
        elif [ "$got_b" = "$attackers_b" ]; then
            :
        elif [ "$got_b" = "$attackers_a" ]; then
            typed_in
        elif [ "$got_b" = "$attackers_case_b" ]; then
            fail "with another night's logs, attackers.txt is missing an address whose attempt was in other capitals: add -i"
        else
            fail "with another night's logs, attackers.txt is wrong: list each address with an injection or traversal attempt, from the file"
        fi
    elif [ -z "$got" ]; then
        empty "attackers.txt is empty: grep access.log with -iE for both kinds of attempt, then keep the first field"
    elif printf '%s\n' "$got" | grep -q -e '"' -e '\[' -e ' - '; then
        fail "attackers.txt holds whole lines of the log: keep only the address, the first field, with cut -d ' ' -f 1"
    elif [ -n "$(printf '%s\n' "$got" | uniq -d)" ]; then
        fail "an address appears more than once in attackers.txt: list each address once, with sort -u"
    elif [ "$got" = "$attackers_inj_only_a" ]; then
        fail "attackers.txt has the injection attempts but not the traversal ones: add the traversal pattern, joined with |"
    elif [ "$got" = "$attackers_trav_only_a" ]; then
        fail "attackers.txt has the traversal attempts but not the injection ones: add the injection pattern, joined with |"
    elif [ "$got" = "$attackers_case_a" ]; then
        fail "attackers.txt is missing an address whose attempts were in other capitals: grep tells capitals apart unless you add -i"
    else
        fail "attackers.txt should list each address that sent an injection or a traversal attempt, once each"
    fi
    ;;
traversal)
    got=$(number "$A/traversal.txt")
    if [ "$got" = "$traversal_a" ]; then
        got_b=$(number "$B/traversal.txt" 2>/dev/null)
        if stopped_b; then
            :
        elif [ "$got_b" = "$traversal_b" ]; then
            :
        elif [ "$got_b" = "$traversal_a" ]; then
            typed_in
        else
            fail "with another night's logs, traversal.txt is wrong: count the traversal requests, from the file"
        fi
    elif [ -z "$got" ]; then
        empty "traversal.txt is empty: count the matching lines with wc -l > traversal.txt"
    elif [ "$got" = "+" ] || ! printf '%s' "$got" | grep -qx '[0-9][0-9]*'; then
        fail "traversal.txt should hold one whole number, such as wc -l prints"
    elif [ "$got" = "$traversal_o_a" ]; then
        fail "traversal.txt counts each ../ separately, as grep -o does: a request counts once, so count lines, with wc -l on grep's lines"
    elif [ "$got" = "$traversal_sum_a" ]; then
        fail "traversal.txt adds a plain count and an encoded count: a request holding both is counted twice, and mixed ones such as ..%2f by neither. Use one pattern that accepts every form"
    elif [ "$got" = "$traversal_case_a" ]; then
        fail "traversal.txt misses requests written in capitals, such as %2E%2E%2F: add -i"
    elif [ "$got" = "$traversal_plain_a" ]; then
        fail "traversal.txt counts only the plain ../: a dot can be %2e and a slash %2f, in any capitals"
    elif [ "$got" = "$traversal_whole_a" ]; then
        fail "traversal.txt misses mixed forms such as ..%2f or %2e%2e/: let each dot and the slash be plain or encoded on its own"
    elif [ "$got" = "$traversal_dots_a" ]; then
        fail "traversal.txt counts two dots with no slash, as in a file called manual..v2.pdf: a slash, / or %2f, must follow the dots"
    else
        fail "traversal.txt should hold how many requests hold two dots (. or %2e) then a slash (/ or %2f), in any capitals"
    fi
    ;;
sprayer)
    got=$(last "$A/sprayer.txt")
    if [ "$got" = "$sprayer_a" ]; then
        got_b=$(last "$B/sprayer.txt" 2>/dev/null)
        if stopped_b; then
            :
        elif [ "$got_b" = "$sprayer_b" ]; then
            :
        elif [ "$got_b" = "$sprayer_a" ]; then
            typed_in
        elif [ "$got_b" = "$sprayer_fixed_b" ]; then
            fail "with another night's logs, sprayer.txt is wrong: an unknown account's line has two more words, so fixed field numbers pick up the wrong words there. Count from the end, with \$NF and \$(NF-2)"
        else
            fail "with another night's logs, sprayer.txt is wrong: count the different accounts each address failed against, from the file"
        fi
    elif [ -z "$got" ]; then
        empty "sprayer.txt is empty: keep the failed lines, print the address and account, then count"
    elif [ "$got" = "+" ]; then
        fail "sprayer.txt should hold one line, the address: keep the first line of the ranking with head -n 1"
    elif [ "$got" = "$sprayer_total_a" ]; then
        fail "sprayer.txt names the address with the most failures, but they were all for one account: that's brute force. Drop repeated address and account pairs with sort -u before uniq -c, to count different accounts"
    elif [ "$got" = "$sprayer_all_a" ]; then
        fail "sprayer.txt names the head office's address, whose sign-ins mostly succeed: count only the failed lines"
    else
        fail "sprayer.txt names the wrong address: count the different accounts each address failed against, and take the highest"
    fi
    ;;
first)
    got=$(one "$A/first-success.txt")
    if [ "$(last "$A/sprayer.txt" 2>/dev/null)" != "$sprayer_a" ]; then
        fail "first-success.txt depends on the sprayer's address, and sprayer.txt isn't right yet: get that goal passing first"
    elif [ "$got" = "$first_a" ]; then
        got_b=$(one "$B/first-success.txt" 2>/dev/null)
        if stopped_b; then
            :
        elif [ "$got_b" = "$first_b" ]; then
            :
        elif [ "$(last "$B/sprayer.txt" 2>/dev/null)" != "$sprayer_b" ]; then
            fail "with another night's logs, sprayer.txt is wrong, so first-success.txt is too: get the sprayer goal passing first"
        elif [ "$got_b" = "$first_a" ]; then
            typed_in
        elif [ "$got_b" = "$first_prefix_b" ]; then
            fail "with another night's logs, first-success.txt is another address's success: one that starts with the sprayer's. Anchor the address, as \"^\$ip \" does"
        else
            fail "with another night's logs, first-success.txt is wrong: take the sprayer's first successful sign-in, from the file"
        fi
    elif [ -z "$got" ]; then
        empty "first-success.txt is empty: keep the successful sign-ins, then the sprayer's, then the first"
    elif [ "$got" = "+" ]; then
        fail "first-success.txt should hold one line, the timestamp: keep the first with head -n 1"
    elif [ "$got" = "$first_prefix_a" ]; then
        fail "first-success.txt is the first success of 198.51.100.44, whose address starts with the sprayer's: anchor the address, as \"^\$ip \" does"
    elif [ "$got" = "$first_last_a" ]; then
        fail "first-success.txt is the sprayer's last success, not its first: the log is in time order, so take the first line with head -n 1"
    elif [ "$got" = "$first_any_a" ]; then
        fail "first-success.txt is the night's first successful sign-in by anyone: keep only the sprayer's"
    elif printf '%s' "$got" | grep -qF -e "$first_a"; then
        fail "first-success.txt holds more than the timestamp: save only the time, the first field of the log line"
    else
        fail "first-success.txt should hold the timestamp of the sprayer's first successful sign-in, as the log writes it"
    fi
    ;;
ua)
    got=$(unquoted "$A/ua.txt")
    if [ "$got" = "$ua_a" ]; then
        got_b=$(unquoted "$B/ua.txt" 2>/dev/null)
        if stopped_b; then
            :
        elif [ "$got_b" = "$ua_b" ]; then
            :
        elif [ "$got_b" = "$ua_a" ]; then
            typed_in
        elif [ "$got_b" = "$ua_prefix_b" ]; then
            fail "with another night's logs, ua.txt is another address's user agent: one that starts with the busiest address. Anchor the address, as \"^\$ip \" does"
        else
            fail "with another night's logs, ua.txt is wrong: find the busiest address and its user agent, from the file"
        fi
    elif [ -z "$got" ]; then
        empty "ua.txt is empty: find the address with the most requests, then the last quoted part of one of its lines"
    elif [ "$got" = "+" ]; then
        fail "ua.txt should hold one line, the user agent: keep one with head -n 1"
    elif [ "$got" = "$ua_prefix_a" ]; then
        fail "ua.txt is the user agent of 203.0.113.91, whose address starts with the busiest one: anchor the address, as \"^\$ip \" does"
    elif printf '%s' "$got" | grep -qF -e "$ua_a"; then
        fail "ua.txt holds more than the user agent: cut the line at its double quotes, with cut -d '\"', and keep the last quoted part"
    else
        fail "ua.txt should hold the user agent of the address that sent the most requests: the last quoted part of its lines"
    fi
    ;;
esac
exit 0
