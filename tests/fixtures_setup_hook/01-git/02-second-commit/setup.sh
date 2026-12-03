# A repository with one commit, made on a fixed date.
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_DATE="2026-01-01T09:00:00+1100" GIT_COMMITTER_DATE="2026-01-01T09:00:00+1100"
git init -q
git symbolic-ref HEAD refs/heads/main
git config user.name "Sam Learner"
git config user.email sam@example.com
printf '# Recipes\n' > README.md
git add README.md
git commit -q -m "Start the recipe book"
