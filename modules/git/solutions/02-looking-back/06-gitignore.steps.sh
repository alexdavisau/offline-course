# Write .gitignore, one line per kind of junk (an editor works too).
printf 'notes.tmp\n.DS_Store\nphotos/\n' > .gitignore
# Only .gitignore should be left.
git status
# Commit the rules.
git add .gitignore
git commit -m "Ignore scratch notes, .DS_Store and photos"
