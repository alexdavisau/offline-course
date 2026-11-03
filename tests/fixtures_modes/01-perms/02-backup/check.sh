# backup.sh is new in the solution folder; its mode comes from the list.
if [ ! -f kit/backup.sh ]; then
    echo '{"fail": "there is no kit/backup.sh"}'
    exit 0
fi
perm=$(ls -l kit/backup.sh | cut -c1-10)
[ "$perm" = "-rwxr-x---" ] || echo '{"fail": "kit/backup.sh is not -rwxr-x---"}'
exit 0
