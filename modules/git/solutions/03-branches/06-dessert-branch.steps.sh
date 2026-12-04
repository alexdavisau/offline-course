# Start the desserts branch.
git switch -c desserts
# Write the recipe (an editor works too).
mkdir desserts
printf '# Lemon slice\n\n## Ingredients\n\n- 1 packet of biscuits\n- 1 tin of condensed milk\n- 2 lemons\n\n## Method\n\n1. Crush the biscuits.\n2. Mix in the rest and chill.\n' > desserts/lemon-slice.md
# Add the Desserts section to the README.
printf '\n## Desserts\n\n- Lemon slice\n' >> README.md
# Commit the desserts work on desserts.
git add desserts README.md
git commit -m "Add a desserts section with lemon slice"
# Meanwhile, on main: lemons for the shopping list.
git switch main
printf 'lemons\n' >> shopping.txt
git add shopping.txt
git commit -m "Add lemons to the shopping list"
# Merge desserts into main, keeping Git's message.
git merge --no-edit desserts
