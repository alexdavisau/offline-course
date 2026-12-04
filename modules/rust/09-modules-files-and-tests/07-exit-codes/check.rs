// Checks the exit-codes lesson: bill <cents> <people>. The program runs
// with several argument lists (run_raw_with, so a non-zero exit isn't a
// failure in itself) and each run's exit code, standard output and
// standard error are compared: 0 and the split for good arguments; 2 and
// the usage line on stderr for the wrong number of arguments; 1 and a
// message on stderr for a value that isn't a whole number or 0 people.
use checkkit::*;

const USAGE: &str = "usage: bill <cents> <people>";

/// Says what's wrong with one run, if anything. `out` is the one line
/// expected on standard output (None: nothing), `err` the line expected
/// on standard error (None: nothing).
fn judge(ran: &Ran, args: &[&str], code: i32, out: Option<&str>, err: Option<&str>) -> bool {
    let what = if args.is_empty() {
        "with no arguments".to_string()
    } else {
        format!("with the arguments {}", args.join(" "))
    };
    if ran.timed_out || ran.overflowed {
        fail(&format!("your program didn't end by itself {what}: is there a loop that never ends?"));
        return false;
    }
    let stdout = ran.lines();
    let stderr: Vec<String> = ran.stderr.lines().map(|l| l.trim_end().to_string()).filter(|l| !l.is_empty()).collect();
    if ran.code == Some(101) || panic_message(&ran.stderr).is_some() {
        let why = panic_message(&ran.stderr).map(|(m, _)| format!(" ({})", short(&m, 80))).unwrap_or_default();
        fail(&format!("{what}, your program panicked{why}: print a message with eprintln! and end it with std::process::exit instead"));
        return false;
    }
    if let Some(want) = err {
        if !stderr.iter().any(|l| l == want) {
            if stdout.iter().any(|l| l == want) {
                fail(&format!("{what}, `{want}` should go to standard error: print it with eprintln!, not println!"));
            } else if stderr.is_empty() {
                fail(&format!("{what}, your program should print `{want}` on standard error, with eprintln!, but printed nothing there"));
            } else {
                fail(&format!("{what}, your program should print `{want}` on standard error, but printed `{}`", short(&stderr[0], 80)));
            }
            return false;
        }
    }
    match out {
        Some(want) => {
            if !expect_lines(ran, &[want], &what) {
                return false;
            }
        }
        None => {
            if let Some(first) = stdout.first() {
                fail(&format!("{what}, your program should print nothing on standard output (only its message, on standard error), but printed `{}`", short(first, 80)));
                return false;
            }
        }
    }
    if err.is_none() && !stderr.is_empty() {
        fail(&format!("{what}, your program should print nothing on standard error, but printed `{}`", short(&stderr[0], 80)));
        return false;
    }
    if ran.code != Some(code) {
        let got = match ran.code {
            Some(c) => format!("exit code {c}"),
            None => "no exit code (it was stopped)".to_string(),
        };
        let hint = if code == 0 { String::new() } else { format!(": end it with std::process::exit({code})") };
        fail(&format!("{what}, your program should end with exit code {code}, but it ended with {got}{hint}"));
        return false;
    }
    true
}

fn main() {
    let lesson = Lesson::open();
    let src = lesson.source.clone();
    let cases: [(&[&str], i32, Option<&str>, Option<&str>); 8] = [
        (&["4000", "3"], 0, Some("each pays 1333, 1 left over"), None),
        (&["2500", "4"], 0, Some("each pays 625, 0 left over"), None),
        (&[], 2, None, Some(USAGE)),
        (&["4000"], 2, None, Some(USAGE)),
        (&["4000", "3", "5"], 2, None, Some(USAGE)),
        (&["lots", "3"], 1, None, Some("bill: not a whole number: lots")),
        (&["900", "three"], 1, None, Some("bill: not a whole number: three")),
        (&["4000", "0"], 1, None, Some("bill: can't split a bill between 0 people")),
    ];
    for (args, code, out, err) in cases {
        let Some(ran) = lesson.run_raw_with(&src, args) else { return };
        if !judge(&ran, args, code, out, err) {
            return;
        }
    }
}
