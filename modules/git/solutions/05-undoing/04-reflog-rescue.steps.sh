# Find the lost commit: commit: Add pumpkin curry is HEAD@{1}.
git reflog
# Move main back to it, files and all.
git reset --hard "HEAD@{1}"
# The curry is back.
git log --oneline
