# Shared helpers for the shell module's check scripts.
# Source it with:  . "$MODULE_DIR/_lib/shellcheck.sh"
# POSIX sh only (it runs under dash, bash and macOS sh); find's -maxdepth,
# -mindepth and -iname are the only non-POSIX flags, and BSD and GNU find both have them.
# Tests: test_shellcheck.sh, run by tests/shellcheck_helper.rs.
# Literals the checks compare with come from make_fixtures.py (dev only, never
# run by a check), which writes the generated fixtures and the blocks between
# its "generated" markers in each check.sh; tests/shell_fixtures.rs keeps them in step.
#
# Checks see only the working copy, never what was typed (AUTHORING §8.1), and
# never compare absolute paths: a saved pwd is tested by its ending only.

# No filename globbing: names and lists are split on spaces in loops such as
# `for n in $list`, and a name must never expand into files.
set -f
# Checks run under sh, but behave the same if a script is run with zsh.
if [ -n "${ZSH_VERSION-}" ]; then emulate sh; set -f; fi

# fail MSG: prints one {"fail": "..."} line. Escapes \ and ", turns newlines, tabs
# and carriage returns into spaces and drops other control characters, so the
# line is always valid JSON. Messages never quote what is inside a learner's file.
fail() {
    printf '{"fail": "%s"}\n' "$(printf '%s' "$1" | tr '\n\t\r' '   ' | tr -d '\000-\010\013-\037\177' | sed 's/\\/\\\\/g; s/"/\\"/g')"
}

# _entry DIR NAME TYPE: DIR holds an entry called exactly NAME (case included) of
# TYPE (d or f). find compares the name as stored on disk, so this is case-exact
# even on a case-insensitive disk, where [ -d Recipes ] is true for recipes.
_entry() {
    [ -n "$(find "$1" -mindepth 1 -maxdepth 1 -type "$3" -name "$2" -print 2>/dev/null | head -n 1)" ]
}

# _walk PATH TYPE: every folder on the relative PATH exists with exactly that
# name, and the last part is of TYPE.
_walk() {
    _p=$1
    _d=.
    while :; do
        case $_p in
        */*)
            _entry "$_d" "${_p%%/*}" d || return 1
            _d=$_d/${_p%%/*}
            _p=${_p#*/}
            ;;
        *) break ;;
        esac
    done
    _entry "$_d" "$_p" "$2"
}

# has_dir PATH / has_file PATH: a folder or regular file at the relative PATH,
# with the exact names (has_dir trip/maps, has_file trip/maps/route.txt).
has_dir() { _walk "$1" d; }
has_file() { _walk "$1" f; }

# has_any_case DIR NAME: DIR holds something called NAME in any mix of capitals.
has_any_case() {
    [ -n "$(find "$1" -mindepth 1 -maxdepth 1 -iname "$2" -print 2>/dev/null | head -n 1)" ]
}

# has_dir_any_case DIR NAME: DIR holds a folder called NAME in any mix of
# capitals. A file of that name doesn't count, so a check can tell "made the
# folder with other capitals" from "moved a file onto that name".
has_dir_any_case() {
    [ -n "$(find "$1" -mindepth 1 -maxdepth 1 -type d -iname "$2" -print 2>/dev/null | head -n 1)" ]
}

# is_blank FILE: the file has no character other than spaces, tabs and newlines.
is_blank() { ! grep -q '[^[:space:]]' "$1"; }

# norm FILE: the file with carriage returns and spaces at line ends removed and
# blank lines at the end dropped. A missing final newline doesn't matter.
norm() {
    tr -d '\r' <"$1" | sed 's/[[:space:]]*$//' | awk '{ a[NR] = $0 } $0 != "" { last = NR } END { for (i = 1; i <= last; i++) print a[i] }'
}

