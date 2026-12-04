# merge-abort: the merge of oat-milk was stopped; main is as it was before it.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

if merging; then
  fail "The merge is still in progress: git status says so. Stop it, rather than fixing the file."
  exit 0
fi
if [ "$(head_branch)" != main ]; then
  fail "You're not on main any more. Press Reset to start again from the conflict."
  exit 0
fi
if [ "$(parents HEAD)" = 2 ]; then
  fail "main has a new merge commit: the merge was finished, not stopped. Press Reset, and stop it instead."
elif [ "$(g log -1 --format=%s HEAD)" != "Use buttermilk in pancakes" ] || [ "$(commit_count)" != 6 ]; then
  fail "main isn't where it was before the merge, at Use buttermilk in pancakes. Press Reset to start again."
elif ! clean_tree; then
  fail "There are changes left in the working tree or staging area: git status shows them."
fi
exit 0
