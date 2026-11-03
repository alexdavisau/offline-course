# script-arguments: greet.sh prints "Hello NAME, from DEPOT (N arguments)" from
# $1, $2 and $#, for two argument sets that differ from Run's.
. "$MODULE_DIR/_lib/shellcheck.sh"

script_ready greet.sh || exit 0

# try NAME DEPOT [MORE]: one run; prints a fail line and returns 1 if wrong.
try() {
    run_copy greet.sh "$@"
    out=$(norm "$RUN_OUT")
    want="Hello $1, from $2 ($# arguments)"
    [ "$out" = "$want" ] && return 0
    case $out in
    "Hello $2, from $1 "*)
        fail "the name and the depot are the wrong way round: the name is \$1, the depot \$2" ;;
    *Tom* | *Sydney*)
        fail "run with other arguments, greet.sh still prints Tom or Sydney: use \$1 and \$2 instead of typing them" ;;
    "Hello $1, from $2 ("*" arguments)")
        fail "with $# arguments, greet.sh printed the wrong count: print \$# instead of typing the number" ;;
    *)
        if [ -s "$RUN_ERR" ] && [ -z "$out" ]; then
            fail "bash reported an error running greet.sh — press Run to see it"
        else
            fail "greet.sh should print one line: Hello NAME, from DEPOT (N arguments), with its comma and brackets"
        fi
        ;;
    esac
    return 1
}

try Nina Hobart && try Ben Darwin late
exit 0
