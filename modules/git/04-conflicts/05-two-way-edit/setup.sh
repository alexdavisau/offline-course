# two-way-edit: winter and main both changed the pancakes' milk line and
# cooking step; winter also adds a curry. The learner is on main.
. "$MODULE_DIR/_lib/seed.sh"

# swap FILE OLD NEW...: replaces the line OLD with the NEW lines.
swap() {
  f=$1 old=$2
  shift 2
  O=$old N=$(printf '%s\n' "$@") awk '$0 == ENVIRON["O"] { print ENVIRON["N"]; next } { print }' "$f" > "$f.new"
  mv "$f.new" "$f"
}

# Sam's recipe book: five commits on main.
seed_repo
seed_file README.md "# Sam's recipe book" "" "Recipes worth cooking twice."
seed_commit "Start the recipe book"
seed_file pancakes.md "# Pancakes" "" "## Ingredients" "" "- 1 cup flour" "- 1 egg" "- 1 cup milk" "" "## Method" "" "1. Whisk everything together." "2. Cook spoonfuls on a hot pan."
seed_commit "Add pancakes"
seed_file tomato-soup.md "# Tomato soup" "" "## Ingredients" "" "- 6 tomatoes" "- 1 onion" "- 2 cups stock" "" "## Method" "" "1. Soften the onion." "2. Add the tomatoes and stock." "3. Simmer, then blend."
seed_commit "Add tomato soup"
seed_file shopping.txt "flour" "eggs" "milk" "tomatoes"
seed_commit "Add a shopping list"
seed_file desserts/lemon-slice.md "# Lemon slice" "" "## Ingredients" "" "- 250 g plain biscuits" "- 1 tin condensed milk" "- 2 lemons" "" "## Method" "" "1. Crush the biscuits and stir in the rest." "2. Press into a tin and chill overnight."
seed_commit "Add lemon slice"

# Merges show the plain two-part markers, whatever the learner's own Git prefers.
git config merge.conflictStyle merge

# winter: warm milk, stewed apple, and a new curry.
git switch -q -c winter
swap pancakes.md "- 1 cup milk" "- 1 cup milk, warmed"
seed_commit "Warm the milk for pancakes"
swap pancakes.md "2. Cook spoonfuls on a hot pan." "2. Cook spoonfuls on a hot pan, then serve with stewed apple."
seed_commit "Serve pancakes with stewed apple"
seed_file curry.md "# Pumpkin curry" "" "## Ingredients" "" "- 500 g pumpkin" "- 1 tin coconut milk" "- 2 tablespoons curry paste" "" "## Method" "" "1. Fry the curry paste." "2. Add the pumpkin and coconut milk." "3. Simmer until the pumpkin is soft."
seed_commit "Add pumpkin curry" curry.md

# main: the same two lines, changed other ways.
git switch -q main
swap pancakes.md "- 1 cup milk" "- 1 cup buttermilk"
seed_commit "Use buttermilk in pancakes"
swap pancakes.md "2. Cook spoonfuls on a hot pan." "2. Cook spoonfuls on a hot pan until bubbles appear."
seed_commit "Wait for bubbles before flipping"
