# git-stash: Sam is on smoky with an unfinished soup edit; main has a
# typo to fix, and the edit stops git switch main.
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

# main: a shopping commit with a typo in it.
seed_file shopping.txt "flour" "eggs" "milk" "tomatoes" "biscuits" "condensed milk" "lemmons"
seed_commit "Shop for the lemon slice"

# smoky: one commit that changes the soup...
git switch -q -c smoky
swap tomato-soup.md "1. Soften the onion." "1. Soften the onion with smoked paprika."
seed_commit "Make the soup smoky"

# ...and an unfinished edit to the soup, not committed.
swap tomato-soup.md "- 2 cups stock" "- 2 cups stock" "- 1 teaspoon smoked paprika"
