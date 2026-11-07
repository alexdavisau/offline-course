# find-hardcoded-secrets: pattern.txt holds one grep -E pattern for a
# Larkspur key (lsk_live_ or lsk_test_, then exactly 24 letters or digits)
# or a written-in password (password, =, then a double quote, with spaces or
# tabs allowed round the =), and leaks.txt the paths of the files in repo/
# that hold one, one per line, in any order.
#
# The pattern is tried with grep -E on lines taken from a folder of code the
# learner never sees, check-data/repo (other keys, a tab round the =, a key
# with no quote after it, its own decoys), then on that folder and on the
# starter's repo with grep -rlE. So a pattern that only fits this repo, or a
# typed-in leaks.txt with no working pattern, fails. leaks.txt is compared
# with the five planted paths (repo/, ./repo/ or ./ in front all fine).
# The planted answers come from check-data/want.sh, which
# tools/fixtures/security-practitioner/gen.py writes.
# POSIX sh only (sh, dash, bash, macOS sh); BSD and GNU grep alike.
set -f
LC_ALL=C
export LC_ALL
. "$LESSON_DIR/check-data/want.sh"

fail() {
    printf '{"fail": "%s"}\n' "$(printf '%s' "$1" | tr '\n\t\r' '   ' | sed 's/\\/\\\\/g; s/"/\\"/g')"
}

# norm FILE: carriage returns and blanks at line ends gone, blanks at line
# starts gone, blank lines dropped.
norm() {
    tr -d '\r' <"$1" | sed 's/[[:space:]]*$//; s/^[[:space:]]*//' | awk 'NF'
}

# grep_status TEXT: 0 if the pattern matches TEXT (one line), 1 if not, 2 if
# grep can't read the pattern.
grep_status() {
    printf '%s\n' "$1" | grep -E -e "$pat" >/dev/null 2>&1
}

# scan DIR: the files under DIR/repo the pattern matches, paths inside repo,
# sorted.
scan() {
    (cd "$1" && grep -rlE -e "$pat" repo 2>/dev/null) | sed 's#^repo/##' | sort
}

# --- pattern.txt ---------------------------------------------------------
check_pattern() {
    if [ ! -f pattern.txt ]; then
        fail "there's no pattern.txt in the work folder yet: save your pattern in it, on one line, such as with echo '...' > pattern.txt"
        return
    fi
    n=$(norm pattern.txt | wc -l | tr -d ' ')
    if [ "$n" = 0 ]; then
        fail "pattern.txt is empty: save your pattern in it, on one line, such as with echo '...' > pattern.txt"
        return
    fi
    if [ "$n" != 1 ]; then
        fail "pattern.txt should hold your pattern on one line, but it has $n lines: join the two kinds of secret with | in one pattern"
        return
    fi
    pat=$(norm pattern.txt)
    case "$pat" in
    \'*\' | \"*\")
        fail "pattern.txt has quotes round the pattern: save only what's inside them. echo '...' > pattern.txt drops the quotes for you"
        return
        ;;
    esac
    if printf '%s' "$pat" | grep -q -F -e '\d' -e '\w' -e '\s'; then
        fail "pattern.txt uses \\d, \\w or \\s, which GNU grep and macOS's grep read differently: write [0-9], [A-Za-z0-9] or [[:space:]] instead"
        return
    fi
    grep_status "x"
    if [ $? -gt 1 ]; then
        fail "grep can't read the pattern in pattern.txt: try it with grep -E in the terminal to see grep's message"
        return
    fi
    if grep_status ""; then
        fail "your pattern matches an empty line, so it matches every file: is there a | at its start or end, or a part that can match nothing?"
        return
    fi
    if grep_status "$probe_prefix"; then
        fail "your pattern matches a line that names lsk_live_ with no key after it: a key needs its 24 letters or digits after the prefix, so count them with {24}"
        return
    fi
    if grep_status "$probe_near"; then
        fail "your pattern matches a key that is one character short (23 letters and digits): count exactly 24 with {24}, not + or {23,}"
        return
    fi
    if grep_status "$probe_env"; then
        fail "your pattern matches a line like password = os.environ.get(...), which reads the password from elsewhere: a written-in password has a double quote straight after the = and its spaces"
        return
    fi
    if ! grep_status "$probe_live"; then
        lower=$(printf '%s' "$probe_live" | tr 'A-Z' 'a-z')
        as_test=$(printf '%s' "$probe_live" | sed 's/lsk_live_/lsk_test_/')
        if grep_status "$lower"; then
            fail "your pattern misses a key with capital letters in it: [a-z0-9] has no capitals, so use [A-Za-z0-9]"
        elif grep_status "$as_test"; then
            fail "your pattern misses lsk_live_ keys: a key starts lsk_live_ or lsk_test_, so give grep both, such as lsk_(live|test)_"
        else
            fail "your pattern misses a Larkspur key: lsk_live_ or lsk_test_, then exactly 24 letters or digits"
        fi
        return
    fi
    if ! grep_status "$probe_test"; then
        as_live=$(printf '%s' "$probe_test" | sed 's/lsk_test_/lsk_live_/')
        if grep_status "$as_live"; then
            fail "your pattern misses lsk_test_ keys: a key starts lsk_live_ or lsk_test_, so give grep both, such as lsk_(live|test)_"
        else
            fail "your pattern misses a Larkspur key with no quote after it: lsk_live_ or lsk_test_, then exactly 24 letters or digits, wherever it sits in the line"
        fi
        return
    fi
    if ! grep_status "$probe_tight"; then
        if grep_status 'password="x"'; then
            fail "your pattern only finds password at the start of a line: a password can sit anywhere in it, as in connect(..., password=\"...\"), so drop the ^"
        else
            fail "your pattern misses password=\"...\" written with no spaces: make the spaces round the = optional, with [[:space:]]*"
        fi
        return
    fi
    if ! grep_status "$probe_tab"; then
        fail "your pattern misses a password with tabs round the =: [[:space:]] matches a tab as well as a space"
        return
    fi
    if ! grep_status "$probe_double"; then
        fail "your pattern misses a password with two spaces round the =: ? allows only one, so use * to allow any number"
        return
    fi
    if [ "$(scan "$LESSON_DIR/check-data")" != "$leaks_check" ]; then
        fail "on another folder of code your pattern finds the wrong files: it must find every key and written-in password, and nothing else, wherever it sits"
        return
    fi
    if [ "$(scan "$LESSON_DIR")" != "$leaks_repo" ]; then
        fail "your pattern finds the wrong files in repo/: it must find every key and written-in password, and nothing else"
        return
    fi
}

