# git-add: pancakes.md is staged, tomato-soup.md isn't, and no new commit was made.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo "There's no Git repository here any more. Press Reset to start again."

if [ "$(commit_count)" -gt 1 ]; then
    fail "There's a new commit. This lesson only stages: press Reset, then stage without committing."
    exit 0
fi
list=$(staged)
if [ -z "$list" ]; then
    fail "Nothing is staged yet."
    exit 0
fi
printf '%s\n' "$list" | grep -qx 'pancakes.md' || fail "pancakes.md isn't staged yet."
if printf '%s\n' "$list" | grep -qx 'tomato-soup.md'; then
    fail "tomato-soup.md is staged too, but it isn't finished. Press Reset, then stage only pancakes.md."
fi
other=$(printf '%s\n' "$list" | grep -vx 'pancakes.md' | grep -vx 'tomato-soup.md' | head -n 1)
[ -n "$other" ] && fail "Something other than pancakes.md is staged ($other). Press Reset, then stage only pancakes.md."
printf '%s\n' "$(unstaged)" | grep -qx 'pancakes.md' && fail "pancakes.md changed after you staged it. Stage it again."
exit 0
