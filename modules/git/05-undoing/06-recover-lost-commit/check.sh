# recover-lost-commit: one goal, named by the first argument.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

wip="Still to try: laksa, dumplings."
curry="Add pumpkin curry"
shop="Add curry to the shopping list"

# lost SUBJECT: the original commit with that subject, from the oldest
# "commit: SUBJECT" entry in HEAD's reflog (empty when there's none).
lost() {
  g log -g --format='%H %gs' HEAD | awk -v s="commit: $1" '{ h = $1; $1 = ""; sub(/^ /, ""); if ($0 == s) last = h } END { print last }'
}

# original SUBJECT REF: prints the lost original's hash when REF's history
# reaches it.
original() {
  o=$(lost "$1")
  [ -n "$o" ] && g merge-base --is-ancestor "$o" "$2" && echo "$o"
  return 0
}

branch=$(head_branch)
case "$1" in
back)
  if [ -z "$branch" ]; then
    fail "HEAD is detached: you're looking at the old commits, but main hasn't moved. Run git switch main, then move main itself."
  elif [ "$branch" != main ]; then
    fail "You're on $branch. Get the commits back onto main itself."
  else
    for s in "$curry" "$shop"; do
      if [ -n "$(original "$s" refs/heads/main)" ]; then
        :
      elif subjects refs/heads/main | grep -qxF "$s"; then
        fail "main has a copy of $s, not the original commit from the reflog. Press Reset to start again."
      else
        fail "main doesn't have $s back yet."
      fi
    done
  fi
  ;;
tip)
  tip=$(original "$shop" refs/heads/main)
  if [ -z "$tip" ] || [ "$(g rev-parse refs/heads/main)" != "$tip" ]; then
    if [ -n "$tip" ]; then
      fail "main has commits on top of $shop: it should end there, as it did before the accident."
    else
      fail "main should end at the original $shop commit."
    fi
  else
    other=$(g status --porcelain | grep -v ' README.md$' | head -n 1)
    [ -z "$other" ] || fail "Something besides README.md is changed, staged or new: git status shows it."
  fi
  ;;
readme)
  if file_at HEAD README.md | grep -qxF "$wip"; then
    fail "The README edit has been committed: it isn't ready, so leave it uncommitted. Press Reset to start again."
  elif ! grep -qxF "$wip" README.md 2>/dev/null; then
    if [ -n "$(g stash list | head -n 1)" ]; then
      fail "The README edit is still in the stash: bring it back."
    else
      fail "The README edit has gone: a hard reset throws away uncommitted work. Press Reset, and put it somewhere safe first."
    fi
  fi
  ;;
stash)
  [ -z "$(g stash list | head -n 1)" ] ||
    fail "The stash still holds an entry: git stash list shows it."
  ;;
*)
  fail "unknown goal $1"
  ;;
esac
exit 0
