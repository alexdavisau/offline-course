# setup.sh: gives two of the scans old dates, as if they were made long ago.
# touch -t sets a file's date and time, written as YYYYMMDDhhmm.
touch -t 202512040900 'Shared Drive/Scans/delivery 0412.pdf'
touch -t 202508071030 'Shared Drive/Scans/delivery 0807.pdf'
echo "setup done: old dates set"
