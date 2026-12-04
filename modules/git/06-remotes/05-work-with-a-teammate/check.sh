# Checks one goal of the work-with-a-teammate project, named by the first
# argument. Sam's commit and Priya's are both in recipes's main, and
# shared.git's main matches it.
. "$MODULE_DIR/_lib/gitcheck.sh"

# s ARGS...: git in shared.git, errors hidden.
s() { git -C "$WORK_DIR/shared.git" "$@" 2>/dev/null; }

REPO="$WORK_DIR/recipes"
need_repo "The recipes folder isn't a Git repository any more. Press Reset to start again."

main=$(g rev-parse -q --verify refs/heads/main) || main=""
if [ -z "$main" ]; then
  fail "recipes has no main branch. Press Reset to start again."
  exit 0
fi

case "$1" in
priya)
  if ! g log --format=%ae "$main" | grep -qx priya@example.com; then
    fail "Priya's curry commit isn't in your main yet."
  elif ! in_commit "$main" curry.md; then
    fail "Priya's commit is in your history, but curry.md isn't in your main any more."
  fi
  ;;
mine)
  if ! file_at "$main" pancakes.md | grep -q "Serve with lemon"; then
    fail "Your pancake change, Serve with lemon and sugar, isn't in main any more. Press Reset to get it back."
  fi
  ;;
pushed)
  shared_main=$(s rev-parse -q --verify refs/heads/main) || shared_main=""
  if [ "$shared_main" = "$main" ]; then
    if ! s log --format=%ae refs/heads/main | grep -qx priya@example.com; then
      fail "shared.git no longer has Priya's commit: a push overwrote it. Press Reset and try again without forcing."
    fi
  elif [ -n "$shared_main" ] && g merge-base --is-ancestor "$shared_main" "$main"; then
    fail "shared.git doesn't have your commits yet: push them."
  elif ! s log --format=%ae refs/heads/main | grep -qx priya@example.com; then
    fail "shared.git no longer has Priya's commit: a push overwrote it. Press Reset and try again without forcing."
  else
    fail "shared.git has commits your main doesn't: bring them in, then push."
  fi
  ;;
finished)
  if merging; then
    fail "A merge is still in progress: finish it with git commit."
  elif rebasing; then
    fail "A rebase is still in progress: finish it, or stop it with git rebase --abort."
  elif [ -n "$(staged)$(unstaged)" ]; then
    fail "recipes has changes that aren't committed."
  elif [ "$(head_branch)" != main ]; then
    fail "recipes should be back on the main branch."
  fi
  ;;
*)
  fail "unknown goal $1"
  ;;
esac
exit 0
