# setup.sh: gives three of the scans old dates, as if they were made long ago.
# touch -t sets a file's date and time, written as YYYYMMDDhhmm.
touch -t 202003140900 'scans/dock-0314.pdf'
touch -t 202506020830 'scans/dock-0602.pdf'
touch -t 202509111415 'scans/pod-0911.pdf'
echo "setup done: old dates set"
