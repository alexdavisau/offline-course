# git-log: history.txt holds the one-line log of the whole history, newest
# first: one line per commit, each starting with a prefix of that commit's ID
# and ending with its message. Colour codes and decorations such as
# "(HEAD -> main)" are allowed, since a learner's own Git settings may add them.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo "There's no Git repository here any more. Press Reset to start again."

f="$WORK_DIR/history.txt"
if [ ! -f "$f" ]; then
    fail "There's no history.txt in the work folder yet."
    exit 0
fi
esc=$(printf '\033')
text=$(tr -d '\r' < "$f" | sed "s/${esc}\[[0-9;]*m//g" | grep -v '^[[:space:]]*$')
if [ -z "$text" ]; then
    fail "history.txt is empty."
    exit 0
fi
if printf '%s\n' "$text" | grep -q '^commit [0-9a-f]'; then
    fail "history.txt holds the long form of the log. Save the one-line form instead."
    exit 0
fi
want=$(commit_count)
have=$(printf '%s\n' "$text" | wc -l | tr -d ' ')
if [ "$have" -ne "$want" ]; then
    if [ "$have" -eq 1 ]; then lines="1 line"; else lines="$have lines"; fi
    fail "history.txt has $lines, but the history has $want commits. Save the whole log, one line per commit."
    exit 0
fi
i=1
for id in $(g rev-list HEAD); do
    line=$(printf '%s\n' "$text" | sed -n "${i}p")
    first=${line%% *}
    msg=$(g log -1 --format=%s "$id")
    case $id in
    "$first"*) ok=1 ;;
    *) ok=0 ;;
    esac
    if [ "$ok" = 0 ] || [ ${#first} -lt 4 ]; then
        if [ "$i" = 1 ] && printf '%s\n' "$text" | grep -q "^$(g rev-parse --short HEAD)"; then
            fail "Line 1 isn't the newest commit's line. Save the log in Git's own order."
        else
            fail "Line $i of history.txt doesn't start with a commit ID. Save the log exactly as Git prints it."
        fi
        exit 0
    fi
    case $line in
    *"$msg") ;;
    *)
        fail "Line $i of history.txt doesn't end with that commit's message. Save the log exactly as Git prints it."
        exit 0
        ;;
    esac
    i=$((i + 1))
done
exit 0