# --- leaks.txt -----------------------------------------------------------
check_leaks() {
    if [ ! -f leaks.txt ]; then
        fail "there's no leaks.txt in the work folder yet: save grep's list of files in it, with > leaks.txt"
        return
    fi
    if [ -z "$(norm leaks.txt)" ]; then
        fail "leaks.txt is empty: grep found nothing. Is the pattern in quotes, and did you give grep -r the folder repo?"
        return
    fi
    if norm leaks.txt | grep -q ':'; then
        fail "each line of leaks.txt holds a matching line, not just a file's path: add -l, so grep prints only the names of the files"
        return
    fi
    got=$(norm leaks.txt | sed -e 's#^\./##' -e 's#^.*/repo/##' -e 's#^repo/##')
    sorted=$(printf '%s\n' "$got" | sort)
    if [ "$sorted" = "$leaks_repo" ]; then
        return
    fi
    if [ -n "$(printf '%s\n' "$got" | sort | uniq -d)" ]; then
        fail "a path appears more than once in leaks.txt: list each file once"
        return
    fi
    for line in $(printf '%s\n' "$got" | tr ' ' '?'); do
        case "$line" in
        app/db.py)
            fail "leaks.txt lists app/db.py, whose password comes from os.environ: only a double quote straight after the = (and its spaces) is a written-in password"
            return
            ;;
        scripts/backup.sh)
            fail "leaks.txt lists scripts/backup.sh, whose comment names lsk_live_ with no key after it"
            return
            ;;
        tests/test_keys.py)
            fail "leaks.txt lists tests/test_keys.py, whose key is one character short: a key has exactly 24 letters or digits"
            return
            ;;
        esac
    done
    if [ -n "$(printf '%s\n' "$sorted" | (cd "$LESSON_DIR/repo" 2>/dev/null && while IFS= read -r p; do [ -f "$p" ] || echo "$p"; done))" ]; then
        fail "leaks.txt has lines that aren't files in repo/: save only grep's list of paths, from a search of the folder repo"
        return
    fi
    extra=$(printf '%s\n' "$sorted" | while IFS= read -r p; do
        printf '%s\n' "$leaks_repo" | grep -qxF -e "$p" || echo "$p"
    done | head -n 1)
    if [ -n "$extra" ]; then
        fail "leaks.txt lists $extra, which holds no Larkspur key or written-in password: save only the files your pattern finds"
        return
    fi
    fail "leaks.txt is missing some of the files in repo/ that hold a Larkspur key or a written-in password"
}

pat=
check_pattern
check_leaks
exit 0