# names_in FILE: the names in a saved listing, one per line, sorted, each once.
# Terminal lessons run a clean course shell with no aliases (AUTHORING §8.1),
# but the system's ls still differs (BSD or GNU, columns or not), so: colour
# codes are dropped; a long-listing line (ls -l, -la) gives only its last word;
# other lines are split into words, so columns work too; a trailing / * @ = | or
# , is stripped, and so is a folder in front of a name (ls pantry/* prints
# pantry/flour.txt); names starting with . (., .., .keep) and a "total N" line
# are dropped. Every name in this module's tasks is one word, so splitting on
# spaces is safe.
names_in() {
    _esc=$(printf '\033')
    tr -d '\r' <"$1" | sed "s/${_esc}\[[0-9;]*[A-Za-z]//g" | LC_ALL=C awk '
        function emit(w) {
            sub(/[\/*@=|,]+$/, "", w)
            sub(/.*\//, "", w)
            if (w == "" || w ~ /^\./) return
            print w
        }
        /^total [0-9]/ { next }
        NF >= 3 && length($1) >= 10 && substr($1, 2, 9) ~ /^[-rwxsStT]+$/ { emit($NF); next }
        { for (i = 1; i <= NF; i++) emit($i) }
    ' | LC_ALL=C sort -u
}

# names_count FILE: how many different names names_in finds.
names_count() { names_in "$1" | wc -l | tr -d ' '; }

# same_names FILE "a b c": the listing holds exactly these names.
same_names() {
    [ "$(names_in "$1")" = "$(printf '%s\n' $2 | LC_ALL=C sort -u)" ]
}

# missing_names FILE "a b c": the wanted names the listing lacks, space-separated,
# in the order given.
missing_names() {
    _have=$(names_in "$1")
    _out=
    for _n in $2; do
        printf '%s\n' "$_have" | grep -qxF -e "$_n" || _out="$_out $_n"
    done
    printf '%s' "${_out# }"
}

# extra_count FILE "a b c": how many names in the listing aren't wanted.
extra_count() {
    _c=0
    for _n in $(names_in "$1"); do
        case " $2 " in
        *" $_n "*) ;;
        *) _c=$((_c + 1)) ;;
        esac
    done
    echo "$_c"
}

# line_count FILE: how many non-blank lines the file has.
line_count() { grep -c '[^[:space:]]' "$1"; }

# path_line FILE: the first non-blank line, without spaces or slashes at its end.
path_line() {
    grep '[^[:space:]]' "$1" | head -n 1 | sed 's/[[:space:]]*$//; s/^[[:space:]]*//; s#//*$##'
}

# ends_with FILE REL: FILE holds exactly one non-blank line, as saved from pwd:
# it starts with / and ends with /REL (case-exact). The rest of the path differs
# for every learner, so it is never compared.
ends_with() {
    [ "$(line_count "$1")" -eq 1 ] || return 1
    _l=$(path_line "$1")
    case $_l in
    /*/"$2") return 0 ;;
    esac
    return 1
}

# ends_with_any_case FILE REL: as ends_with, ignoring capitals.
ends_with_any_case() {
    [ "$(line_count "$1")" -eq 1 ] || return 1
    _l=$(path_line "$1" | tr '[:upper:]' '[:lower:]')
    _r=$(printf '%s' "$2" | tr '[:upper:]' '[:lower:]')
    case $_l in
    /*/"$_r") return 0 ;;
    esac
    return 1
}

# stray_count DIR "a b c": how many entries DIR holds whose exact names aren't
# in the list. Names starting with . (such as .DS_Store) are ignored. find does
# the matching, so odd names (spaces, newlines, quotes) are each counted once.
# The listed names are find -name patterns: keep them plain (no * ? [).
stray_count() {
    _dir=$1
    _list=$2
    set --
    for _n in $_list; do
        set -- "$@" ! -name "$_n"
    done
    find "$_dir" -mindepth 1 -maxdepth 1 ! -name '.*' "$@" -exec printf . \; 2>/dev/null | wc -c | tr -d ' '
}

# holds PATH TEXT: a regular file at the relative PATH (exact names, as has_file)
# whose contents are exactly the one line TEXT, with or without a final newline.
# A copy or a move keeps a file's bytes, so this tells a moved or copied starter
# file from one made by hand (empty, or with other text).
holds() {
    has_file "$1" || return 1
    _c=$(cat "$1" 2>/dev/null; echo x)
    [ "$_c" = "$2
x" ] || [ "$_c" = "${2}x" ]
}

# first_number FILE: the first whole number in the file (digits only), or nothing.
# wc and uniq -c pad numbers with spaces (GNU and BSD differently) and wc adds the
# file's name after it, so a saved count is read this way, never compared as text.
first_number() {
    tr -d '\r' <"$1" | sed -n 's/^[^0-9]*\([0-9][0-9]*\).*/\1/p' | head -n 1
}

# count_pairs FILE: each non-blank line with its words joined by single spaces,
# leading and trailing spaces dropped, in the file's order: uniq -c's "     21 200"
# becomes "21 200". Its padding differs between GNU and BSD; the words don't.
count_pairs() {
    tr -d '\r' <"$1" | awk 'NF { $1 = $1; print }'
}

# path_set FILE: the paths in a saved list, one per line, sorted, each once.
# Doubled slashes are made single (BSD find prints share//ops after share/), and
# a leading ./ and a trailing / or spaces are dropped; spaces inside a name are
# kept, so "Project Notes/a.bak" stays one path. Sorted byte by byte (LC_ALL=C),
# so the order never follows the learner's locale.
path_set() {
    tr -d '\r' <"$1" | sed 's/[[:space:]]*$//; s#//*#/#g; s#^\./##; s#/$##' | grep -v '^$' | LC_ALL=C sort -u
}

# sha256_of FILE: the file's SHA-256 as 64 lower-case hex characters. Uses
# sha256sum (Linux, WSL), else shasum -a 256 (macOS), else openssl; only the hash
# is printed, whichever tool made it.
sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum <"$1" | awk '{ print $1 }'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 <"$1" | awk '{ print $1 }'
    else
        openssl dgst -sha256 <"$1" | awk '{ print $NF }'
    fi
}

# perm_of PATH: the first 10 characters of ls -ld, such as -rw-r--r-- or
# drwxr-x---, or nothing if PATH isn't there. Whatever ls adds after them (@,
# + or . on some systems) and its columns are dropped, so only the mode is
# compared. Links are not followed (-d lists a folder itself, not its files).
perm_of() {
    ls -ld "$1" 2>/dev/null | cut -c1-10
}

# looks_like_drvfs DIR: DIR holds at least one regular file and every one of
# them shows -rwxrwxrwx. That is WSL on Windows with the working copy on /mnt/c
# and the drive mounted without the metadata option: every file shows full
# permissions and chmod changes nothing. A check that needs a mode tests this
# first and points the learner to the Windows steps in the chmod lesson.
# -perm -0777 (all these bits set) is the POSIX form BSD and GNU find share.
looks_like_drvfs() {
    [ -n "$(find "$1" -type f -print 2>/dev/null | head -n 1)" ] &&
        [ -z "$(find "$1" -type f ! -perm -0777 -print 2>/dev/null | head -n 1)" ]
}

# fail_drvfs: the message for looks_like_drvfs, the same in every lesson.
fail_drvfs() {
    fail "every file in the work folder shows -rwxrwxrwx. On Windows that means WSL is ignoring chmod here: follow the Windows steps in the Example of the lesson chmod: changing permissions, then press Reset. Anywhere else, press Reset and set only the permissions the task asks for"
}
