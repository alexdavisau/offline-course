# Interactive rebase: the curry went in as three small commits (the
# recipe, a typo fix, a forgotten ingredient), to be folded into one.
. "$MODULE_DIR/_lib/seed.sh"

seed_repo
seed_file README.md "# Sam's recipe book"
seed_commit "Start the recipe book"
seed_file pancakes.md "# Pancakes" "" "## Ingredients" "" "- 1 cup flour" "- 1 egg" "- 1 cup milk" "" "## Method" "" "1. Whisk everything together." "2. Cook spoonfuls in a hot pan."
seed_commit "Add pancakes"
seed_file tomato-soup.md "# Tomato soup" "" "## Ingredients" "" "- 6 tomatoes" "- 1 onion" "- 2 cups stock" "" "## Method" "" "1. Fry the onion." "2. Add the tomatoes and stock." "3. Simmer, then blend."
seed_commit "Add tomato soup"

seed_file curry.md "# Curry" "" "## Ingrediants" "" "- 1 onion" "- 2 tablespoons curry paste" "- 1 tin coconut milk" "" "## Method" "" "1. Fry the onion and paste." "2. Add the coconut milk and simmer."
seed_commit "Add curry"
seed_file curry.md "# Curry" "" "## Ingredients" "" "- 1 onion" "- 2 tablespoons curry paste" "- 1 tin coconut milk" "" "## Method" "" "1. Fry the onion and paste." "2. Add the coconut milk and simmer."
seed_commit "Fix typo in curry"
seed_file curry.md "# Curry" "" "## Ingredients" "" "- 1 onion" "- 2 tablespoons curry paste" "- 1 tin coconut milk" "- 1 cup rice" "" "## Method" "" "1. Fry the onion and paste." "2. Add the coconut milk and simmer." "3. Serve on the rice."
seed_commit "Add rice to curry"
