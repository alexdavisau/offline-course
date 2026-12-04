# three-way-merge: main's latest commit is a merge of the setup's main and
# soup-ideas (two parents, in that order), with both sides' changes.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

mtip=$(g rev-list --all --grep='^Add basil to the shopping list$' | tail -n 1)
btip=$(g rev-list --all --grep='^Add basil to the soup$' | tail -n 1)

if [ "$(g rev-parse soup-ideas)" != "$btip" ]; then
  fail "soup-ideas has moved. The merge belongs on main: press Reset and stay on main."
  exit 0
fi
if merging; then
  fail "The merge isn't finished. Run git status to see why."
  exit 0
fi
if [ "$(g rev-parse main)" = "$mtip" ]; then
  fail "main has no merge yet. Merge soup-ideas into it."
  exit 0
fi
if [ "$(parents main)" != 2 ]; then
  fail "main's latest commit isn't a merge commit with two parents. Use git merge on main."
elif [ "$(g rev-parse main^1)" != "$mtip" ] || [ "$(g rev-parse main^2)" != "$btip" ]; then
  fail "main's merge commit should join main's last commit and soup-ideas, and nothing else."
else
  file_at main tomato-soup.md | grep -qi basil || fail "main's tomato-soup.md lost the basil."
  file_at main shopping.txt | grep -qix basil || fail "main's shopping.txt lost the basil."
fi
if [ "$(head_branch)" != main ]; then
  fail "Finish on main."
elif ! clean_tree; then
  fail "git status lists changes. Leave nothing uncommitted."
fi
exit 0
