# gitignore: a committed .gitignore hides notes.tmp, .DS_Store and photos/,
# which are still on disk and not tracked; recipe files aren't hidden.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

if [ ! -f .gitignore ]; then
  fail "There's no .gitignore file in the recipe book yet."
  exit 0
fi
for p in notes.tmp .DS_Store photos/pancakes.jpg; do
  name=${p%%/*}
  [ "$name" != "$p" ] && name="$name/"
  if [ ! -e "$p" ]; then
    fail "$name is gone. Keep the files: tell Git to ignore them instead."
  elif g ls-files --error-unmatch -- "$p" >/dev/null; then
    fail "$name was added to Git, so .gitignore can't hide it. Press Reset, and leave the junk out of git add."
  elif ! g check-ignore -q -- "$p"; then
    fail "git status still lists $name. Add a line for it to .gitignore."
  fi
done
for p in curry.md desserts/lemon-slice.md; do
  if g check-ignore -q -- "$p"; then
    fail ".gitignore would also hide recipes such as $p. Make its lines match only the junk."
    break
  fi
done
if ! in_commit HEAD .gitignore; then
  fail "Commit .gitignore, so the rules are saved in the history."
elif ! g diff --quiet HEAD -- .gitignore; then
  fail "Commit your latest .gitignore: the one in the history is older."
fi
exit 0
