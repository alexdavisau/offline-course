# Project: Sam has one commit not yet pushed, and Priya has pushed one
# since Sam cloned, so the two have gone separate ways.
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

# Priya, in a throwaway clone of her own, commits a curry
# recipe and pushes it to shared.git.
git clone -q shared.git .priya
seed_config .priya "Priya Nair" priya@example.com
cd .priya
seed_file curry.md "# Curry" "" "## Ingredients" "" "- 1 onion" "- 2 tablespoons curry paste" "- 1 tin coconut milk" "" "## Method" "" "1. Fry the onion and paste." "2. Add the coconut milk and simmer."
seed_commit_as "Priya Nair" priya@example.com "Add curry"
git push -q origin main
cd ..
rm -rf .priya

# Sam's own commit, made in his clone without fetching first.
cd recipes
seed_file pancakes.md "# Pancakes" "" "## Ingredients" "" "- 1 cup flour" "- 1 egg" "- 1 cup milk" "" "## Method" "" "1. Whisk everything together." "2. Cook spoonfuls in a hot pan." "3. Serve with lemon and sugar."
seed_commit "Serve pancakes with lemon" pancakes.md
