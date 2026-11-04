# setup.sh: makes kit/drop/upload.txt writable by everyone, as a careless upload might,
# and makes sure no other file is. o+w adds write for others; o-w takes it away.
chmod o-w 'kit/README.txt' 'kit/api.env' 'kit/bin/hello'
chmod o+w 'kit/drop/upload.txt'
echo "setup done: kit/drop/upload.txt world-writable"
