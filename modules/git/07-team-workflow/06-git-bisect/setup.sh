# git bisect: eight commits. test.sh passes while pancakes.md asks for
# flour; "Tidy the pancake method" quietly turns it into flower. v1.0 is
# tagged on a commit that passes.
. "$MODULE_DIR/_lib/seed.sh"

# pancakes FLOUR-LINE LAST-STEP: writes pancakes.md.
pancakes() {
  seed_file pancakes.md "# Pancakes" "" "## Ingredients" "" "$1" "- 1 egg" "- 1 cup milk" "" "## Method" "" "1. Whisk everything together." "$2"
}

seed_repo
seed_file README.md "# Sam's recipe book"
seed_file test.sh "# The pancake test: passes while pancakes.md asks for flour." "if grep -q '^- 1 cup flour\$' pancakes.md; then" "  echo 'pancakes: ok'" "  exit 0" "fi" "echo 'pancakes: the flour has gone'" "exit 1"
pancakes "- 1 cup flour" "2. Cook spoonfuls in a hot pan."
seed_commit "Start the recipe book"
seed_file tomato-soup.md "# Tomato soup" "" "## Ingredients" "" "- 6 tomatoes" "- 1 onion" "- 2 cups stock" "" "## Method" "" "1. Fry the onion." "2. Add the tomatoes and stock." "3. Simmer, then blend."
seed_commit "Add tomato soup"
git tag v1.0
seed_file curry.md "# Curry" "" "## Ingredients" "" "- 1 onion" "- 2 tablespoons curry paste" "- 1 tin coconut milk" "" "## Method" "" "1. Fry the onion and paste." "2. Add the coconut milk and simmer."
seed_commit "Add curry"
pancakes "- 1 cup flour" "2. Cook spoonfuls in a hot, buttered pan."
seed_commit "Butter the pancake pan"
pancakes "- 1 cup flower" "2. Cook spoonfuls in a hot, buttered pan, and flip once."
seed_commit "Tidy the pancake method"
seed_file desserts/lemon-slice.md "# Lemon slice" "" "## Ingredients" "" "- 1 packet of biscuits" "- 1 tin condensed milk" "- 2 lemons" "" "## Method" "" "1. Crush the biscuits and mix in the rest." "2. Press into a tin and chill."
seed_commit "Add lemon slice"
seed_file shopping.txt "eggs" "milk" "lemons"
seed_commit "Add a shopping list"
seed_file README.md "# Sam's recipe book" "" "Mains, soups and desserts, tried at home."
seed_commit "Describe the book in the README"
