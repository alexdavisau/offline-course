# git clone: recipes is a clone of shared.git, with its origin remote and
# main checked out. shared.git itself must be unchanged.
. "$MODULE_DIR/_lib/gitcheck.sh"

# s ARGS...: git in shared.git, errors hidden.
s() { git -C "$WORK_DIR/shared.git" "$@" 2>/dev/null; }

shared_main=$(s rev-parse -q --verify refs/heads/main) || shared_main=""
if [ -z "$shared_main" ]; then
  fail "shared.git has lost its main branch. Press Reset to start again."
  exit 0
fi

if [ ! -d "$WORK_DIR/recipes" ]; then
  if [ -d "$WORK_DIR/shared" ]; then
    fail "There's a folder called shared but no recipes: put the new folder's name, recipes, at the end of git clone."
  else
    fail "There's no recipes folder yet: make it with git clone."
  fi
  exit 0
fi

if [ -f "$WORK_DIR/recipes/HEAD" ] && [ -d "$WORK_DIR/recipes/objects" ]; then
  fail "recipes is a copy of the bare repository itself, with no files to work on. Press Reset, then make recipes with git clone."
  exit 0
fi

REPO="$WORK_DIR/recipes"
need_repo "recipes isn't a Git repository. Press Reset, then make it with git clone."

url=$(g config --get remote.origin.url) || url=""
if [ -z "$url" ]; then
  fail "recipes has no remote called origin. git clone sets it up for you: press Reset and clone shared.git."
  exit 0
fi
want=$(cd "$WORK_DIR/shared.git" && pwd -P)
case $url in
file://*) url=${url#file://} ;;
esac
got=$(cd "$WORK_DIR/recipes" 2>/dev/null && cd "$url" 2>/dev/null && pwd -P) || got=""
if [ "$got" != "$want" ]; then
  fail "The origin remote in recipes doesn't point at shared.git. Press Reset, then clone shared.git."
fi

if [ "$(head_branch)" != main ]; then
  fail "recipes should be on the main branch, as git clone leaves it."
fi
if [ "$(g rev-parse -q --verify refs/heads/main)" != "$shared_main" ]; then
  fail "main in recipes should hold exactly the commits in shared.git."
fi
if [ ! -f "$WORK_DIR/recipes/README.md" ] || [ ! -f "$WORK_DIR/recipes/pancakes.md" ]; then
  fail "The recipe files aren't in recipes: a clone checks them out for you."
fi
if [ "$(s rev-list --count refs/heads/main)" != 3 ]; then
  fail "shared.git has changed. Press Reset to start again."
fi
exit 0
