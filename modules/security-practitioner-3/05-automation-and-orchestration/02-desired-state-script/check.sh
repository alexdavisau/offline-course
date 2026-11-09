# desired-state-script: drift.sh BASELINE CURRENT prints each drifted
# setting's line from CURRENT (name=value), one per line, in sorted order,
# and exits 1 if any drifted, 0 if none did.
#
# The check runs a copy of drift.sh with bash on six pairs from check-data
# (approved-N.txt and server-N.txt; want-N.txt is the output, old-N.txt the
# baseline's lines for the same settings):
#   0  the lesson's own baseline.txt and current.txt (two drifted)
#   1  one drifted, the lines in another order
#   2  nothing drifted, the lines in another order: no output, exit 0
#   3  a value holding = drifted (and one more)
#   4  one value changed only its capitals, another gained a trailing space:
#      both count
#   5  four drifted, in neither file's order
# Pairs 1 to 5 run as approved.txt and tonight.txt, with no baseline.txt
# or current.txt in the copy, so a script that reads those by name fails.
# Each likely mistake gets its own message: not sorting first, the
# baseline's values, the > prefix left on, names only, no || true under
# set -e, always exiting 0, the wrong order. Blanks at either end of an
# output line, carriage returns and blank lines are ignored.
. "$MODULE_DIR/_lib/scriptrun.sh"
D=$LESSON_DIR/check-data

script_ready drift.sh || exit 0

# describe N: how a message names pair N.
describe() {
    case $1 in
    0) echo "with the lesson's baseline.txt and current.txt" ;;
    1) echo "with another server's pair (one setting drifted, the lines in another order)" ;;
    2) echo "with a pair whose settings all match, listed in different orders" ;;
    3) echo "with a pair where a value holding = drifted" ;;
    4) echo "with a pair where one value changed only its capitals and another gained a space at its end" ;;
    5) echo "with a pair where four settings drifted" ;;
    esac
}

# judge N: runs drift.sh on pair N and prints one fail line if it's wrong.
# Returns 1 after a failure.
judge() {
    n=$1
    if [ "$n" = 0 ]; then
        run_copy 'put "$D/approved-0.txt" baseline.txt; put "$D/server-0.txt" current.txt' \
            drift.sh baseline.txt current.txt
    else
        run_copy "rm -rf baseline.txt current.txt; put \"\$D/approved-$n.txt\" approved.txt; put \"\$D/server-$n.txt\" tonight.txt" \
            drift.sh approved.txt tonight.txt
    fi
    w=$(describe "$n")
    norm "$RUN_OUT" >"$RUN_OUT.n"
    norm "$D/want-$n.txt" >"$RUN_OUT.want"
    norm "$D/old-$n.txt" >"$RUN_OUT.old"
    if [ "$n" != 0 ] && grep -q -e 'baseline\.txt' -e 'current\.txt' "$RUN_ERR"; then
        fail "$w, drift.sh still looked for baseline.txt or current.txt: read the two files it's given, \"\$1\" and \"\$2\", not those names"
        return 1
    fi
    if [ ! -s "$RUN_OUT.want" ]; then
        if [ -s "$RUN_OUT.n" ]; then
            if grep -q '^[<>]' "$RUN_OUT.n" || ! cmp -s "$RUN_OUT.n" "$RUN_OUT.old"; then
                fail "$w, drift.sh printed lines, but nothing drifted: the same settings in another order aren't drift, so sort both files before diff compares them"
            fi
            return 1
        fi
        case $RUN_CODE in
        0) return 0 ;;
        1) fail "$w, drift.sh printed nothing, as it should, but exited 1, not 0: under set -e a failing pipeline stops the script, and grep exits 1 when it finds nothing, so end that pipeline with || true" ;;
        *) fail "$w, drift.sh stopped with an error (exit code $RUN_CODE): press Run to see it" ;;
        esac
        return 1
    fi
    if [ ! -s "$RUN_OUT.n" ]; then
        case $RUN_CODE in
        0) fail "$w, drift.sh printed nothing, but settings had drifted: compare whole name=value lines, so a changed value shows, not only the names" ;;
        1) fail "$w, drift.sh printed nothing and exited 1: under set -e, diff exiting 1 (the files differ) stops the script before it prints. End that pipeline with || true" ;;
        *) fail "$w, drift.sh stopped with an error (exit code $RUN_CODE) before printing anything: press Run to see it" ;;
        esac
        return 1
    fi
    if cmp -s "$RUN_OUT.n" "$RUN_OUT.want"; then
        case $RUN_CODE in
        1) return 0 ;;
        0) fail "$w, drift.sh printed the right lines but exited 0: exit 1 when any setting drifted, so a job that runs it can tell" ;;
        *) fail "$w, drift.sh printed the right lines but exited $RUN_CODE: exit 1 when any setting drifted, 0 when none did" ;;
        esac
        return 1
    fi
    if grep -q '^>' "$RUN_OUT.n"; then
        fail "$w, drift.sh's lines still start with diff's > mark: remove it, with its space, so each line is name=value"
        return 1
    fi
    if cmp -s "$RUN_OUT.n" "$RUN_OUT.old"; then
        fail "$w, drift.sh printed the baseline's values: print the line from CURRENT, the second file, which diff marks with >"
        return 1
    fi
    sort "$RUN_OUT.want" "$RUN_OUT.old" >"$RUN_OUT.both"
    sort "$RUN_OUT.n" >"$RUN_OUT.sorted"
    if cmp -s "$RUN_OUT.sorted" "$RUN_OUT.both"; then
        fail "$w, drift.sh printed the baseline's lines as well as the current ones: keep only the lines diff marks with >"
        return 1
    fi
    if [ "$(cut -d = -f 1 "$RUN_OUT.want")" = "$(cat "$RUN_OUT.n")" ]; then
        fail "$w, drift.sh printed only the settings' names: print each drifted setting's whole line from CURRENT, name=value"
        return 1
    fi
    if [ "$(sort "$RUN_OUT.want")" = "$(cat "$RUN_OUT.sorted")" ]; then
        fail "$w, drift.sh printed the right lines in the wrong order: print them in sorted order, as sort gives them"
        return 1
    fi
    sort "$D/server-$n.txt" | sed 's/[[:space:]]*$//' >"$RUN_OUT.server"
    if [ -z "$(comm -23 "$RUN_OUT.sorted" "$RUN_OUT.server" | head -n 1)" ] &&
        [ -n "$(comm -23 "$RUN_OUT.sorted" "$RUN_OUT.both" | head -n 1)" ]; then
        fail "$w, drift.sh listed settings that hadn't drifted: the two files list their settings in different orders, so sort both before diff compares them"
        return 1
    fi
    if [ -z "$(comm -23 "$RUN_OUT.sorted" "$RUN_OUT.both" | head -n 1)" ]; then
        if [ "$n" = 4 ]; then
            fail "$w, drift.sh missed one: compare values exactly, character for character. A change of capitals, or a space after the value, is drift too"
        else
            fail "$w, drift.sh missed a drifted setting: keep every line diff marks with >"
        fi
        return 1
    fi
    if [ "$n" = 3 ]; then
        fail "$w, drift.sh didn't print the drifted lines as they are: a value can hold = itself, so print each whole line from CURRENT rather than splitting it at ="
    else
        fail "$w, drift.sh didn't print exactly the drifted settings' lines from CURRENT, name=value, one per line: press Run to compare"
    fi
    return 1
}

for pair in 0 1 2 3 4 5; do
    judge "$pair" || exit 0
done
exit 0
