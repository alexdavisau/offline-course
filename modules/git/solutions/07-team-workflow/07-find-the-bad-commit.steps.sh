# Start a bisect: now is bad, and the oldest commit (eleven back) was good.
# You could use its hash from git log --oneline instead of HEAD~11.
git bisect start
git bisect bad
git bisect good HEAD~11
# Let Git run test.sh on each commit it picks.
git bisect run sh test.sh
# Tag the commit Git named. bisect/bad is that same commit, so you can use
# it in place of the hash Git printed.
git tag culprit bisect/bad
# End the bisect and go back to main.
git bisect reset
