# git-commit: a new commit after the README one, holding pancakes.md, with
# nothing of pancakes.md left uncommitted. Any message passes.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo "There's no Git repository here any more. Press Reset to start again."

if [ "$(commit_count)" -lt 2 ]; then
    if staged | grep -qx 'pancakes.md'; then
        fail "pancakes.md is staged, but there's no new commit yet."
    else
        fail "There's no new commit yet, and pancakes.md isn't staged."
    fi
    exit 0
fi
if ! in_commit HEAD pancakes.md; then
    fail "There's a new commit, but it doesn't hold pancakes.md. Stage pancakes.md, then commit again."
    exit 0
fi
if staged | grep -qx 'pancakes.md' || unstaged | grep -qx 'pancakes.md'; then
    fail "pancakes.md has changes that aren't in the commit yet. Stage it and commit again."
fi
exit 0
