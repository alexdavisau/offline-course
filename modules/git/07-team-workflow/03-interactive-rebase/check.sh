# Interactive rebase: the three curry commits are one commit, "Add curry",
# holding the finished recipe, on top of the three unchanged commits before.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

if rebasing; then
  fail "A rebase is still in progress: finish it with git rebase --continue, or stop it with git rebase --abort."
  exit 0
fi
if [ "$(head_branch)" != main ]; then
  fail "You should be on the main branch."
  exit 0
fi

# The finished curry, as the last of the three commits left it.
want=$(printf '%s\n' "# Curry" "" "## Ingredients" "" "- 1 onion" "- 2 tablespoons curry paste" "- 1 tin coconut milk" "- 1 cup rice" "" "## Method" "" "1. Fry the onion and paste." "2. Add the coconut milk and simmer." "3. Serve on the rice.")

before=$(g log --format=%s HEAD~1 | tr '\n' '|')
if [ "$before" != "Add tomato soup|Add pancakes|Start the recipe book|" ] || in_commit HEAD~1 curry.md; then
  n=$(commit_count)
  if [ "$n" -gt 4 ]; then
    fail "There are still $((n - 3)) curry commits: fold them into one."
  else
    fail "The commits before the curry have changed: only the last three should be touched. Press Reset and use HEAD~3."
  fi
  exit 0
fi

if [ "$(g log -1 --format=%s)" != "Add curry" ]; then
  fail "The one curry commit's message should be Add curry. Use fixup, which keeps the first commit's message."
fi
if [ "$(file_at HEAD curry.md)" != "$want" ]; then
  fail "curry.md isn't the finished recipe: the typo fix and the rice must both stay. Drop removes a commit's change; fixup keeps it."
fi
if [ "$(changed_in HEAD)" != curry.md ]; then
  fail "The curry commit should change only curry.md."
fi
exit 0
