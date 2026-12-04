# Work inside Sam's clone.
cd recipes
# desserts has no upstream yet.
git branch -vv
# Send desserts to shared.git and make it track origin/desserts.
git push -u origin desserts
# Now it shows [origin/desserts].
git branch -vv
