export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
n=$(git rev-list --count HEAD 2>/dev/null || echo 0)
[ "$n" = 1 ] || { echo '{"fail": "make exactly one commit"}'; exit 0; }
git cat-file -e HEAD:pancakes.md 2>/dev/null || echo '{"fail": "the commit should hold pancakes.md"}'
