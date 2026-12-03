# Stage 1: the title and the ingredients.
echo '# Chickpea curry' >> curry.md
echo '' >> curry.md
echo '## Ingredients' >> curry.md
echo '- 1 tin of chickpeas' >> curry.md
echo '- 1 onion' >> curry.md
echo '- 2 tablespoons of curry paste' >> curry.md
# Commit stage 1.
git add curry.md
git commit -m "Add the curry title and ingredients"
# Stage 2: the method.
echo '' >> curry.md
echo '## Method' >> curry.md
echo '1. Fry the onion until soft.' >> curry.md
echo '2. Stir in the curry paste and the chickpeas.' >> curry.md
# Commit stage 2.
git add curry.md
git commit -m "Write the curry method"
# Stage 3: one more step.
echo '3. Simmer for 15 minutes and serve with rice.' >> curry.md
# Commit stage 3.
git add curry.md
git commit -m "Add simmering and serving"
# Read the story of the recipe.
git log --oneline
