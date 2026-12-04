# Work inside Sam's clone.
cd recipes
# Download Priya's commit; your main doesn't change yet.
git fetch
# Merge her work into yours, keeping Git's own merge message.
git merge --no-edit origin/main
# Send both commits, and the merge, to shared.git.
git push
