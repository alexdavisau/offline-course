# Checks one goal of the tidy-the-config project, named by the first argument.
# Prints one {"fail": "..."} line per problem; no fail lines means the goal is met.
# Spaces at the end of a line are ignored, as in a file_equals check.

file=practice.txt
fail() { printf '{"fail": "%s"}\n' "$1"; }

if [ ! -f "$file" ]; then
    fail "$file doesn't exist yet"
    exit 0
fi

# Exactly one line reading $1 (plain text, not a pattern), ignoring spaces at the end.
one_line() {
    n=$(sed 's/[[:space:]]*$//' "$file" | grep -c -F -x -e "$1")
    [ "$n" -eq 1 ]
}

case "$1" in
quotes)
    one_line 'name = "Holiday snaps"' || fail "no line reads exactly 'name = \\\"Holiday snaps\\\"'"
    one_line 'owner = "sam"' || fail "no line reads exactly 'owner = \\\"sam\\\"'"
    ;;
doubled)
    one_line 'theme = "dark"' || fail "no line reads exactly 'theme = \\\"dark\\\"'"
    ;;
brackets)
    one_line 'size = [1280, 720]' || fail "no line reads exactly 'size = [1280, 720]'"
    one_line 'tags = []' || fail "no line reads exactly 'tags = []'"
    one_line 'timeout = 30' || fail "no line reads exactly 'timeout = 30'"
    ;;
off)
    for name in upload sync backup; do
        one_line "$name = off" || fail "no line reads exactly '$name = off'"
    done
    ;;
typos)
    one_line 'cache = off' || fail "no line reads exactly 'cache = off'"
    one_line 'retries = 3' || fail "no line reads exactly 'retries = 3'"
    ;;
version)
    one_line 'version = 1.0.0' || fail "no line reads exactly 'version = 1.0.0'"
    ;;
*)
    fail "unknown goal '$1'"
    ;;
esac
exit 0
