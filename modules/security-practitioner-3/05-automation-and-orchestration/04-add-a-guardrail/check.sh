# add-a-guardrail: disable.sh refuses when leavers.txt holds more than 5
# accounts: it prints "refusing: N accounts" to standard error, exits 2,
# and leaves disabled.txt exactly as it was (not created, not emptied, not
# changed). With 5 or fewer it writes them to disabled.txt, as before.
#
# The check runs a copy of disable.sh with bash six times, each with one
# of check-data's lists as leavers.txt (other accounts than the lesson's):
#   3 accounts and 5 accounts (the edge), with last night's disabled.txt
#   there: allowed, disabled.txt holds exactly the list, exit 0;
#   0 accounts (an empty file): allowed, disabled.txt holds no account
#   (an error here gets its own message, since Run shows 8 accounts);
#   6 accounts with no disabled.txt: refused, exit 2, still no disabled.txt;
#   6 accounts with last night's disabled.txt: refused, exit 2, the file
#   byte for byte as it was;
#   9 accounts: refused, with "refusing: 9 accounts", so a typed-in 6 fails.
# The script runs with a wc that pads its count as macOS's does, so the
# message must not depend on GNU wc. Each likely mistake gets its own
# message: -ge, > inside [ ] (a redirect, which makes a file called 5), a
# padded count in the message, exit 1, the refusal on standard output,
# writing or emptying disabled.txt before the check.
. "$MODULE_DIR/_lib/scriptrun.sh"
D=$LESSON_DIR/check-data

script_ready disable.sh || exit 0

# swap N LAST: leavers.txt becomes check-data's list of N; disabled.txt is
# removed, or (LAST = yes) holds last night's list.
swap() {
    s="put \"\$D/leavers-$1.txt\" leavers.txt; rm -rf disabled.txt"
    if [ "$2" = yes ]; then s="$s; put \"\$D/last-night.txt\" disabled.txt"; fi
    printf '%s' "$s"
}

# not_number: the run's stderr shows a test that wasn't given a number.
not_number() {
    grep -q -e 'integer expression expected' -e 'integer expected' -e 'bad number' "$RUN_ERR"
}

# allowed N: with N accounts disable.sh works as before.
allowed() {
    n=$1
    run_copy "$(swap "$n" yes)" disable.sh
    if [ "$RUN_CODE" = 2 ] || refusal_printed; then
        if [ -f "$RUN_DIR/5" ]; then
            fail "with $n accounts, disable.sh refused, and left a file called 5 behind: inside [ ], > is a redirect, not greater than, so the test always passes. Compare numbers with -gt"
        elif [ "$n" = 5 ]; then
            fail "with exactly 5 accounts, disable.sh refused: 5 is allowed, as only more than 5 is refused. Use -gt 5, not -ge 5"
        else
            fail "with $n accounts, disable.sh refused: only more than 5 accounts should be refused"
        fi
        return 1
    fi
    if [ "$RUN_CODE" != 0 ]; then
        if not_number; then
            fail "with $n accounts, the test in disable.sh wasn't given a plain number: on a Mac wc pads its count with spaces and adds the file name unless it reads from <. Count with wc -l < leavers.txt | tr -d ' '"
        elif [ "$n" = 0 ]; then
            fail "with an empty leavers.txt, disable.sh stopped with an error (exit code $RUN_CODE): empty leavers.txt and press Run to see it. A command that finds nothing, such as grep, exits 1, which stops a set -e script"
        else
            fail "with $n accounts, disable.sh stopped with an error (exit code $RUN_CODE): press Run to see it"
        fi
        return 1
    fi
    if [ "$n" = 0 ]; then
        if [ -f "$RUN_DIR/disabled.txt" ] && [ "$(lines_in "$RUN_DIR/disabled.txt")" != 0 ]; then
            fail "with an empty leavers.txt, disabled.txt should hold no accounts, but it still lists some: write it from leavers.txt as before"
            return 1
        fi
        return 0
    fi
    if [ ! -f "$RUN_DIR/disabled.txt" ]; then
        fail "with $n accounts, disable.sh didn't write disabled.txt: with 5 or fewer it should work as before"
        return 1
    fi
    if [ "$(norm "$RUN_DIR/disabled.txt")" != "$(norm "$D/leavers-$n.txt")" ]; then
        fail "with $n accounts, disabled.txt should hold exactly the accounts in leavers.txt, as before, replacing last night's"
        return 1
    fi
    return 0
}

