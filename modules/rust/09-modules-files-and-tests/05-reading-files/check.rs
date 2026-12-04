// Checks the reading-files lesson: main reads the file at `path` with
// std::fs::read_to_string and prints "<path> has N notes" (N from the given
// count_notes), or "can't read <path>: <error>" with the error shown by {}.
// `path` is set by set_let to notes.txt (in the working copy), to a file
// the check writes with other notes, and to a file that doesn't exist, so
// typed-in output fails. The error's own text differs between systems, so
// only the part the program writes is compared.
use checkkit::*;

const KEEP_PATH: &str = "keep the line `let path = \"notes.txt\";` as the starting file has it: the check changes it to read other files";

/// `p` as a Rust string literal.
fn literal(p: &std::path::Path) -> String {
    format!("{:?}", p.to_string_lossy())
}

fn main() {
    let lesson = Lesson::open();
    let src = lesson.source.clone();
    if !has_code(&src, "read_to_string") {
        fail("read the file with std::fs::read_to_string(path), then match on what it gives");
        return;
    }

    // notes.txt, as the working copy has it.
    let Some(variant) = set_let(&src, "path", "\"notes.txt\"") else {
        fail(KEEP_PATH);
        return;
    };
    let Some(ran) = lesson.run(&variant) else { return };
    if !expect_lines(&ran, &["notes.txt has 4 notes"], "with path = \"notes.txt\"") {
        return;
    }

    // Another file, with other notes.
    let Some(other) = lesson.scratch_file("other-notes.txt", "pack the tent\n\n  \nfind the torch\n") else { return };
    let shown = other.to_string_lossy().into_owned();
    let Some(variant) = set_let(&src, "path", &literal(&other)) else {
        fail(KEEP_PATH);
        return;
    };
    let Some(ran) = lesson.run(&variant) else { return };
    let want = format!("{shown} has 2 notes");
    if !expect_lines(&ran, &[want.as_str()], "when path names another file, with two notes") {
        return;
    }

    // A file that isn't there.
    let Some(dir) = lesson.scratch_dir() else { return };
    let missing = dir.join("no-such-notes.txt");
    let _ = std::fs::remove_file(&missing);
    let shown = missing.to_string_lossy().into_owned();
    let Some(variant) = set_let(&src, "path", &literal(&missing)) else {
        fail(KEEP_PATH);
        return;
    };
    let Some(ran) = lesson.run(&variant) else { return };
    let lines = ran.lines();
    // Lines are compared with their end trimmed, so the start is too; the
    // scratch path is shown as <path> in messages, as it can be long.
    let head = format!("can't read {shown}:");
    let what = "when path names a file that doesn't exist";
    match lines.as_slice() {
        [] => fail(&format!("your program printed nothing {what}: it should print `can't read <path>: ` and the error")),
        [line] => {
            let printed = short(&line.replace(&shown, "<path>"), 100);
            match line.strip_prefix(&head) {
                None => fail(&format!("{what}, your program should print `can't read <path>: ` and then the error, but printed `{printed}`")),
                Some(error) if error.trim().is_empty() => fail(&format!("{what}, your program printed `{printed}` with no error after it: show the error with {{}}")),
                Some(error) if !error.starts_with(' ') => fail(&format!("{what}, your program should print `can't read <path>: `, with a space after the colon, then the error, but printed `{printed}`")),
                Some(error) if error.trim_start().starts_with("Os {") || error.trim_start().starts_with("Custom {") || error.trim_start().starts_with("Kind(") => fail(&format!("{what}, show the error with {{}}, which gives it in words, not with {{:?}}")),
                Some(_) => {}
            }
        }
        _ => fail(&format!("your program printed {} lines {what}, but it should print one: `can't read <path>: ` and the error", lines.len())),
    }
}
