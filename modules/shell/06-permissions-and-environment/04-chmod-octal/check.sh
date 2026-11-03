# chmod-octal: backup.sh 750, api.key 600, roster.csv 640, as target modes.
# Each wrong file names which of its three digits are wrong, never the number.
. "$MODULE_DIR/_lib/shellcheck.sh"

for f in kit/backup.sh kit/api.key kit/roster.csv; do
    if ! has_file "$f"; then
        fail "$f has gone — press Reset to get it back"
        exit 0
    fi
done
if looks_like_drvfs kit; then
    fail_drvfs
    exit 0
fi

# want FILE MODE: one fail line if FILE's mode isn't MODE, naming the wrong digits.
want() {
    have=$(perm_of "$1")
    [ "$have" = "$2" ] && return 0
    wrong=
    [ "$(printf '%s' "$have" | cut -c2-4)" = "$(printf '%s' "$2" | cut -c2-4)" ] || wrong="$wrong owner"
    [ "$(printf '%s' "$have" | cut -c5-7)" = "$(printf '%s' "$2" | cut -c5-7)" ] || wrong="$wrong group"
    [ "$(printf '%s' "$have" | cut -c8-10)" = "$(printf '%s' "$2" | cut -c8-10)" ] || wrong="$wrong others"
    set -- $wrong
    case $# in
    1) fail "$f isn't right yet: the $1 digit is wrong (owner, group, others, in that order)" ;;
    2) fail "$f isn't right yet: the $1 and $2 digits are wrong (owner, group, others, in that order)" ;;
    *) fail "$f isn't right yet: all three digits are wrong (owner, group, others, in that order)" ;;
    esac
}

f=kit/backup.sh
want "$f" "-rwxr-x---"
f=kit/api.key
want "$f" "-rw-------"
f=kit/roster.csv
want "$f" "-rw-r-----"
exit 0
