# git-show: six commits. "Tidy the recipes" (the fifth) dropped the smoked
# paprika line from tomato-soup.md by accident; a sixth commit came after.
. "$MODULE_DIR/_lib/seed.sh"

seed_repo
seed_file README.md "# Sam's recipe book" "" "Recipes worth cooking twice."
seed_commit "Start the recipe book"
seed_file pancakes.md "# Pancakes" "" "## Ingredients" "" "- 1 cup flour" "- 1 egg" "- 1 cup milk" "" "## Method" "" "1. whisk everything together" "2. cook spoonfuls on a hot pan"
seed_commit "Add pancakes"
seed_file tomato-soup.md "# Tomato soup" "" "## Ingredients" "" "- 6 tomatoes" "- 1 onion" "- 2 cups stock" "- 1 tsp smoked paprika" "" "## Method" "" "1. soften the onion" "2. add the tomatoes and stock" "3. simmer, then blend"
seed_commit "Add tomato soup"
seed_file shopping.txt "flour" "eggs" "milk" "tomatoes"
seed_commit "Add a shopping list"
seed_file pancakes.md "# Pancakes" "" "## Ingredients" "" "- 1 cup flour" "- 1 egg" "- 1 cup milk" "" "## Method" "" "1. Whisk everything together." "2. Cook spoonfuls on a hot pan."
seed_file tomato-soup.md "# Tomato soup" "" "## Ingredients" "" "- 6 tomatoes" "- 1 onion" "- 2 cups stock" "" "## Method" "" "1. Soften the onion." "2. Add the tomatoes and stock." "3. Simmer, then blend."
seed_commit "Tidy the recipes"
seed_file shopping.txt "flour" "eggs" "milk" "tomatoes" "butter"
seed_commit "Add butter to the shopping list"
