# Tracking branches: Sam's clone recipes has a branch desserts with one
# commit that isn't on shared.git yet. Sam stays on main.
. "$MODULE_DIR/_lib/seed.sh"

# The history Sam started with, made in a throwaway repository and pushed
# to the bare repository shared.git; the throwaway is then removed.
seed_repo .seed
cd .seed
seed_file README.md "# Sam's recipe book"
seed_commit "Start the recipe book"
seed_file pancakes.md "# Pancakes" "" "## Ingredients" "" "- 1 cup flour" "- 1 egg" "- 1 cup milk" "" "## Method" "" "1. Whisk everything together." "2. Cook spoonfuls in a hot pan."
seed_commit "Add pancakes"
seed_file tomato-soup.md "# Tomato soup" "" "## Ingredients" "" "- 6 tomatoes" "- 1 onion" "- 2 cups stock" "" "## Method" "" "1. Fry the onion." "2. Add the tomatoes and stock." "3. Simmer, then blend."
seed_commit "Add tomato soup"
cd ..
git init -q --bare shared.git
git -C shared.git symbolic-ref HEAD refs/heads/main
git -C .seed push -q ../shared.git main
rm -rf .seed

# Sam's clone, by relative path, as the learner would make it.
git clone -q shared.git recipes
seed_config recipes

cd recipes
git switch -q -c desserts
seed_file desserts/lemon-slice.md "# Lemon slice" "" "## Ingredients" "" "- 1 packet of biscuits" "- 1 tin condensed milk" "- 2 lemons" "" "## Method" "" "1. Crush the biscuits and mix in the rest." "2. Press into a tin and chill."
seed_commit "Add lemon slice"
git switch -q main
