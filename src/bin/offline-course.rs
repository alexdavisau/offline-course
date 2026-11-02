//! The macOS app's main executable (`Contents/MacOS/offline-course`): starts
//! `trainer local --open` from the same folder in the background, logging to
//! `~/Library/Logs/Offline Course/trainer.log`, and exits. trainer carries
//! on, so opening the app again runs this again; the second trainer finds
//! the first on its port, opens the browser on it and exits. A start that
//! fails within a few seconds shows an alert with the reason.
//! See `trainer::platform::app_launcher` for why this is not a script.

use std::path::PathBuf;
use std::time::Duration;

use trainer::platform::app_launcher::{alert, alert_message, launch, Outcome};

const TITLE: &str = "Offline Course could not start";
const LOG_SHOWN_AS: &str = "~/Library/Logs/Offline Course/trainer.log";

fn main() {
    let trainer = match std::env::current_exe() {
        Ok(exe) => exe.with_file_name("trainer"),
        Err(e) => return alert(TITLE, &format!("cannot find the app's folder: {e}")),
    };
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let log = home.join("Library/Logs/Offline Course/trainer.log");
    match launch(&trainer, &["local", "--open"], &log, Duration::from_secs(3)) {
        Ok(Outcome::Started) => {}
        Ok(Outcome::Failed { reason }) => alert(TITLE, &alert_message(&reason, LOG_SHOWN_AS)),
        Err(e) => alert(
            TITLE,
            &alert_message(
                &format!("cannot start {}: {e}", trainer.display()),
                LOG_SHOWN_AS,
            ),
        ),
    }
}
