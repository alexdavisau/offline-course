// Project: parse a log line. The lesson has the brief.

// Write Level, Entry, parse_level, parse_line and summary here, above report.

// Prints one line's summary, or `skipped: ` and the line.
fn report(line: &str) {
}

fn main() {
    // The sample log. Keep these lines as they are.
    report("09:15:02 WARN nginx: upstream timed out");
    report("09:15:07 INFO cron: nightly backup started");
    report("09:16:30 ERROR db: connection refused");
    report("09:17:00 DEBUG app: cache warmed");
    report("09:18:12 INFO");
    report("09:19:45 WARN disk almost full");
}
