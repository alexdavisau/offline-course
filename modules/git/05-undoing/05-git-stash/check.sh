# git-stash: main has the typo fixed in its own commit; Sam is back on
# smoky with the unfinished paprika line, and the stash is empty.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

wip="- 1 teaspoon smoked paprika"
if ! branch_exists smoky; then
  fail "The smoky branch has gone. Press Reset to start again."
  exit 0
fi

# main: one fix of shopping.txt on top of "Shop for the lemon slice".
shop=$(g log --format='%H %s' refs/heads/main | awk '$0 ~ / Shop for the lemon slice$/ { print $1; exit }')
if [ -z "$shop" ]; then
  fail "main has lost its Shop for the lemon slice commit. Press Reset to start again."
  exit 0
fi
list=$(file_at refs/heads/main shopping.txt)
if [ "$(g rev-parse refs/heads/main)" = "$shop" ]; then
  if file_at refs/heads/smoky shopping.txt | grep -qx 'lemons'; then
    fail "The typo is fixed on smoky, but main still says lemmons: fix it on main."
  else
    fail "main has no new commit yet: fix lemmons on main and commit it."
  fi
elif printf '%s\n' "$list" | grep -q 'lemmons' || ! printf '%s\n' "$list" | grep -qx 'lemons'; then
  fail "main's shopping.txt should say lemons, not lemmons."
else
  other=$(g diff --name-only "$shop" refs/heads/main | grep -vx 'shopping.txt' | head -n 1)
  [ -z "$other" ] || fail "main's new commit also changes $other: commit only the shopping list fix on main."
fi

# smoky: the unfinished work stays out of the history.
if [ "$(g log -1 --format=%s refs/heads/smoky)" != "Make the soup smoky" ]; then
  fail "smoky has a new commit: the unfinished paprika work belongs in the stash, not a commit. Press Reset to start again."
  exit 0
fi
branch=$(head_branch)
stashed=$(g stash list | head -n 1)
if [ "$branch" != smoky ]; then
  if grep -qxF -- "$wip" tomato-soup.md 2>/dev/null; then
    fail "The paprika work came back on ${branch:-a commit, not a branch}, not smoky. Press Reset, and switch back to smoky before you bring it back."
  else
    fail "You're on ${branch:-a commit, not a branch}. Switch back to smoky, then bring your work back."
  fi
elif ! grep -qxF -- "$wip" tomato-soup.md 2>/dev/null; then
  if [ -n "$stashed" ]; then
    fail "Your paprika work is still in the stash: bring it back with git stash pop."
  else
    fail "The unfinished paprika line has gone from tomato-soup.md. Press Reset to start again."
  fi
elif [ -n "$stashed" ]; then
  fail "Your work is back, but the stash still holds an entry: pop brings it back and removes it (after apply, remove it with git stash drop)."
fi
exit 0
