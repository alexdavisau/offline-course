// Checks the temperature-table project, one goal per run (the goal's name
// is the check's first argument): the title line, each row worked out from
// its reading, Fahrenheit worked out with a fraction, one decimal place.
use checkkit::*;

const TITLE: &str = "Temperature table";
const READINGS: [&str; 3] = ["morning", "noon", "night"];

/// True when the line that makes `name` with `let` gives it a value with a
/// decimal point (`let morning = 12.0;`), so a copy keeps that kind of value.
fn decimal_reading(src: &str, name: &str) -> bool {
    let code = code_only(src);
    for line in code.lines() {
        let Some(at) = line.find(&format!("let {name}")) else { continue };
        let after = &line[at + 4 + name.len()..];
        if after.starts_with(|c: char| c.is_alphanumeric() || c == '_') {
            continue;
        }
        let Some((_, value)) = after.split_once('=') else { continue };
        let value = value.split(';').next().unwrap_or("");
        return value.contains('.');
    }
    false
}

/// A row `12 C = 53.6 F` as ("12", "53.6"), or None.
fn split_row(line: &str) -> Option<(String, String)> {
    let (c, rest) = line.split_once(" C = ")?;
    let f = rest.strip_suffix(" F")?;
    Some((c.trim().to_string(), f.trim().to_string()))
}

/// The three rows, after the title, as (celsius text, fahrenheit text).
/// Reports the first row that's missing or not in the row's shape.
fn rows(ran: &Ran, what: &str) -> Option<Vec<(String, String)>> {
    let lines = ran.lines();
    let mut out = Vec::new();
    for i in 0..3 {
        let Some(line) = lines.get(i + 1) else {
            let printed = match lines.len() {
                0 => "nothing".to_string(),
                1 => "1 line".to_string(),
                n => format!("{n} lines"),
            };
            fail(&format!(
                "your program printed {printed}{what}: it should print the title and three rows"
            ));
            return None;
        };
        let Some(row) = split_row(line) else {
            fail(&format!(
                "line {}{what} should be a row like `5 C = 41.0 F`, but is `{}`",
                i + 2,
                short(line, 60)
            ));
            return None;
        };
        out.push(row);
    }
    if lines.len() > 4 {
        fail(&format!(
            "your program printed {} lines{what}: it should print only the title and three rows",
            lines.len()
        ));
        return None;
    }
    Some(out)
}

fn fahrenheit(c: i32) -> f64 {
    c as f64 * 9.0 / 5.0 + 32.0
}

fn main() {
    let lesson = Lesson::open();
    let src = &lesson.source;
    let Some(ran) = lesson.run_main() else { return };
    let starting = [12, 25, 7];
    match goal().as_str() {
        "title" => {
            let lines = ran.lines();
            match lines.first() {
                Some(l) if l == TITLE => {}
                Some(l) => fail(&format!(
                    "the first line should be `{TITLE}`, but is `{}`",
                    short(l, 60)
                )),
                None => fail("your program printed nothing: start with the title line"),
            }
        }
        "rows" => {
            let Some(_) = rows(&ran, "") else { return };
            let other = [-4, 30, 0];
            let mut variant = src.clone();
            for (name, value) in READINGS.iter().zip(other) {
                let text = if decimal_reading(src, name) {
                    format!("{value}.0")
                } else {
                    value.to_string()
                };
                match set_let(&variant, name, &text) {
                    Some(v) => variant = v,
                    None => {
                        fail(&format!(
                            "keep the line that makes {name} with let at the top of main"
                        ));
                        return;
                    }
                }
            }
            let what = " with morning = -4, noon = 30 and night = 0";
            let Some(ran) = lesson.run(&variant) else { return };
            let Some(got) = rows(&ran, what) else { return };
            for (i, ((c, f), value)) in got.iter().zip(other).enumerate() {
                if c == &starting[i].to_string() {
                    fail(&format!(
                        "row {}{what} still shows `{c} C`, but {} is {value}: work each row out from its reading, don't type it in",
                        i + 1,
                        READINGS[i]
                    ));
                    return;
                }
                if c != &value.to_string() {
                    fail(&format!(
                        "row {}{what} starts `{c} C`, but it should be {}'s row, `{value} C`: one row per reading, in the order morning, noon, night, each showing its reading",
                        i + 1,
                        READINGS[i]
                    ));
                    return;
                }
                let want = fahrenheit(value);
                let right_f = f.parse::<f64>().is_ok_and(|x| (x - want).abs() < 1.0);
                if !right_f {
                    fail(&format!(
                        "row {}{what} should be `{value} C = {want:.1} F`, but is `{c} C = {f} F`: work each row out from its reading, and check the maths: Celsius times 9, divided by 5, plus 32, keeping the fraction",
                        i + 1
                    ));
                    return;
                }
            }
        }
        "fraction" => {
            let Some(got) = rows(&ran, "") else { return };
            for (i, ((c, f), value)) in got.iter().zip(starting).enumerate() {
                if c != &value.to_string() {
                    fail(&format!(
                        "row {} should be {}'s row, starting `{value} C`, but starts `{c} C`",
                        i + 1,
                        READINGS[i]
                    ));
                    return;
                }
                let want = fahrenheit(value);
                let Ok(x) = f.parse::<f64>() else {
                    fail(&format!("row {}'s Fahrenheit `{f}` isn't a number", i + 1));
                    return;
                };
                if (x - want).abs() < 0.05 {
                    continue;
                }
                let whole = value * 9 / 5 + 32;
                if x == whole as f64 {
                    fail(&format!(
                        "row {} shows {f} for {c} C, but it should be {want:.1}: whole-number maths dropped the fraction. Turn the reading into an f64 before you multiply and divide",
                        i + 1
                    ));
                } else {
                    fail(&format!(
                        "row {} shows {f} for {c} C, but it should be {want:.1}: Fahrenheit is Celsius times 9, divided by 5, plus 32",
                        i + 1
                    ));
                }
                return;
            }
        }
        "decimals" => {
            let Some(got) = rows(&ran, "") else { return };
            for (i, (_, f)) in got.iter().enumerate() {
                let places = f.split_once('.').map(|(_, d)| d.len());
                if places != Some(1) {
                    fail(&format!(
                        "row {}'s Fahrenheit is `{f}`: show it to one decimal place, such as 41.0",
                        i + 1
                    ));
                    return;
                }
            }
        }
        other => fail(&format!("the check doesn't know the goal `{other}`")),
    }
}
