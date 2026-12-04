# git-log: a recipe book with five commits.
. "$MODULE_DIR/_lib/seed.sh"
seed_repo
seed_file README.md "# Sam's recipe book"
seed_commit "Start the recipe book" README.md
seed_file pancakes.md "# Pancakes" "" "## Ingredients" "- 1 cup flour" "- 1 egg" "- 1 cup milk" "" "## Method" "1. Whisk everything together." "2. Cook spoonfuls in a hot pan."
seed_commit "Add a pancake recipe" pancakes.md
seed_file tomato-soup.md "# Tomato soup" "" "## Ingredients" "- 2 tins of tomatoes" "- 1 onion" "" "## Method" "1. Fry the onion." "2. Add the tomatoes and simmer for 20 minutes."
seed_commit "Add tomato soup" tomato-soup.md
seed_file shopping.txt "flour" "eggs" "milk" "tomatoes"
seed_commit "Start a shopping list" shopping.txt
seed_file pancakes.md "# Pancakes" "" "## Ingredients" "- 1 cup flour" "- 1 egg" "- 1 cup milk" "- maple syrup" "" "## Method" "1. Whisk everything together." "2. Cook spoonfuls in a hot pan." "3. Serve with maple syrup."
seed_commit "Serve pancakes with maple syrup" pancakes.md
