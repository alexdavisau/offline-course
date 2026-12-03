# clean-history: a messy working tree. Good: curry.md (new) and a pancake
# step. Bad: a soup typo (20 cups of stock), junk files, and photos/ staged
# by mistake.
. "$MODULE_DIR/_lib/seed.sh"

# Sam's recipe book: four commits on main.
seed_repo
seed_file README.md "# Sam's recipe book" "" "Recipes worth cooking twice."
seed_commit "Start the recipe book"
seed_file pancakes.md "# Pancakes" "" "## Ingredients" "" "- 1 cup flour" "- 1 egg" "- 1 cup milk" "" "## Method" "" "1. Whisk everything together." "2. Cook spoonfuls on a hot pan."
seed_commit "Add pancakes"
seed_file tomato-soup.md "# Tomato soup" "" "## Ingredients" "" "- 6 tomatoes" "- 1 onion" "- 2 cups stock" "" "## Method" "" "1. Soften the onion." "2. Add the tomatoes and stock." "3. Simmer, then blend."
seed_commit "Add tomato soup"
seed_file shopping.txt "flour" "eggs" "milk" "tomatoes"
seed_commit "Add a shopping list"

seed_file curry.md "# Chickpea curry" "" "## Ingredients" "" "- 1 tin of chickpeas" "- 1 tin of tomatoes" "- 2 tbsp curry paste" "" "## Method" "" "1. Fry the paste." "2. Add the rest and simmer."
seed_file pancakes.md "# Pancakes" "" "## Ingredients" "" "- 1 cup flour" "- 1 egg" "- 1 cup milk" "" "## Method" "" "1. Whisk everything together." "2. Cook spoonfuls on a hot pan." "3. Serve with lemon and sugar."
seed_file tomato-soup.md "# Tomato soup" "" "## Ingredients" "" "- 6 tomatoes" "- 1 onion" "- 20 cups stock" "" "## Method" "" "1. Soften the onion." "2. Add the tomatoes and stock." "3. Simmer, then blend."
seed_file notes.tmp "buy more lemons?" "try oat milk in the pancakes"
seed_file .DS_Store "(folder view settings)"
seed_file photos/pancakes.jpg "(a big photo of pancakes)"
seed_file photos/soup.jpg "(a big photo of soup)"
git add photos
