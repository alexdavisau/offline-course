# Find the commit to undo: Season the soup is the second newest.
git log --oneline
# Undo it with a new commit (HEAD~1 is the one before the newest).
git revert --no-edit HEAD~1
# The salt has gone; the curry is still there.
cat tomato-soup.md
