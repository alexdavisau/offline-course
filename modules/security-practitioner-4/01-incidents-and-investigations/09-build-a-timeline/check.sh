# build-a-timeline: bash timeline.sh USER prints every line whose user field
# is USER from badge.log (user=NAME, field 4), auth.log (field 7) and
# proxy.log (field 3), each line whole, with no carriage returns, in time
# order.
#
# The check runs a copy of timeline.sh with bash on six days from
# check-data/case-N (badge.log, auth.log, proxy.log; user.txt is the user,
# want.txt the answer, near.txt the lines of users whose names hold USER,
# mention.txt the lines that hold USER outside the user field):
#   0  the lesson's own logs, for bpatel
#   1  another day, for rtan
#   2  auth.log with Windows (CRLF) line endings
#   3  proxy.log ending with a blank line
#   4  jdean, with no lines in badge.log
#   5  every log written newest first
# Each likely mistake gets its own message: the user typed in rather than
# read from $1, carriage returns left on, no sort, sort -r, a log left out,
# other users' lines (plain grep), lines that mention USER elsewhere (grep
# -w), grep stopping a set -e script, and parts of lines. Blanks at either
# end of an output line and blank lines are ignored; carriage returns
# aren't.
. "$MODULE_DIR/_lib/scriptrun.sh"
D=$LESSON_DIR/check-data

script_ready timeline.sh || exit 0

# describe N USER: how a message names day N.
describe() {
    case $1 in
    0) echo "with the lesson's three logs" ;;
    1) echo "with another day's logs, for $2" ;;
    2) echo "with a day whose auth.log has Windows (CRLF) line endings" ;;
    3) echo "with a day whose proxy.log ends with a blank line" ;;
    4) echo "with a day when $2 has no lines in badge.log" ;;
    5) echo "with a day whose logs are written newest first" ;;
    esac
}

# missing_log FILE: prints the first log none of whose wanted lines is in
# the output, or nothing.
missing_log() {
    for log in badge auth proxy; do
        case $log in
        badge) pat=' door=' ;;
        auth) pat=' sshd\[' ;;
        proxy) pat='^[^ ]* [0-9.]* [^ ]* [A-Z]* http' ;;
        esac
        if grep -q "$pat" "$1" && ! grep -q "$pat" "$RUN_OUT.n"; then
            echo "$log.log"
            return
        fi
    done
}

# judge N: runs timeline.sh on day N and prints one fail line if it's
# wrong. Returns 1 after a failure.
judge() {
    n=$1
    user=$(tr -d '\r\n' <"$D/case-$n/user.txt")
    run_copy "put \"\$D/case-$n/badge.log\" badge.log; put \"\$D/case-$n/auth.log\" auth.log; put \"\$D/case-$n/proxy.log\" proxy.log" \
        timeline.sh "$user"
    w=$(describe "$n" "$user")
    if unbound; then
        fail "$w, timeline.sh stopped on a variable that was never set: under set -u, use \$1 for the user's name, and run it with one, as in bash timeline.sh $user"
        return 1
    fi
    if LC_ALL=C grep -q "$(printf '\r')" "$RUN_OUT"; then
        fail "$w, timeline.sh's lines still end with a carriage return from a Windows log: remove them with tr -d '\\r' before matching"
        return 1
    fi
    norm "$RUN_OUT" >"$RUN_OUT.n"
    norm "$D/case-$n/want.txt" >"$RUN_OUT.want"
    if cmp -s "$RUN_OUT.n" "$RUN_OUT.want"; then
        return 0
    fi
    if [ ! -s "$RUN_OUT.n" ]; then
        if [ "$n" = 4 ] && { [ "$RUN_CODE" = 0 ] || [ "$RUN_CODE" = 1 ]; }; then
            fail "$w, timeline.sh printed nothing: grep exits 1 when it finds nothing, which stops a set -e script there, even inside { }. End that grep with || true, or match with awk"
        elif [ "$RUN_CODE" != 0 ]; then
            fail "$w, timeline.sh stopped with an error (exit code $RUN_CODE) before printing anything: press Run to see it"
        elif [ "$user" != bpatel ]; then
            fail "$w, timeline.sh printed nothing: read the user's name from \$1, as bash timeline.sh $user gives it, rather than typing bpatel in"
        else
            fail "$w, timeline.sh printed nothing: print every line whose user is $user from all three logs"
        fi
        return 1
    fi
    sort "$RUN_OUT.n" >"$RUN_OUT.sorted"
    sort "$RUN_OUT.want" >"$RUN_OUT.wsorted"
    extra=$(comm -23 "$RUN_OUT.sorted" "$RUN_OUT.wsorted" | head -n 1)
    lost=$(comm -13 "$RUN_OUT.sorted" "$RUN_OUT.wsorted" | head -n 1)
    if [ -z "$extra" ] && [ -z "$lost" ]; then
        awk '{ l[NR] = $0 } END { for (i = NR; i > 0; i--) print l[i] }' "$RUN_OUT.want" >"$RUN_OUT.rev"
        if cmp -s "$RUN_OUT.n" "$RUN_OUT.rev"; then
            fail "$w, timeline.sh printed the right lines newest first: sort them oldest first, with sort and no -r"
        else
            fail "$w, timeline.sh printed the right lines, but not in time order: sort all of them together, as the Concept's { ...; } | sort does"
        fi
        return 1
    fi
    if [ -n "$extra" ]; then
        sort "$D/case-$n/near.txt" >"$RUN_OUT.near"
        sort "$D/case-$n/mention.txt" >"$RUN_OUT.mention"
        others=$(comm -23 "$RUN_OUT.sorted" "$RUN_OUT.wsorted" | comm -23 - "$RUN_OUT.near" | comm -23 - "$RUN_OUT.mention" | head -n 1)
        near=$(comm -12 "$RUN_OUT.sorted" "$RUN_OUT.near" | head -n 1)
        if [ -z "$others" ] && [ -n "$near" ]; then
            fail "$w, timeline.sh printed other users' lines, such as ${user}2's: grep matches any line holding the letters $user. Compare each log's user field itself, as the Concept's awk does"
            return 1
        fi
        if [ -z "$others" ]; then
            fail "$w, timeline.sh printed lines where $user appears outside the user field, in a badge note or a web address: grep -w still matches those. Compare each log's user field itself, as the Concept's awk does"
            return 1
        fi
        if [ "$(awk 'END { print NR }' "$RUN_OUT.n")" = "$(awk 'END { print NR }' "$RUN_OUT.want")" ] && [ -n "$lost" ]; then
            fail "$w, timeline.sh printed $user's lines changed or cut short: print each line whole, as the log has it"
            return 1
        fi
        fail "$w, timeline.sh printed lines that aren't about $user: keep only the lines whose user field is $user"
        return 1
    fi
    log=$(missing_log "$RUN_OUT.want")
    if [ -n "$log" ]; then
        if [ "$RUN_CODE" = 1 ]; then
            fail "$w, timeline.sh left out $log's lines and exited 1: if a grep found nothing, it stopped the set -e script there. End that grep with || true, or match with awk"
        else
            fail "$w, timeline.sh left out $log's lines: read all three logs, badge.log, auth.log and proxy.log"
        fi
        return 1
    fi
    if [ "$RUN_CODE" != 0 ]; then
        fail "$w, timeline.sh stopped with an error (exit code $RUN_CODE) part way through: press Run to see it"
    else
        fail "$w, timeline.sh missed some of $user's lines: each log puts the user in a different field, so match the right field in each"
    fi
    return 1
}

for day in 0 1 2 3 4 5; do
    judge "$day" || exit 0
done
exit 0
