# Put the unfinished soup work aside.
git stash
# Now main can be checked out.
git switch main
# Fix the typo (or use an editor: nano shopping.txt).
printf '%s\n' flour eggs milk tomatoes biscuits "condensed milk" lemons > shopping.txt
# Commit the fix on main.
git add shopping.txt
git commit -m "Fix lemons in the shopping list"
# Back to smoky.
git switch smoky
# Bring the soup work back and empty the stash.
git stash pop
