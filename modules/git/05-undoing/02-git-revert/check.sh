# git-revert: a new commit undoes "Season the soup"; the curry and the
# history stay.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

if [ "$(head_branch)" != main ]; then
  fail "You're not on main any more. Press Reset to start again."
  exit 0
fi
gd=$(g rev-parse --absolute-git-dir)
if [ -f "$gd/REVERT_HEAD" ] || [ -d "$gd/sequencer" ]; then
  fail "A revert is still in progress: git status says how to finish it."
  exit 0
fi
season=$(g log --format='%H %s' HEAD | awk '$0 ~ / Season the soup$/ { print $1; exit }')
if [ -z "$season" ]; then
  fail "Season the soup has gone from main's history: revert keeps it, and adds a commit that undoes it. Press Reset to start again."
  exit 0
fi
if ! subjects | grep -qx "Add pumpkin curry"; then
  fail "Add pumpkin curry has gone from main's history. Press Reset to start again."
  exit 0
fi
if [ "$(g log -1 --format=%s HEAD)" = "Add pumpkin curry" ]; then
  fail "main has no new commit yet: undo Season the soup with git revert."
  exit 0
fi
if ! in_commit HEAD curry.md; then
  fail "curry.md has gone: undo only Season the soup, not the curry."
fi
if [ "$(g rev-parse HEAD:tomato-soup.md)" != "$(g rev-parse "$season^:tomato-soup.md")" ]; then
  if file_at HEAD tomato-soup.md | grep -q 'salt'; then
    fail "The soup in the newest commit still has the salt in it."
  else
    fail "tomato-soup.md in the newest commit isn't back to how it was before Season the soup."
  fi
fi
clean_tree || fail "Some changes aren't committed: git status shows what's left."
exit 0
