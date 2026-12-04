# two-way-edit: one goal, named by the first argument. The content goals
# read pancakes.md in the working tree; the others read the history.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

f=pancakes.md

# markers TEXT: whether TEXT has a conflict marker line.
markers() {
  printf '%s\n' "$1" | grep -Eq '^(<<<<<<<|=======|>>>>>>>|\|\|\|\|\|\|\|)'
}

# merged_ok: main's newest commit merges winter into the old main.
merged_ok() {
  winter=$(g rev-parse -q --verify refs/heads/winter) || return 1
  [ "$(parents HEAD)" = 2 ] &&
    [ "$(g rev-parse HEAD^2)" = "$winter" ] &&
    [ "$(g log -1 --format=%s HEAD^1)" = "Wait for bubbles before flipping" ]
}

text=$(cat "$f" 2>/dev/null || true)
if [ -z "$text" ]; then
  fail "$f is missing or empty. Press Reset to start again."
  exit 0
fi

case "$1" in
merged)
  if ! branch_exists winter; then
    fail "The winter branch has gone. Press Reset to start again."
  elif [ "$(head_branch)" != main ]; then
    fail "You're not on main. Merge winter into main, while you're on main."
  elif merging; then
    fail "The merge is still in progress: settle the conflicts, stage the file and commit."
  elif ! merged_ok; then
    fail "main's newest commit isn't a merge of winter yet."
  fi
  ;;
markers)
  if ! merging && ! merged_ok; then
    fail "Merge winter into main first: the markers appear once the merge starts."
  elif markers "$text"; then
    fail "$f still has conflict markers: look through the whole file."
  elif merged_ok && markers "$(file_at HEAD "$f")"; then
    fail "The merge commit's $f has conflict markers in it. Press Reset, and remove them before you commit."
  fi
  ;;
milk)
  milk=$(printf '%s\n' "$text" | grep -i 'milk' || true)
  n=$(printf '%s' "$milk" | grep -c '' || true)
  if [ "$n" = 0 ]; then
    fail "The milk line has gone from the ingredients."
  elif [ "$n" -gt 1 ]; then
    fail "$n lines mention milk: keep one, a cup of buttermilk, warmed."
  else
    printf '%s\n' "$milk" | grep -qi 'buttermilk' ||
      fail "The milk line is missing main's change: buttermilk."
    printf '%s\n' "$milk" | grep -qi 'warm' ||
      fail "The milk line is missing winter's change: warmed."
  fi
  for line in "- 1 cup flour" "- 1 egg"; do
    printf '%s\n' "$text" | grep -qxF -- "$line" ||
      fail "The line \"$line\" is missing from the ingredients. Keep the rest of the recipe as it is."
  done
  ;;
method)
  printf '%s\n' "$text" | grep -qi 'bubbles' ||
    fail "The method is missing main's change: wait for the bubbles."
  printf '%s\n' "$text" | grep -qi 'stewed apple' ||
    fail "The method is missing winter's change: serve with stewed apple."
  printf '%s\n' "$text" | grep -qxF "1. Whisk everything together." ||
    fail "The first step, 1. Whisk everything together., is missing. Keep the rest of the recipe as it is."
  ;;
committed)
  if merging || ! merged_ok; then
    fail "There's no merge commit yet: finish the merge with a commit."
  elif ! clean_tree; then
    fail "Some changes aren't committed: git status shows what's left."
  fi
  ;;
*)
  fail "unknown goal $1"
  ;;
esac
exit 0
