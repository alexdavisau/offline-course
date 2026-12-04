// Checks the command-line-args lesson: the program greets the name given as
// its first argument, "from" the city given as its second if there is one,
// and prints a usage line when there's no name. It runs with several
// argument lists (run_with), including none and one holding a space, so
// typed-in output fails.
use checkkit::*;

fn main() {
    let lesson = Lesson::open();
    let src = lesson.source.clone();
    if !has_code(&src, "env::args") {
        fail("get the arguments with std::env::args(), collected into a Vec<String>");
        return;
    }
    let cases: [(&[&str], &str, &str); 5] = [
        (&["Ada", "Sydney"], "Hello, Ada from Sydney!", "with the arguments Ada Sydney"),
        (&["Bo"], "Hello, Bo!", "with the one argument Bo"),
        (&[], "usage: greet <name> [city]", "with no arguments"),
        (&["Zoë", "Alice Springs"], "Hello, Zoë from Alice Springs!", "with the arguments Zoë and \"Alice Springs\""),
        (&["Kim", "Hobart"], "Hello, Kim from Hobart!", "with the arguments Kim Hobart"),
    ];
    for (args, want, what) in cases {
        let Some(ran) = lesson.run_with(&src, args) else { return };
        if !expect_lines(&ran, &[want], what) {
            return;
        }
    }
}
