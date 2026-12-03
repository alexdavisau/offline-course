# Checks one goal of the clean-history project, named by the first argument.
# The setup's commits are found by message, and its file texts are written
# here, so nothing depends on a hash.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

tip=$(g rev-list --all --grep='^Add a shopping list$' | tail -n 1)
junk='notes.tmp .DS_Store photos/pancakes.jpg photos/soup.jpg'

# junk_name PATH: photos/x.jpg is reported as photos/.
junk_name() {
  case $1 in photos/*) echo "photos/" ;; *) echo "$1" ;; esac
}

case "$1" in
ignored)
  if [ ! -f .gitignore ]; then
    fail "There's no .gitignore file yet."
  elif ! in_commit HEAD .gitignore; then
    fail ".gitignore isn't committed yet."
  else
    for p in $junk; do
      if [ ! -e "$p" ]; then
        fail "$(junk_name "$p") was deleted. Keep the junk on disk and have Git ignore it."
        break
      fi
      if ! g check-ignore -q --no-index -- "$p"; then
        fail ".gitignore doesn't cover $(junk_name "$p") yet."
        break
      fi
    done
    for p in curry.md desserts/lemon-slice.md; do
      if g check-ignore -q --no-index -- "$p"; then
        fail ".gitignore also hides recipe files such as $p. Make its lines match only the junk."
        break
      fi
    done
  fi
  ;;
no-junk)
  for p in $junk; do
    if g ls-files --error-unmatch -- "$p" >/dev/null; then
      fail "$(junk_name "$p") is still staged or tracked. Unstage it before you commit."
      break
    fi
  done
  for c in $(g rev-list "$tip..HEAD"); do
    if changed_in "$c" | grep -qx -e notes.tmp -e .DS_Store -e 'photos/.*'; then
      fail "A new commit holds junk files. Press Reset and keep them out of every commit."
      break
    fi
  done
  ;;
curry)
  want='# Chickpea curry

## Ingredients

- 1 tin of chickpeas
- 1 tin of tomatoes
- 2 tbsp curry paste

## Method

1. Fry the paste.
2. Add the rest and simmer.'
  if ! in_commit HEAD curry.md; then
    fail "curry.md isn't committed yet."
  elif [ "$(file_at HEAD curry.md)" != "$want" ]; then
    fail "curry.md in your latest commit isn't the recipe as Sam wrote it."
  fi
  ;;
pancakes)
  if ! file_at HEAD pancakes.md | grep -qx '3\. Serve with lemon and sugar\.'; then
    fail "The new pancake step isn't committed yet."
  fi
  ;;
soup)
  if [ "$(file_at HEAD tomato-soup.md)" != "$(file_at "$tip" tomato-soup.md)" ]; then
    fail "The soup typo was committed. Press Reset, and throw it away instead."
  elif ! g diff --quiet HEAD -- tomato-soup.md; then
    fail "tomato-soup.md still has the typo in it. Throw that change away."
  fi
  ;;
tidy)
  if ! clean_tree; then
    fail "git status still lists changes or new files. Commit, restore or ignore each one."
  fi
  ;;
*)
  fail "unknown goal $1"
  ;;
esac
exit 0
