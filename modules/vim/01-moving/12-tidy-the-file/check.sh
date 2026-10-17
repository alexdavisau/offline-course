# Checks one goal of the tidy-the-file project, named by the first argument.
# Prints one {"fail": "..."} line per problem; no fail lines means the goal is met.
# Trailing spaces at the end of a line are allowed, as in a file_equals check.

file=practice.txt
fail() { printf '{"fail": "%s"}\n' "$1"; }

if [ ! -f "$file" ]; then
    fail "$file doesn't exist yet"
    exit 0
fi

# Exactly one line matching the regular expression $1 (spaces allowed at the end).
one_line() {
    n=$(grep -c -e "^$1 *\$" "$file")
    [ "$n" -eq 1 ]
}

case "$1" in
extra-lines)
    grep -q -e 'XXX' "$file" && fail "the 'XXX delete this line XXX' line is still there"
    grep -q -e 'junk line' "$file" && fail "the 'junk line' lines are still there"
    grep -q -e 'end of draft' "$file" && fail "the '---- end of draft ----' line is still there"
    one_line '- hat' || fail "there should be exactly one '- hat' line"
    ;;
trimmed)
    one_line '- sunscreen' || fail "no line reads exactly '- sunscreen'"
    one_line '- book' || fail "no line reads exactly '- book'"
    one_line '- water bottle' || fail "no line reads exactly '- water bottle'"
    ;;
typo)
    one_line '- umbrella' || fail "no line reads exactly '- umbrella'"
    ;;
*)
    fail "unknown goal '$1'"
    ;;
esac
exit 0
