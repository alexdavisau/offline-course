# See the three curry commits.
git log --oneline
# Rebase the last three. In the editor you'd change pick to fixup on the
# second and third lines; here sed makes that change for you.
GIT_SEQUENCE_EDITOR="sed -i.bak -e '2,3s/^pick/fixup/'" GIT_EDITOR=true git rebase -i HEAD~3
# One curry commit, with the finished recipe.
git log --oneline
cat curry.md
