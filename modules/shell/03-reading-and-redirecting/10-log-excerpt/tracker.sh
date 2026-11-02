# tracker.sh: replays last night's run of the parcel tracker, from 22:00 on
# 2 November. Progress goes to standard output (INFO lines); problems go to
# standard error (ERROR lines). It prints the same lines every time.
awk 'BEGIN {
    split("SYD MEL BNE PER ADL", depot, " ")
    split("scanner did not answer|label unreadable|route lookup failed|parcel weight missing|depot feed dropped", why, "|")
    for (i = 0; i < 157; i++) {
        m = 22 * 60 + 3 * i
        day = 2
        if (m >= 1440) { m -= 1440; day = 3 }
        t = sprintf("2026-11-%02dT%02d:%02d:00+11:00", day, int(m / 60), m % 60)
        if ((7 * i) % 157 < 37)
            print t " ERROR tracker: parcel LF-" (40100 + i) " " why[i % 5 + 1] | "cat 1>&2"
        else
            print t " INFO tracker: parcel LF-" (40100 + i) " scanned at " depot[i % 5 + 1]
    }
}'
