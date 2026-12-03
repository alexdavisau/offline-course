export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
n=$(git rev-list --count HEAD 2>/dev/null || echo 0)
[ "$n" = 2 ] || { echo '{"fail": "there should be two commits"}'; exit 0; }
git diff --name-only HEAD~1 HEAD | grep -qx notes.txt || echo '{"fail": "the second commit should add notes.txt"}'
