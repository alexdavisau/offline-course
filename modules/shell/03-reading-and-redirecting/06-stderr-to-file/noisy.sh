# noisy.sh: a stand-in for the nightly backup job. Its status lines go to
# standard output and its warnings to standard error.
echo "backup: started"
echo "warning: depot share is slow to answer" >&2
echo "backup: 412 files copied"
echo "warning: 2 files skipped (in use)" >&2
echo "backup: finished"
