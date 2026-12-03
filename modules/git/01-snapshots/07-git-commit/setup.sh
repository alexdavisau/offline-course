# git-commit: one commit (the README), and a finished pancakes.md, untracked.
. "$MODULE_DIR/_lib/seed.sh"
seed_repo
seed_file README.md "# Sam's recipe book"
seed_commit "Start the recipe book" README.md
seed_file pancakes.md "# Pancakes" "" "## Ingredients" "- 1 cup flour" "- 1 egg" "- 1 cup milk" "" "## Method" "1. Whisk everything together." "2. Cook spoonfuls in a hot pan."