# refused N LAST: with N (more than 5) accounts disable.sh refuses and
# changes nothing. LAST = yes: last night's disabled.txt was there first.
refused() {
    c=$1
    shift
    run_copy "$(swap "$c" "$1")" disable.sh
    if [ "$RUN_CODE" = 0 ] && ! refusal_printed; then
        if not_number; then
            fail "with $c accounts, the test in disable.sh wasn't given a plain number, so it didn't refuse: on a Mac wc pads its count with spaces and adds the file name unless it reads from <. Count with wc -l < leavers.txt | tr -d ' '"
        else
            fail "with $c accounts in leavers.txt, disable.sh didn't refuse: count the lines, and stop when the count is more than 5"
        fi
        return 1
    fi
    if [ "$1" = yes ]; then
        if [ ! -f "$RUN_DIR/disabled.txt" ]; then
            fail "with $c accounts, disable.sh removed last night's disabled.txt: when it refuses, leave the file exactly as it was"
            return 1
        fi
        if ! cmp -s "$RUN_DIR/disabled.txt" "$D/last-night.txt"; then
            if [ ! -s "$RUN_DIR/disabled.txt" ]; then
                fail "with $c accounts, disable.sh refused but emptied last night's disabled.txt first: even > disabled.txt on its own empties the file, so put the check before any line that writes it"
            elif [ "$(norm "$RUN_DIR/disabled.txt")" = "$(norm "$D/leavers-$c.txt")" ]; then
                fail "with $c accounts, disable.sh refused but still wrote them to disabled.txt: put the check before the line that writes the file, and exit there"
            else
                fail "with $c accounts, disable.sh refused but changed disabled.txt: when it refuses, leave the file exactly as it was"
            fi
            return 1
        fi
    elif [ -f "$RUN_DIR/disabled.txt" ]; then
        if [ ! -s "$RUN_DIR/disabled.txt" ]; then
            fail "with $c accounts and no disabled.txt yet, disable.sh refused but created an empty disabled.txt: even > disabled.txt on its own creates the file, so put the check before any line that writes it"
        else
            fail "with $c accounts, disable.sh refused but still wrote disabled.txt: put the check before the line that writes the file, and exit there"
        fi
        return 1
    fi
    case $RUN_CODE in
    2) ;;
    1)
        fail "with $c accounts, disable.sh exited 1: exit with code 2, so the job that runs it can tell a refusal from other failures"
        return 1
        ;;
    0)
        fail "with $c accounts, disable.sh printed the refusal but exited 0: stop with exit 2"
        return 1
        ;;
    *)
        fail "with $c accounts, disable.sh exited $RUN_CODE: refuse with exit 2"
        return 1
        ;;
    esac
    norm "$RUN_ERR" >"$RUN_ERR.n"
    norm "$RUN_OUT" >"$RUN_OUT.n"
    if grep -qx "refusing: $c accounts" "$RUN_ERR.n"; then
        return 0
    fi
    if grep -qx "refusing:[[:space:]][[:space:]][[:space:]]*$c[[:space:]][[:space:]]*accounts" "$RUN_ERR.n" "$RUN_OUT.n"; then
        fail "with $c accounts, the message has spaces before the $c: on a Mac wc pads its count with spaces. Take them out, with wc -l < leavers.txt | tr -d ' ', so it reads refusing: $c accounts"
    elif grep -qx "refusing: $c accounts" "$RUN_OUT.n"; then
        fail "with $c accounts, the refusal went to standard output: send it to standard error, with >&2 after the echo"
    else
        fail "with $c accounts, the refusal should read exactly refusing: $c accounts (the count, worked out), on standard error"
    fi
    return 1
}

allowed 3 || exit 0
allowed 5 || exit 0
allowed 0 || exit 0
refused 6 no || exit 0
refused 6 yes || exit 0
refused 9 yes || exit 0
exit 0
