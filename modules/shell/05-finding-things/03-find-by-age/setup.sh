# setup.sh: sets the scans' dates: three old, as if made long ago, the rest today.
# touch -t sets a file's date and time, written as YYYYMMDDhhmm; plain touch sets it to now.
touch -t 202003140900 'scans/dock-0314.pdf'
touch -t 202506020830 'scans/dock-0602.pdf'
touch -t 202509111415 'scans/pod-0911.pdf'
touch 'scans/manifest-1101.pdf' 'scans/manifest-1102.pdf' 'scans/pod-1102.pdf'
echo "setup done: scan dates set"
