# Move onto the branch.
git switch soup-ideas
# Add the basil line after the stock (here by writing the whole file; an editor works too).
printf '# Tomato soup\n\n## Ingredients\n\n- 6 tomatoes\n- 1 onion\n- 2 cups stock\n- 1 handful of basil\n\n## Method\n\n1. Soften the onion.\n2. Add the tomatoes and stock.\n3. Simmer, then blend.\n' > tomato-soup.md
# Commit it on soup-ideas.
git add tomato-soup.md
git commit -m "Add basil to the soup"
# Back to main, where the soup has no basil.
git switch main
