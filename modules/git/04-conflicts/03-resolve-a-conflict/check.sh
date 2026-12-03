# resolve-a-conflict: main's newest commit merges spicy, and its soup keeps
# both changes to the last step, with no conflict markers.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

# markers TEXT: whether TEXT has a conflict marker line.
markers() {
  printf '%s\n' "$1" | grep -Eq '^(<<<<<<<|=======|>>>>>>>|\|\|\|\|\|\|\|)'
}

f=tomato-soup.md
spicy=$(g rev-parse -q --verify refs/heads/spicy) || {
  fail "The spicy branch has gone. Press Reset to start again."
  exit 0
}
branch=$(head_branch)
if [ "$branch" != main ]; then
  fail "You're not on main any more. Press Reset to start again from the conflict."
  exit 0
fi
if merging; then
  if markers "$(cat "$f" 2>/dev/null)"; then
    fail "$f still has conflict markers. Edit it so only the recipe is left, then stage it and commit."
  elif [ -n "$(g ls-files -u)" ]; then
    fail "$f looks fixed, but Git still lists it as unmerged: stage it with git add, then commit."
  else
    fail "The conflict is resolved and staged, but the merge isn't committed yet."
  fi
  exit 0
fi
if [ "$(parents HEAD)" != 2 ] || [ "$(g rev-parse HEAD^2)" != "$spicy" ]; then
  fail "main's newest commit isn't the merge of spicy. Press Reset to start again from the conflict."
  exit 0
fi
[ "$(g log -1 --format=%s HEAD^1)" = "Simmer the soup longer" ] ||
  fail "The merge commit's first parent should be main's old tip, Simmer the soup longer. Press Reset to start again."

soup=$(file_at HEAD "$f")
if markers "$soup"; then
  fail "The merge commit's $f still has conflict markers. Press Reset, and remove them before you commit."
  exit 0
fi
steps=$(printf '%s\n' "$soup" | grep -E '^[0-9]+\.' || true)
if ! printf '%s\n' "$steps" | grep -q '30 minutes'; then
  fail "main's change, simmering for 30 minutes, isn't in the soup's method."
fi
if ! printf '%s\n' "$steps" | grep -qi 'chilli'; then
  fail "spicy's change, blending with a chilli, isn't in the soup's method."
fi
for line in "- 6 tomatoes" "- 1 onion" "- 2 cups stock" "- 1 red chilli" "1. Soften the onion." "2. Add the tomatoes and stock."; do
  printf '%s\n' "$soup" | grep -qxF -- "$line" || {
    fail "The line \"$line\" is missing from the soup. Keep the rest of the recipe as it is."
  }
done
clean_tree || fail "Some changes aren't committed: git status shows what's left."
exit 0
