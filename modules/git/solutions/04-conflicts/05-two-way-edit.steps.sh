# Merge winter into main: Git stops with two conflicts in pancakes.md.
git merge winter || true
# Settle both (or open it in an editor: nano pancakes.md).
printf '%s\n' "# Pancakes" "" "## Ingredients" "" "- 1 cup flour" "- 1 egg" "- 1 cup buttermilk, warmed" "" "## Method" "" "1. Whisk everything together." "2. Cook spoonfuls on a hot pan until bubbles appear, then serve with stewed apple." > pancakes.md
# Mark the conflicts resolved.
git add pancakes.md
# Commit the merge.
git commit -m "Merge winter"
