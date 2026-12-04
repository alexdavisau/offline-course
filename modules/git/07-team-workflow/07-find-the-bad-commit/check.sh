# Checks one goal of the find-the-bad-commit project, named by the first
# argument. The culprit is worked out here, by running each commit's own
# test.sh, never written in as a hash.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

# first_bad REF: the oldest commit on REF's first-parent line whose own
# test.sh fails, tried in a scratch folder outside the working copy.
first_bad() {
  tmp=$(mktemp -d "${TMPDIR:-/tmp}/bisectcheck.XXXXXX") || return 1
  found=""
  for c in $(g rev-list --first-parent --reverse "$1"); do
    rm -rf "$tmp/t"
    mkdir "$tmp/t"
    g archive "$c" | tar -xf - -C "$tmp/t"
    if ! (cd "$tmp/t" && sh test.sh >/dev/null 2>&1); then
      found=$c
      break
    fi
  done
  rm -rf "$tmp"
  printf '%s\n' "$found"
}

case "$1" in
tagged)
  if ! tag_exists culprit; then
    fail "There's no tag called culprit yet."
    exit 0
  fi
  culprit=$(first_bad refs/heads/main)
  tagged=$(g rev-parse -q --verify 'refs/tags/culprit^{commit}') || tagged=""
  if [ -z "$culprit" ]; then
    fail "main has changed so that test.sh never fails. Press Reset to start again."
  elif [ "$tagged" != "$culprit" ]; then
    subject=$(g log -1 --format=%s "$tagged")
    if g merge-base --is-ancestor "$tagged" "$culprit"; then
      fail "culprit is on \"$subject\", where test.sh still passes. Delete it with git tag -d culprit, and tag the first bad commit Git named."
    else
      fail "culprit is on \"$subject\", which fails test.sh but isn't the first commit that does. Delete it with git tag -d culprit, and tag the first bad commit Git named."
    fi
  fi
  ;;
ended)
  if bisecting; then
    fail "The bisect is still open: end it with git bisect reset."
  elif [ "$(head_branch)" != main ]; then
    fail "You're not on the main branch yet: git bisect reset takes you back to it."
  fi
  ;;
unchanged)
  if [ "$(commit_count main)" != 12 ] || [ "$(g log -1 --format=%s main)" != "Credit Priya in the README" ]; then
    fail "main's history has changed: bisect only looks, it changes no commits. Press Reset to start again."
  elif [ -n "$(staged)$(unstaged)" ]; then
    fail "There are changes that aren't committed: the task needs none."
  fi
  ;;
*)
  fail "unknown goal $1"
  ;;
esac
exit 0
