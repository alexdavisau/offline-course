//! Plan 2g Task 7, example 17 (spec §3.10): the same data gives the same
//! Insights, byte for byte, whatever time zone the server runs in.
//!
//! The parent test runs this binary again, once with
//! `TZ=America/New_York` and once with `TZ=Australia/Sydney`, asking each
//! child for `child_dump` (ignored, so it runs only when asked). The child
//! loads the full fixture into a real server and prints every Insights
//! GET, as JSON and as CSV, between two markers.

#[path = "support/zips.rs"]
mod zips;

#[path = "support/insights.rs"]
mod insights;

use std::process::Command;

use axum::http::StatusCode;
use insights::*;

const BEGIN: &str = "=====INSIGHTS-DUMP-BEGIN=====";
const END: &str = "=====INSIGHTS-DUMP-END=====";

/// The dump under `tz`: the text between the markers.
fn dump_under(tz: &str) -> String {
    let exe = std::env::current_exe().unwrap();
    let out = Command::new(exe)
        .args(["--exact", "child_dump", "--ignored", "--nocapture"])
        .env("TZ", tz)
        .output()
        .unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        out.status.success(),
        "{tz}: {stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let start = stdout
        .find(BEGIN)
        .unwrap_or_else(|| panic!("{tz}: {stdout}"))
        + BEGIN.len();
    let end = stdout.find(END).unwrap_or_else(|| panic!("{tz}: {stdout}"));
    stdout[start..end].to_string()
}

#[test]
fn ex17_identical_under_two_time_zones() {
    let new_york = dump_under("America/New_York");
    let sydney = dump_under("Australia/Sydney");
    assert!(new_york.len() > 10_000, "{new_york}");
    assert_eq!(new_york, sydney);
    // Every CSV timestamp is ISO 8601 in UTC.
    let iso = regex::Regex::new(r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$").unwrap();
    let looks_like_time = regex::Regex::new(r"\d{4}-\d{2}-\d{2}T").unwrap();
    let mut times = 0;
    for block in new_york
        .split("\n#### ")
        .filter(|b| b.contains("format=csv"))
    {
        for record in block.split("\r\n") {
            for cell in record.split(',') {
                if looks_like_time.is_match(cell) {
                    assert!(iso.is_match(cell), "{cell:?} in {record:?}");
                    times += 1;
                }
            }
        }
    }
    assert!(times >= 20, "{times}");
}

/// Prints every Insights GET over the full fixture (run by the test above).
#[tokio::test]
#[ignore = "run by ex17_identical_under_two_time_zones under a chosen TZ"]
async fn child_dump() {
    let fx = full_fixture();
    let ts = TestServer::new();
    fx.load(&ts);
    let ada = ts.cookie(&user_id("ada"));
    let mut out = String::new();
    for path in insights_gets() {
        let r = ts.get(&path, &ada).await;
        assert_eq!(r.status, StatusCode::OK, "{path}");
        out.push_str(&format!("\n#### {path}\n{}\n", r.text()));
    }
    println!("{BEGIN}{out}{END}");
}
