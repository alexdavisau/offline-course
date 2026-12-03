# reflog-rescue: main reaches the original "Add pumpkin curry" commit again.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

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

s="Add pumpkin curry"
branch=$(head_branch)
if [ -z "$branch" ]; then
  fail "HEAD is detached: you're looking at the old commit, but main hasn't moved. Run git switch main, then move main itself."
  exit 0
fi
if [ -n "$(original "$s" refs/heads/main)" ]; then
  if [ "$branch" != main ]; then
    fail "You're on $branch. Switch back to main."
  fi
  clean_tree || fail "main has the commit again, but your files don't match it: git status shows what's left. Move main with git reset --hard so the files come back too."
elif subjects refs/heads/main | grep -qxF "$s"; then
  fail "main has a copy of $s, not the original commit. Press Reset, then move main back to the original."
else
  other=$(g for-each-ref --format='%(refname:short)' refs/heads | while read -r b; do
    [ -n "$(original "$s" "refs/heads/$b")" ] && { echo "$b"; break; }
  done)
  if [ -n "$other" ]; then
    fail "$s is on the branch $other, not on main. Get it back onto main itself."
  else
    fail "main doesn't have the $s commit back yet."
  fi
fi
exit 0
