# automate-the-leaver: checks one goal of the project, named by the first
# argument. leaver.sh HR_EXPORT ACCOUNTS [--apply] prints the accounts of
# the people whose status is left, sorted, one per line; with --apply it
# also writes them to disabled.txt (replacing it; each line ends with a
# newline); it refuses, with "refusing: N accounts" on standard error and
# exit 2, when more than 5 accounts would go, in a dry run too, writing
# nothing.
#
#   found    dry runs on exports a (the lesson's own), b (another week:
#            two accounts for one leaver, a leaver with no account as the
#            last left row) and c (no leavers): the printed list, exit 0
#   dry      a dry run on export a, with and without last night's
#            disabled.txt: the file not created, and byte for byte as it was;
#            a dry run on export b names every account in its list
#   apply    --apply on export a (last night's file there: replaced) and b
#            (no file: created): disabled.txt holds exactly the list
#   refused  export d (three leavers with two accounts each, 6 in all): a
#            dry run and two --apply runs refuse and leave disabled.txt as
#            it was; export h (everyone left, 7 accounts) says
#            "refusing: 7 accounts", so a typed-in 6 fails; export e
#            (exactly 5) is written
#   blank    (stretch) export f (every status blank): nothing printed,
#            exit 0, nobody written; export g (two blank statuses among two
#            leavers): only the two leavers' accounts
#
# Every run is a copy of the work folder with check-data's export-K.csv and
# directory-K.csv given as the arguments, and no hr.csv or accounts.csv,
# so a script that reads those names, or a typed-in list, fails. The
# script runs with a wc that pads its counts as macOS's does. check-data
# also holds what the likely mistakes print (notactive-K: status not
# active; lastday-K: a last day set; prefix-K: grep ",$id" unanchored;
# suffix-K: grep "$id$" without the comma), so each gets its own message.
. "$MODULE_DIR/_lib/scriptrun.sh"
D=$LESSON_DIR/check-data

goal=${1:-}
case $goal in
found | dry | apply | refused | blank) ;;
*)
    fail "unknown goal $goal"
    exit 0
    ;;
esac

script_ready leaver.sh || exit 0

# run K LAST [--apply]: runs leaver.sh on export K; LAST = yes puts last
# night's disabled.txt in the copy first.
run() {
    k=$1
    s="rm -rf hr.csv accounts.csv disabled.txt; put \"\$D/export-$k.csv\" export.csv; put \"\$D/directory-$k.csv\" directory.csv"
    if [ "$2" = yes ]; then s="$s; put \"\$D/last-night.txt\" disabled.txt"; fi
    shift 2
    run_copy "$s" leaver.sh export.csv directory.csv "$@"
}

# export_name K: how a message names export K.
export_name() {
    case $1 in
    a) echo "with the lesson's export" ;;
    b) echo "with another week's export" ;;
    c) echo "with a week's export where nobody left" ;;
    d) echo "with an export whose leavers have 6 accounts between them" ;;
    e) echo "with an export whose leavers have exactly 5 accounts" ;;
    f) echo "with an export whose status column is blank in every row" ;;
    g) echo "with an export where two rows' status is blank" ;;
    h) echo "with an export where everyone in it has left" ;;
    esac
}

# crashed K: the last run stopped with an error; prints the message.
crashed() {
    w=$(export_name "$1")
    if unbound; then
        fail "$w, leaver.sh stopped on a variable that was never set: with no third argument, \$3 is unset, and set -u stops the script. Read it as \"\${3:-}\", as the Try it says"
    elif grep -q -e 'hr\.csv' -e 'accounts\.csv' "$RUN_ERR"; then
        fail "$w, leaver.sh still looked for hr.csv or accounts.csv: read the two files it's given, \"\$1\" and \"\$2\""
    elif [ "$RUN_CODE" = 1 ] && [ "$1" = b ]; then
        fail "$w, leaver.sh stopped with exit code 1: one leaver there has no account, so grep finds nothing and exits 1, and set -e stops the script. End that pipeline with || true"
    else
        fail "$w, leaver.sh stopped with an error (exit code $RUN_CODE): press Run to see it"
    fi
}

