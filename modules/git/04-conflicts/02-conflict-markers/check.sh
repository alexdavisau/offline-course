# conflict-markers: a merge of spicy into main is in progress (or done).
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

spicy=$(g rev-parse -q --verify refs/heads/spicy) || {
  fail "The spicy branch has gone. Press Reset to start again."
  exit 0
}
branch=$(head_branch)
if [ "$branch" != main ]; then
  if [ -z "$branch" ]; then
    fail "HEAD isn't on a branch. Press Reset, then merge spicy while you're on main."
  else
    fail "You're on $branch, not main. Press Reset, then merge spicy while you're on main."
  fi
elif merging; then
  [ "$(g rev-parse MERGE_HEAD)" = "$spicy" ] ||
    fail "A merge is going, but not of spicy. Press Reset, then merge spicy into main."
elif [ "$(parents HEAD)" = 2 ] && [ "$(g rev-parse HEAD^2)" = "$spicy" ]; then
  : # went on and finished the merge: fine
else
  fail "No merge is going on. Merge spicy into main, and stop when Git reports a conflict."
fi
exit 0
