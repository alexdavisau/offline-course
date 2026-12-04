# git rebase: desserts has been rebased onto main: main is unchanged, and
# desserts is main plus the two lemon slice commits, with no merge commit.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

if rebasing; then
  fail "A rebase is still in progress: finish it with git rebase --continue, or stop it with git rebase --abort."
  exit 0
fi
if ! branch_exists desserts; then
  fail "There's no desserts branch any more. Press Reset to start again."
  exit 0
fi

# main must still be the three commits it started with, ending in the curry.
if in_commit main desserts/lemon-slice.md && [ "$(g log -1 --format=%s main)" != "Add curry" ]; then
  fail "main has moved forward to take in desserts: leave main where it is, and move only desserts. Press Reset to start again."
  exit 0
fi
if [ "$(commit_count main)" != 3 ] || [ "$(g log -1 --format=%s main)" != "Add curry" ] || in_commit main desserts/lemon-slice.md; then
  fail "main has changed: the rebase ran on main. Press Reset, switch to desserts, then rebase it onto main."
  exit 0
fi

if [ -n "$(g rev-list --merges main..desserts)" ]; then
  fail "desserts has a merge commit: that's a merge, not a rebase. Press Reset and use git rebase."
  exit 0
fi
if ! g merge-base --is-ancestor main desserts; then
  fail "desserts doesn't start from the tip of main yet: it still branches off before the curry."
  exit 0
fi

new=$(g log --reverse --format=%s main..desserts | tr '\n' '|')
if [ "$new" != "Add lemon slice|Add the lemon slice method|" ]; then
  fail "desserts should be main plus its own two lemon slice commits, in their order."
fi
if ! in_commit desserts curry.md || ! file_at desserts desserts/lemon-slice.md | grep -q "Press into a tin"; then
  fail "desserts should hold both the curry and the whole lemon slice recipe."
fi
exit 0
