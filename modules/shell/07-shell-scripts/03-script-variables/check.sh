# script-variables: report.sh prints "Depot: Sydney", and still prints the
# depot when its depot= line is changed to Melbourne in a copy, so the line
# comes from the variable.
. "$MODULE_DIR/_lib/shellcheck.sh"

script_ready report.sh || exit 0

assign='^[[:space:]]*(export[[:space:]]+)?depot='
if ! grep -Eq "$assign" report.sh; then
    if grep -Eq '^[[:space:]]*depot[[:space:]]*=' report.sh; then
        fail "a space round = makes bash run depot as a command: write depot=Sydney with no spaces"
    else
        fail "report.sh should set a variable called depot, in lower case: depot=Sydney"
    fi
    exit 0
fi

run_copy report.sh
out=$(norm "$RUN_OUT")
if [ "$out" != 'Depot: Sydney' ]; then
    case $out in
    *'$depot'* | *'${depot}'*)
        fail "the line printed \$depot as typed: single quotes keep it, so put the line in double quotes" ;;
    *)
        if [ -s "$RUN_ERR" ]; then
            fail "report.sh should print Depot: Sydney, and bash reported an error — press Run to see it"
        else
            fail "report.sh should print one line, exactly Depot: Sydney"
        fi
        ;;
    esac
    exit 0
fi

RUN_SWAP='sed -E "s/^([[:space:]]*(export[[:space:]]+)?depot=).*/\1Melbourne/" report.sh > report.new && mv report.new report.sh'
run_copy report.sh
if [ "$(norm "$RUN_OUT")" != 'Depot: Melbourne' ]; then
    fail "with depot=Melbourne, report.sh still prints Sydney: print the variable with \"\$depot\" instead of typing the depot's name"
fi
exit 0
