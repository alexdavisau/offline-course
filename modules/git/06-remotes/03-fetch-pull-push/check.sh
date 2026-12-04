# fetch, pull and push: recipes has Priya's curry commit and a commit of
# shopping.txt after it, and shared.git's main matches recipes's main.
. "$MODULE_DIR/_lib/gitcheck.sh"

# s ARGS...: git in shared.git, errors hidden.
s() { git -C "$WORK_DIR/shared.git" "$@" 2>/dev/null; }

REPO="$WORK_DIR/recipes"
need_repo "The recipes folder isn't a Git repository any more. Press Reset to start again."

if merging; then
  fail "A merge is still in progress in recipes: finish it with git commit, or press Reset."
  exit 0
fi

main=$(g rev-parse -q --verify refs/heads/main) || main=""
if [ -z "$main" ]; then
  fail "recipes has no main branch. Press Reset to start again."
  exit 0
fi

# Priya's commit: the one she pushed, found by its author.
if ! s log --format=%ae refs/heads/main | grep -qx priya@example.com; then
  fail "shared.git no longer has Priya's commit: a forced push overwrote it. Press Reset and try again without forcing."
  exit 0
fi
if ! g log --format=%ae refs/heads/main | grep -qx priya@example.com; then
  fail "Priya's curry commit isn't in your main yet: get it from shared.git with git pull."
fi
if ! in_commit refs/heads/main shopping.txt; then
  fail "shopping.txt isn't committed on main yet."
fi

shared_main=$(s rev-parse -q --verify refs/heads/main) || shared_main=""
if [ "$shared_main" != "$main" ]; then
  if [ -n "$shared_main" ] && g merge-base --is-ancestor "$shared_main" "$main"; then
    fail "shared.git doesn't have your new commit yet: send it with git push."
  else
    fail "shared.git has commits your main doesn't: pull them first (git pull --no-rebase --no-edit if your branch has its own new commits), then push."
  fi
fi
exit 0
