# Unstage the half-finished pancake change; its edits stay in the file.
git restore --staged pancakes.md
# Commit the soup change, which is still staged.
git commit -m "Add salt to the soup"
