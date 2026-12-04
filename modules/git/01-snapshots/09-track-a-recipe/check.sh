# Checks one goal of the track-a-recipe project, named by the first argument.
# The recipe is curry.md at the top of the work folder. Prints one fail line
# per problem; no fail lines means the goal is met.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo "There's no Git repository here any more. Press Reset to start again."

R=curry.md
n=$(commit_count)

# nth N: "the oldest commit", "the 2nd commit" and so on, counting from the oldest.
nth() {
    case $1 in
    1) echo "the oldest commit" ;;
    2) echo "the 2nd commit" ;;
    3) echo "the 3rd commit" ;;
    *) echo "the ${1}th commit" ;;
    esac
}

# placeholder SUBJECT: whether a message says nothing about the change:
# one word, or only words such as "update", "commit", "initial" and numbers.
placeholder() {
    words=$(printf '%s' "$1" | tr 'A-Z' 'a-z' | tr -c 'a-z0-9.\n' ' ')
    set -- $words
    [ $# -lt 2 ] && return 0
    for w in "$@"; do
        case $w in
        wip|initial|final|latest|progress|work|minor|stuff|more|wip|update|updates|updated|change|changes|changed|edit|edits|edited|fix|fixes|fixed|commit|commits|save|saved|stuff|test|testing|misc|tmp|temp|done|more|again|file|files|it|second|third|next|another|version|v|[0-9]*|asdf*|x|xx*) ;;
        *) return 1 ;;
        esac
    done
    return 0
}

case "$1" in
commits)
    if [ "$n" -eq 0 ]; then
        fail "There are no commits yet."
    elif [ "$n" -lt 3 ]; then
        fail "There are $n commits so far: make at least three."
    fi
    ;;
each-changes)
    [ "$n" -eq 0 ] && { fail "There are no commits yet."; exit 0; }
    i=1
    for id in $(g rev-list --reverse HEAD); do
        if ! changed_in "$id" | grep -qx "$R"; then
            fail "$(nth "$i") doesn't change $R. Every commit should add to or change the recipe."
        fi
        i=$((i + 1))
    done
    ;;
messages)
    [ "$n" -eq 0 ] && { fail "There are no commits yet."; exit 0; }
    i=1
    for id in $(g rev-list --reverse HEAD); do
        s=$(g log -1 --format=%s "$id")
        if placeholder "$s"; then
            fail "The message of $(nth "$i") doesn't say what changed. Use a few words, such as what you added. Press Reset and commit again with clearer messages."
        fi
        i=$((i + 1))
    done
    dups=$(subjects | sort | uniq -d | head -n 1)
    [ -n "$dups" ] && fail "Two commits have the same message. Each message should say what that commit changed."
    ;;
recipe)
    if [ "$n" -eq 0 ] || ! in_commit HEAD "$R"; then
        fail "The newest commit doesn't hold $R yet."
        exit 0
    fi
    codes=$(file_at HEAD "$R" | tr -d '\r' | awk '
        /^# [^ ]/ { title = 1 }
        tolower($0) ~ /^##[ \t]+ingredients:?[ \t]*$/ { sec = "i"; ing = 1; next }
        tolower($0) ~ /^##[ \t]+method:?[ \t]*$/ { sec = "m"; meth = 1; next }
        /^#/ { sec = "" ; next }
        sec == "i" && /^[-*][ \t]+[^ \t]/ { items++ }
        sec == "m" && /^[0-9]+\.[ \t]+[^ \t]/ { steps++ }
        END {
            if (!title) print "t"
            if (!ing) print "i"; else if (items < 1) print "I"
            if (!meth) print "m"; else if (steps < 1) print "M"
        }')
    for code in $codes; do
        case $code in
        t) fail "The committed $R has no title line starting with # and a space." ;;
        i) fail "The committed $R has no ## Ingredients heading." ;;
        I) fail "The ## Ingredients section of the committed $R has no list items starting with - and a space." ;;
        m) fail "The committed $R has no ## Method heading." ;;
        M) fail "The ## Method section of the committed $R has no numbered steps such as 1. and a space." ;;
        esac
    done
    ;;
committed)
    if untracked | grep -qx "$R"; then
        fail "$R isn't in any commit yet."
    elif staged | grep -qx "$R" || unstaged | grep -qx "$R"; then
        fail "$R has changes that aren't committed yet. Stage it and commit."
    elif [ ! -f "$WORK_DIR/$R" ]; then
        fail "There's no $R in the work folder."
    fi
    ;;
*)
    fail "unknown goal $1"
    ;;
esac
exit 0
