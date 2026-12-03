# restore-staged: one new commit holding only tomato-soup.md; the
# half-finished pancake edit is still in the file, not committed.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

tip=$(g rev-list --all --grep='^Add a shopping list$' | tail -n 1)
new=$(g rev-list --count "$tip..HEAD" || echo 0)

if ! grep -q '^## Toppings' pancakes.md 2>/dev/null; then
  fail "Your pancake edits are gone from pancakes.md. git restore --staged unstages a file but keeps its changes."
fi
if [ "$new" -eq 0 ]; then
  fail "There's no new commit yet. Commit the soup change."
  exit 0
fi
if [ "$new" -gt 1 ]; then
  fail "There are $new new commits. Make just one, holding the soup change."
  exit 0
fi
files=$(changed_in HEAD)
if printf '%s\n' "$files" | grep -qx pancakes.md; then
  fail "Your commit includes pancakes.md, which isn't finished. Unstage it before you commit."
fi
if ! printf '%s\n' "$files" | grep -qx tomato-soup.md; then
  fail "Your commit doesn't hold the change to tomato-soup.md."
fi
exit 0
