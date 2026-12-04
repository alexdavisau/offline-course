# git-diff: exactly one new commit on main, holding the new soup ingredient
# and nothing else; the pancake typo stays out of it.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

# The setup's last commit (looked up by its message, so no hash is written here).
tip=$(g rev-list --all --grep='^Add a shopping list$' | tail -n 1)
new=$(g rev-list --count "$tip..HEAD" || echo 0)

if [ "$new" -eq 0 ]; then
  fail "There's no new commit yet. Commit the good change."
  exit 0
fi
if [ "$new" -gt 1 ]; then
  fail "There are $new new commits. Make just one, holding the good change."
  exit 0
fi
files=$(changed_in HEAD)
if printf '%s\n' "$files" | grep -qx pancakes.md; then
  fail "Your commit includes pancakes.md, which holds the typo. Commit only the good change."
fi
if ! printf '%s\n' "$files" | grep -qx tomato-soup.md; then
  fail "Your commit doesn't hold the change to tomato-soup.md."
elif ! file_at HEAD tomato-soup.md | grep -qx -e '- 1 pinch of salt'; then
  fail "tomato-soup.md in your commit is missing the new ingredient line."
fi
if [ -n "$files" ] && printf '%s\n' "$files" | grep -qvx -e pancakes.md -e tomato-soup.md; then
  fail "Your commit changes files that the lesson didn't touch. Commit only the good change."
fi
exit 0
