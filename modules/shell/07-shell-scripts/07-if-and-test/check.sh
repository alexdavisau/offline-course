# if-and-test: check-file.sh NAME prints "found NAME" for a file that's there and
# "missing NAME" for one that isn't, including a name with a space and a file
# the check adds to the copy, and manifest.txt again once the check has
# removed it from a copy.
. "$MODULE_DIR/_lib/shellcheck.sh"

script_ready check-file.sh || exit 0

# try NAME WORD: one run, which should print "WORD NAME".
try() {
    run_copy check-file.sh "$1"
    out=$(norm "$RUN_OUT")
    [ "$out" = "$2 $1" ] && return 0
    if grep -Eq 'too many arguments|operator expected' "$RUN_ERR"; then
        fail "with $1, whose name has a space, the test broke: put \"\$1\" in double quotes inside the brackets"
    elif grep -q 'missing .\]' "$RUN_ERR" ||
        { grep -q 'command not found' "$RUN_ERR" && grep -Eq '\[[^[:space:]]|[^[:space:]]\]' check-file.sh; }; then
        fail "bash couldn't run the test: [ and ] need a space on each side, as in [ -f \"\$1\" ]"
    elif [ "$out" = "missing $1" ] || [ "$out" = "found $1" ]; then
        if [ "$2" = found ]; then
            if grep -q -e '-d' check-file.sh; then
                fail "$1 is a file, but check-file.sh says missing: -d tests for a folder, -f for a file"
            else
                fail "$1 is in the work folder, but check-file.sh says missing"
            fi
        else
            fail "$1 isn't in the work folder, but check-file.sh says found: test it with [ -f \"\$1\" ]"
        fi
    elif [ -s "$RUN_ERR" ] && [ -z "$out" ]; then
        fail "bash reported an error running check-file.sh — press Run to see it"
    else
        fail "check-file.sh should print one line, found NAME or missing NAME, with the name it was given"
    fi
    return 1
}

RUN_SWAP=
try manifest.txt found && try nothere.txt missing && try 'Q3 report.txt' found || exit 0
RUN_SWAP='printf "%s\n" "depot,driver" > run-sheet.csv'
try run-sheet.csv found || exit 0
RUN_SWAP='rm -f manifest.txt'
try manifest.txt missing
exit 0
