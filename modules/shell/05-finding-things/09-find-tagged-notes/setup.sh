# setup.sh: sets the scans' dates: two old, as if made long ago, the rest today.
# touch -t sets a file's date and time, written as YYYYMMDDhhmm; plain touch sets it to now.
touch -t 202512040900 'Shared Drive/Scans/delivery 0412.pdf'
touch -t 202508071030 'Shared Drive/Scans/delivery 0807.pdf'
touch 'Shared Drive/Scans/delivery 1101.pdf' 'Shared Drive/Scans/delivery 1102.pdf'
echo "setup done: scan dates set"