# named_files K: the last run looked for hr.csv or accounts.csv, which the
# copy doesn't have; prints the message.
named_files() {
    if grep -q -e 'hr\.csv' -e 'accounts\.csv' "$RUN_ERR"; then
        fail "$(export_name "$1"), leaver.sh still looked for hr.csv or accounts.csv: read the two files it's given, \"\$1\" and \"\$2\""
        return 0
    fi
    return 1
}

# refusing: the last run printed a refusal (see refusal_printed).
refusing() {
    refusal_printed
}

# list_message K FILE: FILE (sorted output lines) isn't export K's list;
# prints why.
list_message() {
    w=$(export_name "$1")
    for m in notactive lastday prefix suffix; do
        if [ -f "$D/$m-$1.txt" ] && [ "$(cat "$2")" = "$(norm "$D/$m-$1.txt")" ]; then
            case $m in
            notactive | lastday) fail "$w, leaver.sh lists accounts of people whose status isn't left: leaving (a last day still to come) or blank doesn't count, nor does the header. Only a status of exactly left counts" ;;
            prefix) fail "$w, leaver.sh lists accounts of people who haven't left, whose staff ids start with a leaver's (23 and 230): match the whole id, anchored at the line's end with \$" ;;
            suffix) fail "$w, leaver.sh lists accounts of people who haven't left, whose staff ids end with a leaver's (23 and 123): match the comma before the id as well" ;;
            esac
            return
        fi
    done
    if grep -qx 'account' "$2"; then
        fail "$w, leaver.sh lists the word account, from the header line: only real staff ids should be looked up"
    elif grep -q '[^a-z0-9]' "$2"; then
        fail "$w, leaver.sh should print only the account names, one per line, nothing else"
    elif [ -z "$(comm -23 "$2" "$D/want-$1.txt")" ]; then
        fail "$w, leaver.sh misses an account: some leavers have two, so list every account whose staff id is a leaver's"
    else
        fail "$w, leaver.sh doesn't print exactly the accounts of the people whose status is left"
    fi
}

# printed K: a dry run on export K printed its list exactly, sorted, exit 0.
printed() {
    run "$1" no
    if refusing && [ "$RUN_CODE" != 0 ]; then
        fail "$(export_name "$1"), leaver.sh refused, but its leavers have fewer than 6 accounts: refuse only when more than 5 accounts would go"
        return 1
    fi
    if [ "$RUN_CODE" != 0 ]; then
        crashed "$1"
        return 1
    fi
    norm "$RUN_OUT" >"$RUN_OUT.n"
    if cmp -s "$RUN_OUT.n" "$D/want-$1.txt"; then
        return 0
    fi
    if grep -q -e 'hr\.csv' -e 'accounts\.csv' "$RUN_ERR"; then
        fail "$(export_name "$1"), leaver.sh still looked for hr.csv or accounts.csv: read the two files it's given, \"\$1\" and \"\$2\""
        return 1
    fi
    if [ ! -s "$D/want-$1.txt" ]; then
        list_message "$1" "$RUN_OUT.n"
        return 1
    fi
    if [ ! -s "$RUN_OUT.n" ]; then
        fail "$(export_name "$1"), leaver.sh printed nothing: print the accounts of the people who left, one per line, in a dry run too"
        return 1
    fi
    sort "$RUN_OUT.n" >"$RUN_OUT.s"
    if cmp -s "$RUN_OUT.s" "$D/want-$1.txt"; then
        fail "$(export_name "$1"), leaver.sh printed the right accounts, but not sorted: pipe the list through sort"
        return 1
    fi
    if [ -n "$(uniq -d "$RUN_OUT.s" | head -n 1)" ]; then
        fail "$(export_name "$1"), leaver.sh printed an account more than once: print each once"
        return 1
    fi
    list_message "$1" "$RUN_OUT.s"
    return 1
}

