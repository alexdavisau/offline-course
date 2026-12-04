# commit-on-a-branch: soup-ideas has new commits adding basil to the soup;
# main hasn't moved, and HEAD is back on main with nothing left over.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

tip=$(g rev-list --all --grep='^Add a shopping list$' | tail -n 1)

if ! branch_exists soup-ideas; then
  fail "The branch soup-ideas is gone. Press Reset to get it back."
  exit 0
fi
if [ "$(g rev-parse main)" != "$tip" ]; then
  fail "There's a new commit on main. The basil belongs on soup-ideas: press Reset and switch first."
  exit 0
fi
new=$(g rev-list --count "main..soup-ideas" || echo 0)
if [ "$new" -eq 0 ]; then
  fail "soup-ideas has no new commit yet. Commit the basil on it."
elif ! g merge-base --is-ancestor main soup-ideas; then
  fail "soup-ideas doesn't start from main's commit any more. Press Reset and try again."
elif ! file_at soup-ideas tomato-soup.md | grep -qi basil; then
  fail "The commit on soup-ideas doesn't add a basil line to tomato-soup.md."
elif g diff --name-only main soup-ideas | grep -qvx tomato-soup.md; then
  fail "The commit on soup-ideas changes other files too. Change only tomato-soup.md."
fi
if [ "$(head_branch)" != main ]; then
  fail "Switch back to main at the end."
elif ! clean_tree; then
  fail "There's an uncommitted change on main. Commit on soup-ideas before you switch."
fi
exit 0
