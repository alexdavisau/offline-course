# Project: twelve commits by Sam and Priya. test.sh passes while the curry
# serves four; one innocent-looking commit by Priya changes that. The
# oldest commit passes. No tags.
. "$MODULE_DIR/_lib/seed.sh"

P="Priya Nair"
PE=priya@example.com

# curry SERVES EXTRA-INGREDIENT LAST-STEP: writes curry.md.
curry() {
  seed_file curry.md "# Curry" "" "$1" "" "## Ingredients" "" "- 1 onion" "- 2 tablespoons curry paste" "- 1 tin coconut milk" "$2" "" "## Method" "" "1. Fry the onion and paste." "$3"
}

seed_repo
seed_file README.md "# Sam's recipe book"
seed_file test.sh "# The curry test: passes while the curry serves 4." "if grep -q '^Serves 4\$' curry.md; then" "  echo 'curry: ok'" "  exit 0" "fi" "echo 'curry: it no longer serves 4'" "exit 1"
curry "Serves 4" "" "2. Add the coconut milk and simmer."
seed_commit "Start the recipe book"
seed_file pancakes.md "# Pancakes" "" "## Ingredients" "" "- 1 cup flour" "- 1 egg" "- 1 cup milk" "" "## Method" "" "1. Whisk everything together." "2. Cook spoonfuls in a hot pan."
seed_commit "Add pancakes"
curry "Serves 4" "- 1 cup rice" "2. Add the coconut milk and simmer, then serve on rice."
seed_commit_as "$P" "$PE" "Add rice to the curry"
seed_file tomato-soup.md "# Tomato soup" "" "## Ingredients" "" "- 6 tomatoes" "- 1 onion" "- 2 cups stock" "" "## Method" "" "1. Fry the onion." "2. Add the tomatoes and stock." "3. Simmer, then blend."
seed_commit "Add tomato soup"
curry "Serves 4" "- 1 cup rice" "2. Add the coconut milk and simmer for 20 minutes, then serve on rice."
seed_commit "Say how long the curry simmers"
seed_file desserts/lemon-slice.md "# Lemon slice" "" "## Ingredients" "" "- 1 packet of biscuits" "- 1 tin condensed milk" "- 2 lemons" "" "## Method" "" "1. Crush the biscuits and mix in the rest." "2. Press into a tin and chill."
seed_commit_as "$P" "$PE" "Add lemon slice"
curry "Serves 2" "- 1 cup rice" "2. Add the coconut milk. Simmer for 20 minutes, then serve on rice."
seed_commit_as "$P" "$PE" "Tidy the curry method"
seed_file shopping.txt "eggs" "milk" "lemons"
seed_commit "Add a shopping list"
curry "Serves 2" "- 1 cup rice" "2. Add the coconut milk. Simmer for 20 minutes, then serve on rice with coriander."
seed_commit_as "$P" "$PE" "Add coriander to the curry"
seed_file README.md "# Sam's recipe book" "" "Mains, soups and desserts, tried at home."
seed_commit "Describe the book in the README"
seed_file shopping.txt "eggs" "milk" "lemons" "coriander"
seed_commit_as "$P" "$PE" "Add coriander to the shopping list"
seed_file README.md "# Sam's recipe book" "" "Mains, soups and desserts, tried at home by Sam and Priya."
seed_commit "Credit Priya in the README"
