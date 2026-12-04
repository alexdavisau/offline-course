// Checks the methods lesson: impl Trip with new(from, to, km) -> Self,
// route(&self) -> String ("<from> to <to>") and is_long(&self) -> bool
// (300 km or more). main's four lines must print, then hidden tests make
// other trips, by Trip::new and by their fields.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn new_fills_the_fields() {
        let trip: Trip = Trip::new("Hobart", "Launceston", 200);
        let got: (&str, &str, u32) = (trip.from.as_str(), trip.to.as_str(), trip.km);
        check_eq(got, ("Hobart", "Launceston", 200), "the fields (from, to, km) of Trip::new(\"Hobart\", \"Launceston\", 200)");
    }

    #[test]
    fn route_works() {
        for (from, to, want) in [("Hobart", "Launceston", "Hobart to Launceston"), ("Alice Springs", "Uluru", "Alice Springs to Uluru")] {
            let trip = Trip { from: String::from(from), to: String::from(to), km: 50 };
            let got: String = trip.route();
            if !check_eq(got.as_str(), want, &format!("route() of a trip from {from} to {to}")) {
                return;
            }
            check_eq(trip.from.as_str(), from, "the trip's from after route()");
        }
    }

    #[test]
    fn is_long_works() {
        for (km, want) in [(300, true), (299, false), (0, false), (1200, true)] {
            let trip = Trip { from: String::from("A"), to: String::from("B"), km: km };
            let got: bool = trip.is_long();
            if km == 300 && !got {
                fail("is_long() of a 300 km trip gives false, but 300 km or more is long: \"or more\" includes 300, so use >=");
                return;
            }
            if !check_eq(got, want, &format!("is_long() of a {km} km trip")) {
                return;
            }
            check_eq(trip.km, km, "the trip's km after is_long()");
        }
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    if !has_code(&src, "impl Trip") {
        fail("write impl Trip below the struct, with new, route and is_long inside it");
        return;
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["Sydney to Newcastle", "long: false", "Perth to Albany", "long: true"], "") {
        return;
    }
    lesson.keep_hint = "keep the struct Trip as the lesson gives it, and the first lines `fn new(from: &str, to: &str, km: u32) -> Self`, `fn route(&self) -> String` and `fn is_long(&self) -> bool`".to_string();
    lesson.test(&src, TESTS, "");
}
