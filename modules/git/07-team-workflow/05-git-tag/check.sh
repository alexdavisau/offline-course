# git tag: an annotated tag v1.0 on the commit "Add curry"; history unchanged.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

if [ "$(commit_count main)" != 6 ]; then
  fail "main should still have its six commits. Press Reset to start again."
  exit 0
fi

if ! tag_exists v1.0; then
  other=$(g tag -l | awk 'tolower($0) == "v1.0" || $0 == "1.0" || $0 == "v1" { print; exit }')
  if [ -n "$other" ]; then
    fail "There's a tag called $other, but none called v1.0 exactly, lower-case v. Delete it with git tag -d, then tag again."
  else
    fail "There's no tag called v1.0 yet."
  fi
  exit 0
fi

target=$(g rev-parse -q --verify 'refs/tags/v1.0^{commit}') || target=""
subject=$(g log -1 --format=%s "$target")
if [ "$subject" != "Add curry" ]; then
  fail "v1.0 is on the commit \"$subject\", not \"Add curry\". Delete it with git tag -d v1.0, then tag the right commit."
fi
if [ "$(g cat-file -t refs/tags/v1.0)" != tag ]; then
  fail "v1.0 is a lightweight tag: make it an annotated one, with -a and a message. Delete this one with git tag -d v1.0 first."
fi
exit 0
