# amend: main's newest commit was replaced, now with lemons and the right message.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

if [ "$(head_branch)" != main ]; then
  fail "You're not on main any more. Press Reset to start again."
  exit 0
fi
n=$(commit_count)
if [ "$n" -gt 6 ]; then
  fail "main has a new commit on top of the old one: --amend replaces the newest commit instead of adding one. Press Reset and try again."
  exit 0
fi
if [ "$n" -lt 6 ] || [ "$(g log -1 --format=%s HEAD^)" != "Add lemon slice" ]; then
  fail "main has lost commits it started with. Press Reset to start again."
  exit 0
fi

msg=$(g log -1 --format=%s HEAD | tr '[:upper:]' '[:lower:]' | sed 's/[.]*$//')
case "$msg" in
"shop for the lemon slice") ;;
*lemmon*) fail "The newest commit's message still says lemmon." ;;
*) fail "The newest commit's message should be: Shop for the lemon slice" ;;
esac

list=$(file_at HEAD shopping.txt)
if ! printf '%s\n' "$list" | grep -qx 'lemons'; then
  if grep -qx 'lemons' shopping.txt 2>/dev/null; then
    fail "lemons is in shopping.txt, but not in the commit: stage it with git add, then amend again."
  else
    fail "shopping.txt in the newest commit doesn't list lemons yet."
  fi
elif ! clean_tree; then
  fail "Some changes aren't committed: git status shows what's left."
fi
for item in flour eggs milk tomatoes biscuits "condensed milk"; do
  printf '%s\n' "$list" | grep -qxF "$item" || fail "shopping.txt in the newest commit has lost $item."
done
exit 0
