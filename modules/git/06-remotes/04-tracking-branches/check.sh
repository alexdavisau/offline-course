# Tracking branches: desserts is on shared.git, at the same commit as in
# recipes, and recipes's desserts tracks origin/desserts.
. "$MODULE_DIR/_lib/gitcheck.sh"

# s ARGS...: git in shared.git, errors hidden.
s() { git -C "$WORK_DIR/shared.git" "$@" 2>/dev/null; }

REPO="$WORK_DIR/recipes"
need_repo "The recipes folder isn't a Git repository any more. Press Reset to start again."

local_d=$(g rev-parse -q --verify refs/heads/desserts) || local_d=""
if [ -z "$local_d" ] || ! in_commit "$local_d" desserts/lemon-slice.md; then
  fail "The desserts branch in recipes has lost its lemon slice commit. Press Reset to start again."
  exit 0
fi

if s cat-file -e refs/heads/main:desserts/lemon-slice.md; then
  fail "The lemon slice has gone into main on shared.git: push desserts to a branch of its own called desserts. Press Reset to start again."
fi

shared_d=$(s rev-parse -q --verify refs/heads/desserts) || shared_d=""
if [ -z "$shared_d" ]; then
  fail "shared.git has no desserts branch yet: push it there."
elif [ "$shared_d" != "$local_d" ]; then
  fail "desserts on shared.git isn't at the same commit as your desserts."
fi

remote=$(g config --get branch.desserts.remote) || remote=""
merge=$(g config --get branch.desserts.merge) || merge=""
if [ "$remote" != origin ] || [ "$merge" != refs/heads/desserts ]; then
  if [ -n "$shared_d" ]; then
    fail "desserts is on shared.git, but your desserts doesn't track origin/desserts yet: git branch -vv shows no upstream for it."
  else
    fail "Your desserts branch doesn't track origin/desserts yet."
  fi
fi
exit 0
