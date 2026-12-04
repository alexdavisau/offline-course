# gitignore: three kinds of junk Git shouldn't track: a scratch file, a
# macOS folder-settings file, and a folder of big photos.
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

seed_file notes.tmp "buy more lemons?" "try oat milk in the pancakes"
seed_file .DS_Store "(folder view settings)"
seed_file photos/pancakes.jpg "(a big photo of pancakes)"
seed_file photos/soup.jpg "(a big photo of soup)"