# untouched K LAST: after the last run, disabled.txt is as it was: absent
# (LAST = no) or last night's, byte for byte (LAST = yes). WHAT names the
# run in the message.
untouched() {
    if [ "$2" = yes ]; then
        if [ ! -f "$RUN_DIR/disabled.txt" ]; then
            fail "$3, leaver.sh removed last night's disabled.txt: leave it exactly as it was"
            return 1
        fi
        if ! cmp -s "$RUN_DIR/disabled.txt" "$D/last-night.txt"; then
            if [ ! -s "$RUN_DIR/disabled.txt" ]; then
                fail "$3, leaver.sh emptied last night's disabled.txt: even > disabled.txt on its own empties the file, so write it only with --apply, after the guardrail"
            else
                fail "$3, leaver.sh changed disabled.txt: leave it exactly as it was"
            fi
            return 1
        fi
    elif [ -f "$RUN_DIR/disabled.txt" ]; then
        fail "$3, leaver.sh created disabled.txt: write it only with --apply, and only after the guardrail"
        return 1
    fi
    return 0
}

# written K LAST: an --apply run on export K left exactly its list in
# disabled.txt, each line ending with a newline.
written() {
    run "$1" "$2" --apply
    w="$(export_name "$1") and --apply"
    if named_files "$1"; then return 1; fi
    if [ "$RUN_CODE" != 0 ]; then
        if refusing; then
            if [ "$1" = e ]; then
                fail "$w, leaver.sh refused exactly 5 accounts: 5 is allowed, as only more than 5 is refused (-gt 5, not -ge 5)"
            else
                fail "$w, leaver.sh refused, but its leavers have fewer than 6 accounts"
            fi
        else
            crashed "$1"
        fi
        return 1
    fi
    f=$RUN_DIR/disabled.txt
    if [ ! -f "$f" ]; then
        fail "$w, leaver.sh didn't write disabled.txt: with --apply as the third argument, write the list there"
        return 1
    fi
    cp "$D/want-$1.txt" "$RUN_OUT.want"
    if cmp -s "$f" "$RUN_OUT.want"; then
        return 0
    fi
    norm "$f" >"$RUN_OUT.f"
    if [ "$2" = yes ] && [ "$(sort "$RUN_OUT.f")" = "$(sort "$RUN_OUT.want" "$D/last-night.txt")" ]; then
        fail "$w, disabled.txt still holds last night's list as well: replace the file, with >, not >>"
    elif cmp -s "$RUN_OUT.f" "$RUN_OUT.want"; then
        if [ -n "$(tail -c 1 "$f")" ]; then
            fail "$w, disabled.txt's last line has no newline after it: end the file with one, as echo does"
        else
            fail "$w, disabled.txt holds the right accounts with blank lines or spaces around them: one account per line, nothing else"
        fi
    elif [ "$(sort "$RUN_OUT.f")" = "$(cat "$RUN_OUT.want")" ]; then
        fail "$w, disabled.txt holds the right accounts, but not sorted"
    else
        fail "$w, disabled.txt doesn't hold exactly the accounts of the people who left: write the same list the script prints"
    fi
    return 1
}

