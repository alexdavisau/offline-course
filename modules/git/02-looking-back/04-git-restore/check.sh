# git-restore: pancakes.md is back to its committed version (nothing staged
# or changed); the good change to tomato-soup.md is still in the file.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

tip=$(g rev-list --all --grep='^Add a shopping list$' | tail -n 1)

if [ "$(g rev-parse HEAD)" != "$tip" ]; then
  fail "There's a new commit. This lesson needs none: press Reset and try again without committing."
  exit 0
fi
if staged | grep -qx pancakes.md; then
  fail "pancakes.md's change is staged, so git restore alone can't reach it. Unstage it with git restore --staged pancakes.md, then git restore pancakes.md."
elif ! g diff --quiet HEAD -- pancakes.md; then
  fail "pancakes.md still has changes. Throw them away with git restore."
fi
if ! grep -qx -e '- 1 pinch of salt' tomato-soup.md 2>/dev/null; then
  fail "The good change to tomato-soup.md is gone. Restore only pancakes.md."
fi
exit 0
