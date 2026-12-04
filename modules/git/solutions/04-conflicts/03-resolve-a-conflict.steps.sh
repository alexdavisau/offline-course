# Rewrite the soup with both changes in its last step and no markers
# (or open it in an editor: nano tomato-soup.md).
printf '%s\n' "# Tomato soup" "" "## Ingredients" "" "- 6 tomatoes" "- 1 onion" "- 2 cups stock" "- 1 red chilli" "" "## Method" "" "1. Soften the onion." "2. Add the tomatoes and stock." "3. Simmer for 30 minutes, then blend with a chilli." > tomato-soup.md
# Mark the conflict resolved.
git add tomato-soup.md
# Commit the merge.
git commit -m "Merge spicy"