# refuses K N LAST [--apply]: on export K, whose leavers have N accounts
# (more than 5), leaver.sh refuses with the message and exit 2, and leaves
# disabled.txt as it was.
refuses() {
    k=$1
    c=$2
    last=$3
    shift 3
    run "$k" "$last" "$@"
    w="$(export_name "$k")"
    if named_files "$k"; then return 1; fi
    if [ $# -gt 0 ]; then w="$w and --apply"; else w="$w, in a dry run,"; fi
    if [ "$RUN_CODE" = 0 ] && ! refusing; then
        if [ $# = 0 ]; then
            fail "$w leaver.sh didn't refuse: count the accounts it would disable, not the people who left, and refuse before the dry run's list as well as before --apply"
        else
            fail "$w leaver.sh didn't refuse: count the accounts it would disable, not the people who left, and refuse when there are more than 5"
        fi
        return 1
    fi
    untouched "$k" "$last" "$w" || return 1
    case $RUN_CODE in
    2) ;;
    1)
        if refusing; then
            fail "$w leaver.sh exited 1: refuse with exit code 2, so the job can tell a refusal from other failures"
        else
            crashed "$k"
        fi
        return 1
        ;;
    0)
        fail "$w leaver.sh printed a refusal but exited 0: stop with exit 2"
        return 1
        ;;
    *)
        fail "$w leaver.sh exited $RUN_CODE: refuse with exit 2"
        return 1
        ;;
    esac
    norm "$RUN_ERR" >"$RUN_ERR.n"
    norm "$RUN_OUT" >"$RUN_OUT.n"
    if grep -qx "refusing: $c accounts" "$RUN_ERR.n"; then
        return 0
    fi
    if grep -qx "refusing:[[:space:]][[:space:]][[:space:]]*$c[[:space:]][[:space:]]*accounts" "$RUN_ERR.n" "$RUN_OUT.n"; then
        fail "$w the refusal has spaces before the $c: on a Mac wc pads its count with spaces. Take them out (| tr -d ' '), so it reads refusing: $c accounts"
    elif grep -qx "refusing: $c accounts" "$RUN_OUT.n"; then
        fail "$w the refusal went to standard output: send it to standard error, with >&2"
    else
        fail "$w the refusal should read exactly refusing: $c accounts (the count, worked out), on standard error"
    fi
    return 1
}

case $goal in
found)
    printed a && printed b && printed c
    ;;
dry)
    for last in no yes; do
        run a "$last"
        if named_files a; then exit 0; fi
        if [ "$RUN_CODE" != 0 ]; then
            if refusing; then
                fail "in a dry run with the lesson's export, leaver.sh refused, but its leavers have fewer than 6 accounts"
            else
                crashed a
            fi
            exit 0
        fi
        if [ "$last" = no ]; then
            untouched a no "in a dry run (no --apply)" || exit 0
        else
            untouched a yes "in a dry run (no --apply)" || exit 0
        fi
    done
    # A dry run still does the job's looking: on another week's export it
    # names every account that would go, so a script that changes nothing
    # because it does nothing doesn't meet this goal.
    run b no
    if named_files b; then exit 0; fi
    if [ "$RUN_CODE" != 0 ]; then
        if refusing; then
            fail "in a dry run $(export_name b), leaver.sh refused, but its leavers have fewer than 6 accounts"
        else
            crashed b
        fi
        exit 0
    fi
    norm "$RUN_OUT" | sort >"$RUN_OUT.s"
    if [ -n "$(comm -23 "$D/want-b.txt" "$RUN_OUT.s")" ]; then
        fail "a dry run should still print the list: $(export_name b), leaver.sh didn't name every account of the people who left. Without --apply it changes nothing, but still finds and prints them"
        exit 0
    fi
    untouched b no "in a dry run (no --apply) $(export_name b)" || exit 0
    ;;
apply)
    written a yes && written b no
    ;;
refused)
    refuses d 6 yes && refuses d 6 no --apply && refuses d 6 yes --apply && refuses h 7 no && written e yes
    ;;
blank)
    run f no
    if [ "$RUN_CODE" != 0 ]; then
        if refusing; then
            fail "$(export_name f), leaver.sh refused: the guardrail caught it, but a blank status isn't left. Only rows whose status is exactly left count, so it should find nobody and exit 0"
        else
            crashed f
        fi
        exit 0
    fi
    if [ "$(lines_in "$RUN_OUT")" != 0 ]; then
        fail "$(export_name f), leaver.sh printed accounts: a blank status isn't left, so nobody should be listed"
        exit 0
    fi
    run f no --apply
    if [ "$RUN_CODE" != 0 ]; then
        crashed f
        exit 0
    fi
    if [ -f "$RUN_DIR/disabled.txt" ] && [ "$(lines_in "$RUN_DIR/disabled.txt")" != 0 ]; then
        fail "$(export_name f) and --apply, disabled.txt still lists accounts: with nobody left, it should list none"
        exit 0
    fi
    printed g
    ;;
esac
exit 0
