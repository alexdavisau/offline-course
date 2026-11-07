# spot-the-spray: spray.sh, run with bash in the work folder, writes
# sprayer.txt (the address that failed against the most different accounts)
# and bruteforced.txt (the account with the most failures from one address).
#
# The script runs twice, each time in a fresh copy of the work folder with
# any result files removed first: run A on the starter's auth.log, run B with
# check-data's in its place (other addresses and accounts, the same edges: a
# brute-forcer with more failures than the sprayer, a busy office address with
# many successes, a botnet trying one unknown account, and on run B a sprayer
# that mostly tried unknown accounts, so fixed field numbers pick another
# address). So typed-in answers, files made by hand, and a script that knows
# this night's values all fail. The working copy is never changed. The
# planted answers, and what each likely mistake gives instead, come from
# check-data/want.sh, which tools/fixtures/security-practitioner/gen.py writes.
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

# value FILE: the last word of the file's one line (so a count in front, as
# uniq -c prints it, is allowed); "" if the file is empty, "+" if it has more
# than one line.
value() {
    n=$(lines "$1" | wc -l | tr -d ' ')
    if [ "$n" = 0 ]; then
        echo ""
    elif [ "$n" != 1 ]; then
        echo "+"
    else
        lines "$1" | awk '{ print $NF }'
    fi
}

if [ ! -f spray.sh ]; then
    fail "there's no spray.sh in the work folder: press Reset to get it back"
    exit 0
fi
if [ -z "$(grep -v '^[[:space:]]*#' spray.sh | grep -v '^[[:space:]]*set ' | tr -d ' \t\r\n')" ]; then
    fail "spray.sh has no commands yet: write the steps in it, then press Run to try it"
    exit 0
fi
if LC_ALL=C grep -q "$(printf '\r')" spray.sh; then
    fail "spray.sh has Windows line endings, which bash can't read: save it with Unix (LF) line endings"
    exit 0
fi
if ! command -v bash >/dev/null 2>&1; then
    fail "couldn't find bash to run spray.sh"
    exit 0
fi

TOP=$(mktemp -d "${TMPDIR:-/tmp}/spray.XXXXXX" 2>/dev/null) || {
    fail "couldn't copy the work folder"
    exit 0
}
trap 'rm -rf "$TOP"' EXIT

# run NAME: copies the work folder to $TOP/NAME, removes the result files,
# swaps in check-data's auth.log for run b, and runs bash spray.sh there.
run() {
    mkdir "$TOP/$1" && cp -R . "$TOP/$1/work" 2>/dev/null || {
        fail "couldn't copy the work folder"
        exit 0
    }
    (
        cd "$TOP/$1/work" || exit 1
        rm -f sprayer.txt bruteforced.txt
        if [ "$1" = b ]; then
            cp "$LESSON_DIR/check-data/auth.log" auth.log
        fi
        bash spray.sh </dev/null >"$TOP/$1/out" 2>"$TOP/$1/err"
    )
}
run a
run b
A=$TOP/a/work
B=$TOP/b/work

# missing OUT: run A wrote no OUT; says why.
missing() {
    if ! grep -v '^[[:space:]]*#' spray.sh | grep -qE "(>|tee[^|]*)[[:space:]]*[\"']?(\./)?${1%.txt}\.txt"; then
        if [ -f "$1" ]; then
            fail "spray.sh doesn't write $1: the $1 in the work folder was made some other way. Put the command that makes it in spray.sh, ending > $1"
        else
            fail "spray.sh doesn't write $1 yet: end the step's command with > $1"
        fi
    elif [ -s "$TOP/a/err" ]; then
        fail "spray.sh stopped with an error before writing $1: press Run to see it"
    else
        fail "spray.sh ran, but left no $1 in the work folder: write it there, ending the command with > $1"
    fi
}

# --- sprayer.txt ---------------------------------------------------------
if [ ! -f "$A/sprayer.txt" ]; then
    missing sprayer.txt
else
    got=$(value "$A/sprayer.txt")
    got_b=$(value "$B/sprayer.txt" 2>/dev/null)
    if [ "$got" = "$sprayer_a" ]; then
        if [ "$got_b" = "$sprayer_b" ]; then
            :
        elif [ "$got_b" = "$sprayer_a" ]; then
            fail "with another night's log, spray.sh still writes this night's sprayer.txt: work it out from the file, not typed in"
        elif [ "$got_b" = "$sprayer_fixed_b" ]; then
            fail "with another night's log, sprayer.txt is wrong: an unknown account's line has two more words, so fixed field numbers pick up the wrong words there. Count from the end, with \$NF and \$(NF-2)"
        else
            fail "with another night's log, sprayer.txt is wrong: count the different accounts each address failed against, from the file"
        fi
    elif [ -z "$got" ]; then
        if [ -s "$TOP/a/err" ]; then
            fail "sprayer.txt is empty, and spray.sh stopped with an error: press Run to see it"
        else
            fail "sprayer.txt is empty: keep the failed lines, print the address and account, then count"
        fi
    elif [ "$got" = "+" ]; then
        fail "sprayer.txt should hold one line, the address: keep the first line of the ranking with head -n 1"
    elif [ "$got" = "$sprayer_total_a" ]; then
        fail "sprayer.txt names the address with the most failures, but they were all for one account: that's brute force. Drop repeated address and account pairs with sort -u before uniq -c, to count different accounts"
    elif [ "$got" = "$sprayer_all_a" ]; then
        fail "sprayer.txt names the head office's address, whose sign-ins mostly succeed: count only the failed lines"
    elif ! printf '%s' "$got" | grep -qx '[0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*'; then
        fail "sprayer.txt should hold an address, the last field of a sign-in line"
    else
        fail "sprayer.txt names the wrong address: count the different accounts each address failed against, and take the highest"
    fi
fi

# --- bruteforced.txt -----------------------------------------------------
if [ ! -f "$A/bruteforced.txt" ]; then
    missing bruteforced.txt
else
    got=$(value "$A/bruteforced.txt")
    got_b=$(value "$B/bruteforced.txt" 2>/dev/null)
    if [ "$got" = "$bruteforced_a" ]; then
        if [ "$got_b" = "$bruteforced_b" ]; then
            :
        elif [ "$got_b" = "$bruteforced_a" ]; then
            fail "with another night's log, spray.sh still writes this night's bruteforced.txt: work it out from the file, not typed in"
        else
            fail "with another night's log, bruteforced.txt is wrong: count the failures for each address and account pair, from the file"
        fi
    elif [ -z "$got" ]; then
        if [ -s "$TOP/a/err" ]; then
            fail "bruteforced.txt is empty, and spray.sh stopped with an error: press Run to see it"
        else
            fail "bruteforced.txt is empty: count the failed lines for each address and account pair"
        fi
    elif [ "$got" = "+" ]; then
        fail "bruteforced.txt should hold one line, the account: keep the first line of the ranking with head -n 1"
    elif [ "$got" = "$bruteforcer_a" ]; then
        fail "bruteforced.txt holds the attacker's address: save the account it attacked, the other field"
    elif [ "$got" = "$bruteforced_total_a" ]; then
        fail "bruteforced.txt names $got, which many addresses tried once each: count the failures for each address and account pair, not for each account"
    else
        fail "bruteforced.txt names the wrong account: count the failures for each address and account pair, and take the highest"
    fi
fi
exit 0
