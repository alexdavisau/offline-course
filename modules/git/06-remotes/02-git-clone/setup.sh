# Sam's recipe book as a bare repository, shared.git, for the learner to
# clone. The history is made in a throwaway repository, pushed to
# shared.git, and the throwaway is removed.
. "$MODULE_DIR/_lib/seed.sh"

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
