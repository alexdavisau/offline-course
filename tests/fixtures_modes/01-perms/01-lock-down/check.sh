# report.sh runs for its owner; secrets.env is -rw------- (no solution
# files: only modes change, so the solution is a modes list alone).
[ -x kit/report.sh ] || echo '{"fail": "kit/report.sh is not executable"}'
perm=$(ls -l kit/secrets.env | cut -c1-10)
[ "$perm" = "-rw-------" ] || echo '{"fail": "kit/secrets.env is not -rw-------"}'
exit 0
