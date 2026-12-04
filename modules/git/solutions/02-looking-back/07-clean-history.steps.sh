# Look at what's staged and what's changed.
git status
git diff --staged
git diff
# Unstage the photos, which Sam staged by mistake.
git restore --staged photos
# Throw away the soup typo.
git restore tomato-soup.md
# Ignore the junk (an editor works too).
printf 'notes.tmp\n.DS_Store\nphotos/\n' > .gitignore
# Commit the rules, then the good changes.
git add .gitignore
git commit -m "Ignore scratch notes, .DS_Store and photos"
git add curry.md pancakes.md
git commit -m "Add a curry and a pancake serving step"
