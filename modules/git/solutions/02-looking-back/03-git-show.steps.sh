# Find the tidy-up commit; it's the one before the latest, HEAD~1.
git log --oneline
git show HEAD~1
# Put the removed line back after the stock (here by writing the whole file; an editor works too).
printf '# Tomato soup\n\n## Ingredients\n\n- 6 tomatoes\n- 1 onion\n- 2 cups stock\n- 1 tsp smoked paprika\n\n## Method\n\n1. Soften the onion.\n2. Add the tomatoes and stock.\n3. Simmer, then blend.\n' > tomato-soup.md
# Commit the fix.
git add tomato-soup.md
git commit -m "Put the paprika back in the soup"
