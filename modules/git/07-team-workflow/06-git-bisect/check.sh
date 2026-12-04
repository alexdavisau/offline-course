# git bisect: a bisect is still open and has named the first bad commit,
# which the check works out itself by running each commit's test.sh.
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

culprit=$(first_bad refs/heads/main)
if [ -z "$culprit" ]; then
  fail "main has changed so that test.sh never fails. Press Reset to start again."
  exit 0
fi

if ! bisecting; then
  fail "No bisect is open. Start one with git bisect start, and leave it open until Check passes."
  exit 0
fi

bad=$(g rev-parse -q --verify refs/bisect/bad) || bad=""
goods=$(g for-each-ref --format='%(refname)' 'refs/bisect/good-*')
if [ -z "$bad" ] || [ -z "$goods" ]; then
  fail "Mark one bad commit and one good one: git bisect bad, then git bisect good v1.0."
  exit 0
fi

for r in $goods; do
  if g merge-base --is-ancestor "$culprit" "$r"; then
    fail "A commit marked good actually fails test.sh. Run git bisect reset, then start again."
    exit 0
  fi
done
if ! g merge-base --is-ancestor "$culprit" "$bad"; then
  fail "A commit marked bad actually passes test.sh. Run git bisect reset, then start again."
  exit 0
fi

# shellcheck disable=SC2086
left=$(g rev-list --count "$bad" --not $goods)
if [ "$left" -gt 1 ]; then
  fail "The bisect hasn't finished yet: keep testing and marking until Git says which is the first bad commit."
fi
exit 0
