# git-show: a new commit puts the exact line that "Tidy the recipes" removed
# back into tomato-soup.md, keeping the soup's other lines.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

tip=$(g rev-list --all --grep='^Add butter to the shopping list$' | tail -n 1)
line='- 1 tsp smoked paprika'
soup=$(file_at HEAD tomato-soup.md | sed 's/[[:space:]]*$//')

if [ "$(g rev-list --count "$tip..HEAD" || echo 0)" -eq 0 ]; then
  if grep -q '^- 1 tsp smoked paprika[[:space:]]*$' tomato-soup.md 2>/dev/null; then
    fail "The line is back in tomato-soup.md, but not committed yet."
  else
    fail "There's no new commit yet. Put the missing line back in tomato-soup.md, then commit."
  fi
  exit 0
fi
if ! printf '%s\n' "$soup" | grep -qxF -e "$line"; then
  if printf '%s\n' "$soup" | grep -qi paprika; then
    fail "tomato-soup.md mentions paprika, but not as the line that was removed. Copy that line exactly, dash and all."
  else
    fail "tomato-soup.md in your latest commit doesn't have the removed line back."
  fi
fi
# Every line the soup had before must still be there.
missing=$(file_at "$tip" tomato-soup.md | while IFS= read -r l; do
  [ -z "$l" ] && continue
  printf '%s\n' "$soup" | grep -qxF -e "$l" || echo x
done)
if [ -n "$missing" ]; then
  fail "Some of the soup's other lines are missing now. Put back only the removed line."
fi
exit 0
