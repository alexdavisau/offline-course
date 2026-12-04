# branch-and-switch: a branch soup-ideas at main's commit, and HEAD on it.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

tip=$(g rev-list --all --grep='^Add a shopping list$' | tail -n 1)

if ! branch_exists soup-ideas; then
  others=$(g for-each-ref --format='%(refname:short)' refs/heads | grep -vx main)
  if [ -n "$others" ]; then
    fail "There's no branch called soup-ideas. Check the name's spelling: a dash between the words."
  else
    fail "There's no branch called soup-ideas yet."
  fi
  exit 0
fi
if [ "$(g rev-parse main)" != "$tip" ]; then
  fail "main has moved. Press Reset, and this time don't commit."
  exit 0
fi
if [ "$(g rev-parse soup-ideas)" != "$tip" ]; then
  fail "soup-ideas should point at the same commit as main. Don't commit anything yet."
fi
if [ "$(head_branch)" != soup-ideas ]; then
  fail "You're not on soup-ideas yet. Making a branch doesn't switch to it."
fi
exit 0
