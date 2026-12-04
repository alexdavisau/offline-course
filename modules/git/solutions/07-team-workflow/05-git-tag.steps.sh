# Find "Add curry" and its short hash.
git log --oneline
# Tag it, annotated, by its hash (here worked out by message for you).
git tag -a v1.0 -m "First menu to share" "$(git log --format=%h --grep='^Add curry$')"
# See the tag.
git log --oneline
git show v1.0
