# Commit messages: a change to the tomato soup (less salt) is staged and
# waiting for a good commit message.
. "$MODULE_DIR/_lib/seed.sh"

seed_repo
seed_file README.md "# Sam's recipe book"
seed_commit "Start the recipe book"
seed_file pancakes.md "# Pancakes" "" "## Ingredients" "" "- 1 cup flour" "- 1 egg" "- 1 cup milk" "" "## Method" "" "1. Whisk everything together." "2. Cook spoonfuls in a hot pan."
seed_commit "Add pancakes"
seed_file tomato-soup.md "# Tomato soup" "" "## Ingredients" "" "- 6 tomatoes" "- 1 onion" "- 2 cups stock" "- 2 teaspoons salt" "" "## Method" "" "1. Fry the onion." "2. Add the tomatoes and stock." "3. Simmer, then blend."
seed_commit "Add tomato soup"

# The change, staged but not committed.
seed_file tomato-soup.md "# Tomato soup" "" "## Ingredients" "" "- 6 tomatoes" "- 1 onion" "- 2 cups stock" "- 1 teaspoon salt" "" "## Method" "" "1. Fry the onion." "2. Add the tomatoes and stock." "3. Simmer, then blend."
git add tomato-soup.md
