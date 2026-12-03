# See the test fail.
sh test.sh || true
# Start a bisect: now is bad, v1.0 was good.
git bisect start
git bisect bad
git bisect good v1.0
# Let Git run test.sh on each commit it picks.
git bisect run sh test.sh
# Leave the bisect open and press Check; afterwards, git bisect reset.
