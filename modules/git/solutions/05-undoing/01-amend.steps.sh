# Add lemons to the end of the list (or use an editor: nano shopping.txt).
echo "lemons" >> shopping.txt
# Stage the change.
git add shopping.txt
# Replace the newest commit, with the right message.
git commit --amend -m "Shop for the lemon slice"
