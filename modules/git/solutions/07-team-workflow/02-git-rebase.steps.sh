# See the fork.
git log --oneline --graph --all
# Go to the branch you want to move.
git switch desserts
# Replay its commits onto the tip of main.
git rebase main
# One straight line now.
git log --oneline --graph --all
