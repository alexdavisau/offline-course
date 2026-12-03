# See both sides.
git log --oneline main
git log --oneline soup-ideas
# Merge soup-ideas into main, keeping Git's message.
git merge --no-edit soup-ideas
# See the two sides join.
git log --oneline --graph
