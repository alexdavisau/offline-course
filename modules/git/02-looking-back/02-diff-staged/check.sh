# diff-staged: one new commit holding only the staged line (sugar), with a
# message that names it; the unstaged basil line stays in the file.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

tip=$(g rev-list --all --grep='^Add a shopping list$' | tail -n 1)
new=$(g rev-list --count "$tip..HEAD" || echo 0)

if [ "$new" -eq 0 ]; then
  fail "There's no new commit yet. Commit what's staged."
  exit 0
fi
if [ "$new" -gt 1 ]; then
  fail "There are $new new commits. Make just one, holding what was staged."
  exit 0
fi
soup=$(file_at HEAD tomato-soup.md)
if printf '%s\n' "$soup" | grep -qi basil; then
  fail "Your commit includes the basil line, which wasn't staged. Commit only what's staged."
fi
if ! printf '%s\n' "$soup" | grep -qx -e '- 1 tsp sugar'; then
  fail "Your commit doesn't hold the staged line."
fi
files=$(changed_in HEAD)
if [ -n "$files" ] && printf '%s\n' "$files" | grep -qvx tomato-soup.md; then
  fail "Your commit changes other files too. Commit only what's staged."
fi
msg=$(g log -1 --format=%B HEAD)
if ! printf '%s\n' "$msg" | grep -qi sugar; then
  if printf '%s\n' "$msg" | grep -qi basil; then
    fail "The message names the unstaged ingredient. Which line is staged? git diff --staged shows it."
  else
    fail "The commit message should name the ingredient the commit adds."
  fi
fi
if ! grep -qi basil tomato-soup.md 2>/dev/null; then
  fail "The basil line is gone from tomato-soup.md. Leave that edit in the file, not committed."
fi
exit 0
