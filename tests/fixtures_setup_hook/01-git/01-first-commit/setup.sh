# A repository with a local identity and no commits.
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
git init -q
git symbolic-ref HEAD refs/heads/main
git config user.name "Sam Learner"
git config user.email sam@example.com
