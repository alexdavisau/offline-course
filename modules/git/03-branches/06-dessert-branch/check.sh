# Checks one goal of the dessert-branch project, named by the first argument.
# The setup's last commit is found by its message, never by a hash.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

tip=$(g rev-list --all --grep='^Add a shopping list$' | tail -n 1)

# no_dessert: stop with a message when there's no dessert branch.
no_dessert() {
  if ! branch_exists dessert; then
    if [ -n "$(g rev-list --merges "$tip..main")" ]; then
      fail "dessert was deleted. Press Reset, or make it again at the commit you merged."
    else
      fail "There's no branch called dessert yet."
    fi
    exit 0
  fi
}

case "$1" in
branch)
  no_dessert
  if [ "$(g rev-list --count "$tip..dessert" || echo 0)" -eq 0 ]; then
    fail "dessert has no new commits yet."
  elif ! g merge-base --is-ancestor "$tip" dessert; then
    fail "dessert should start from the recipe book's latest commit."
  else
    # Commits made on main itself: on its own line, not merges, not dessert's.
    for c in $(g rev-list --first-parent "$tip..main"); do
      [ "$(parents "$c")" = 1 ] || continue
      g merge-base --is-ancestor "$c" dessert && continue
      if changed_in "$c" | grep -q '^desserts/'; then
        fail "The lemon slice was committed straight on main. Do the dessert work on the dessert branch."
        break
      fi
    done
    # Once merged, dessert must have brought commits main didn't have.
    if g merge-base --is-ancestor dessert main; then
      m=""
      for c in $(g rev-list --first-parent --merges "$tip..main"); do
        [ "$(g rev-parse "$c^2")" = "$(g rev-parse dessert)" ] && m=$c && break
      done
      if [ -z "$m" ] || g merge-base --is-ancestor dessert "$m^1"; then
        fail "dessert has no commits of its own that main lacked. Commit the dessert work on dessert, not on main."
      fi
    fi
  fi
  ;;
recipe)
  no_dessert
  if ! in_commit dessert desserts/lemon-slice.md; then
    fail "dessert's latest commit has no desserts/lemon-slice.md."
  elif ! file_at dessert desserts/lemon-slice.md | sed -n 1p | grep -qix '# lemon slice[[:space:]]*'; then
    fail "desserts/lemon-slice.md should start with the line # Lemon slice."
  fi
  ;;
readme)
  no_dessert
  readme=$(file_at dessert README.md)
  if ! printf '%s\n' "$readme" | grep -qx '## Desserts[[:space:]]*'; then
    fail "README.md on dessert has no ## Desserts heading line yet."
  elif [ "$(printf '%s\n' "$readme" | sed -n 1p)" != "# Sam's recipe book" ]; then
    fail "README.md on dessert should still start with the book's title. Add the section, don't replace the file."
  fi
  ;;
shopping)
  found=""
  for c in $(g rev-list --first-parent "$tip..main"); do
    [ "$(parents "$c")" = 1 ] || continue
    branch_exists dessert && g merge-base --is-ancestor "$c" dessert && continue
    changed_in "$c" | grep -qx shopping.txt && found=1
  done
  if ! file_at main shopping.txt | grep -qix 'lemons[[:space:]]*'; then
    fail "main's shopping.txt has no lemons line yet."
  elif [ -z "$found" ]; then
    # A lemons commit on main's own line (not one bundled with the recipe):
    # made on main, but before dessert started or with dessert made at the end.
    early=""
    for c in $(g rev-list --first-parent "$tip..main"); do
      [ "$(parents "$c")" = 1 ] || continue
      changed_in "$c" | grep -q '^desserts/' && continue
      changed_in "$c" | grep -qx shopping.txt && early=1
    done
    if [ -n "$early" ]; then
      fail "Commit lemons on main after starting dessert, so main has moved on when you merge."
    else
      fail "lemons should be committed on main itself, not on dessert."
    fi
  fi
  ;;
merged)
  no_dessert
  d=$(g rev-parse dessert)
  if merging; then
    fail "A merge is still half done. Run git status to see why."
  elif ! g merge-base --is-ancestor "$d" main; then
    fail "dessert isn't merged into main yet."
  elif [ "$(parents main)" != 2 ] || [ "$(g rev-parse main^2)" != "$d" ]; then
    fail "main's latest commit should be the merge commit that joins dessert."
  elif ! in_commit main desserts/lemon-slice.md || ! file_at main README.md | grep -qx '## Desserts[[:space:]]*' || ! file_at main shopping.txt | grep -qix 'lemons[[:space:]]*'; then
    fail "main after the merge should have the recipe, the README section and the lemons."
  elif [ "$(head_branch)" != main ]; then
    fail "Finish on main."
  elif ! clean_tree; then
    fail "git status lists changes. Leave nothing uncommitted."
  fi
  ;;
*)
  fail "unknown goal $1"
  ;;
esac
exit 0
