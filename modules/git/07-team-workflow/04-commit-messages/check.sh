# Commit messages: one new commit holding the staged salt change, whose
# message has a short subject in the imperative, a blank line, then a body.
. "$MODULE_DIR/_lib/gitcheck.sh"
need_repo

n=$(commit_count)
if [ "$n" -lt 4 ]; then
  fail "Commit the staged change to tomato-soup.md first."
  exit 0
fi
if [ "$n" -gt 4 ]; then
  fail "Make just one new commit. Press Reset to start again."
  exit 0
fi
if ! file_at HEAD tomato-soup.md | grep -q "1 teaspoon salt"; then
  fail "The new commit should hold the change to the salt in tomato-soup.md."
fi

# The message's lines: the subject is line 1, line 2 should be blank, and
# the body is everything after it.
msg=$(g log -1 --format=%B)
subject=$(printf '%s\n' "$msg" | sed -n 1p)
second=$(printf '%s\n' "$msg" | sed -n 2p)
body=$(printf '%s\n' "$msg" | sed -n '3,$p')
# Characters, not bytes: UTF-8 continuation bytes aren't counted.
len=$(printf '%s' "$subject" | LC_ALL=C tr -d '\200-\277' | wc -c | tr -d ' ')

if [ "$len" -gt 50 ]; then
  fail "The subject line is $len characters long: keep it to 50 or fewer."
fi
case $subject in
*.) fail "End the subject line without a full stop." ;;
esac
case $subject in
[A-Z]*) ;;
*) fail "Start the subject line with a capital letter." ;;
esac

# The first word, lower case, to spot "Added" or "Adding" instead of "Add".
first=$(printf '%s' "$subject" | awk '{print tolower($1)}')
case $first in
bed | bleed | breed | embed | exceed | feed | heed | need | proceed | seed | shed | shred | speed | succeed | bring | cling | fling | ping | ring | sing | sling | spring | sting | string | swing | wring) ;;
*ed | *ing) fail "Write the subject as a command, the way you'd finish \"This commit will…\": Add, not Added or Adding." ;;
esac

if [ -n "$second" ]; then
  fail "Leave a blank line between the subject and the body."
elif [ -z "$(printf '%s' "$body" | tr -d ' \n')" ]; then
  fail "Add a body under the subject, saying why you made the change."
fi
exit 0
