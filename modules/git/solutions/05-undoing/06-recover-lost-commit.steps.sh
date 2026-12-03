# Put the unfinished README edit somewhere safe.
git stash
# Find the newer lost commit: after the stash it's HEAD@{2}.
git reflog
# Move main back to it, files and all.
git reset --hard "HEAD@{2}"
# Bring the README edit back.
git stash pop
