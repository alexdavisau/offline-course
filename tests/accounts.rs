//! Accounts store, password policy and `trainer serve --create-admin`.
//!
//! Passwords here are generated per run; none is a literal, and no
//! assertion message prints one.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use serde_json::json;
use trainer::accounts::{password, AccountError, AccountStore, UserRole};
use trainer::progress::{Event, EventKind, ProgressStore};

const COMMON: &str = include_str!("../src/accounts/common_passwords.txt");

/// A fresh 32-character value, never on the common list.
fn generated() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

fn store(dir: &tempfile::TempDir) -> AccountStore {
    AccountStore::open(&dir.path().join("progress.db")).unwrap()
}

#[test]
fn password_policy_length_and_common_list() {
    let g = generated();
    let eleven: String = g.chars().take(11).collect();
    assert!(password::check_policy(&eleven, "sam").is_err());

    let common = COMMON
        .lines()
        .find(|l| l.chars().count() >= 12)
        .expect("the bundled list has a 12+ character entry");
    let err = password::check_policy(common, "sam").expect_err("common password rejected");
    assert!(err.contains("common"), "message names the reason");
    let upper = common.to_uppercase();
    assert!(password::check_policy(&upper, "sam").is_err());

    let twelve: String = g.chars().take(12).collect();
    assert!(!COMMON.lines().any(|l| l.eq_ignore_ascii_case(&twelve)));
    assert!(password::check_policy(&twelve, "sam").is_ok());

    // Length counts characters, not bytes: 11 two-byte characters fail.
    assert!(password::check_policy(&"é".repeat(11), "sam").is_err());

    let name = generated();
    assert!(password::check_policy(&name, &name).is_err());
    assert!(password::check_policy(&name.to_uppercase(), &name).is_err());
}

#[test]
fn argon2id_hash_round_trip_and_format() {
    let pw = generated();
    let h = password::hash(&pw);
    assert!(h.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
    assert!(password::verify(&pw, &h));
    assert!(!password::verify(&generated(), &h));
    assert!(!password::verify(&pw, "not a hash"));
    // A fresh salt every time.
    assert_ne!(h, password::hash(&pw));
}

#[test]
fn verify_unknown_user_returns_none_not_error() {
    let d = tempfile::tempdir().unwrap();
    let s = store(&d);
    assert_eq!(s.verify_password("nobody", &generated()).unwrap(), None);
}

#[test]
fn verify_user_without_password_returns_none() {
    let d = tempfile::tempdir().unwrap();
    let s = store(&d);
    s.create_user("invited", "Invited", None, &[UserRole::Learner])
        .unwrap();
    assert_eq!(s.verify_password("invited", &generated()).unwrap(), None);
    assert_eq!(s.verify_password("invited", "").unwrap(), None);
}

#[test]
fn verify_password_accepts_right_rejects_wrong_and_disabled() {
    let d = tempfile::tempdir().unwrap();
    let s = store(&d);
    let pw = generated();
    let u = s
        .create_user("sam", "Sam", Some(&pw), &[UserRole::Learner])
        .unwrap();
    assert_eq!(s.verify_password("SAM", &pw).unwrap().unwrap().id, u.id);
    assert_eq!(s.verify_password("sam", &generated()).unwrap(), None);
    s.set_disabled(&u.id, true).unwrap();
    assert_eq!(s.verify_password("sam", &pw).unwrap(), None);
    assert!(s.get(&u.id).unwrap().unwrap().disabled);
    s.set_disabled(&u.id, false).unwrap();
    let pw2 = generated();
    s.set_password(&u.id, &pw2).unwrap();
    assert_eq!(s.verify_password("sam", &pw).unwrap(), None);
    assert!(s.verify_password("sam", &pw2).unwrap().is_some());
}

#[test]
fn weak_passwords_are_refused_by_the_store() {
    let d = tempfile::tempdir().unwrap();
    let s = store(&d);
    let short: String = generated().chars().take(11).collect();
    let r = s.create_user("sam", "Sam", Some(&short), &[UserRole::Learner]);
    assert!(matches!(r, Err(AccountError::WeakPassword(_))));
    assert!(s.list().unwrap().is_empty());
    let u = s.create_user("sam", "Sam", None, &[]).unwrap();
    assert!(matches!(
        s.set_password(&u.id, "sam"),
        Err(AccountError::WeakPassword(_))
    ));
    assert!(matches!(
        s.set_password("missing", &generated()),
        Err(AccountError::NotFound)
    ));
}

#[test]
fn usernames_are_case_insensitive_unique() {
    let d = tempfile::tempdir().unwrap();
    let s = store(&d);
    s.create_user("Alex", "Alex", None, &[UserRole::Learner])
        .unwrap();
    let r = s.create_user("aLEX", "Other", None, &[UserRole::Learner]);
    assert!(matches!(r, Err(AccountError::UsernameTaken)));
    assert_eq!(s.list().unwrap().len(), 1);
}

#[test]
fn roles_round_trip_and_replace() {
    let d = tempfile::tempdir().unwrap();
    let s = store(&d);
    let u = s
        .create_user(
            "fac",
            "Fac",
            None,
            &[UserRole::Facilitator, UserRole::Learner, UserRole::Learner],
        )
        .unwrap();
    assert_eq!(u.roles, vec![UserRole::Learner, UserRole::Facilitator]);
    assert_eq!(s.get(&u.id).unwrap().unwrap(), u);
    s.set_roles(&u.id, &[UserRole::Admin]).unwrap();
    assert_eq!(s.get(&u.id).unwrap().unwrap().roles, vec![UserRole::Admin]);
    assert!(matches!(
        s.set_roles("missing", &[UserRole::Admin]),
        Err(AccountError::NotFound)
    ));
    assert_eq!(s.get("missing").unwrap(), None);
}

fn create_admin(data: &Path, username: &str, stdin: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_trainer"))
        .args(["serve", "--data-dir"])
        .arg(data)
        .args(["--create-admin", username, "--password-stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn create_admin_cli_with_password_stdin() {
    let d = tempfile::tempdir().unwrap();
    let pw = generated();
    let out = create_admin(d.path(), "root", &format!("{pw}\n"));
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "exit {:?}", out.status);
    assert!(
        !stdout.contains(&pw) && !stderr.contains(&pw),
        "the password was printed"
    );
    let id = stdout.trim();
    assert_eq!(stdout.lines().count(), 1, "prints only the user id");
    let s = store(&d);
    let u = s.get(id).unwrap().expect("the printed id is the new user");
    assert_eq!(u.username, "root");
    assert_eq!(u.roles, vec![UserRole::Learner, UserRole::Admin]);
    assert_eq!(s.verify_password("root", &pw).unwrap().unwrap().id, u.id);
    assert!(!d.path().join("work").exists());
}

#[test]
fn create_admin_cli_refuses_existing_user() {
    let d = tempfile::tempdir().unwrap();
    let first = create_admin(d.path(), "root", &format!("{}\n", generated()));
    assert!(first.status.success());
    let pw = generated();
    let again = create_admin(d.path(), "ROOT", &format!("{pw}\n"));
    assert!(!again.status.success());
    let stderr = String::from_utf8_lossy(&again.stderr);
    assert!(stderr.contains("already exists"), "says why");
    assert!(!stderr.contains(&pw) && !String::from_utf8_lossy(&again.stdout).contains(&pw));
    assert_eq!(store(&d).list().unwrap().len(), 1);
}

#[test]
fn create_admin_cli_applies_the_policy() {
    let d = tempfile::tempdir().unwrap();
    let short: String = generated().chars().take(11).collect();
    let out = create_admin(d.path(), "root", &format!("{short}\n"));
    assert!(!out.status.success());
    assert!(!String::from_utf8_lossy(&out.stderr).contains(&short));
    assert!(store(&d).list().unwrap().is_empty());
}

#[test]
fn concurrent_account_and_event_writes_do_not_fail() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("progress.db");
    let accounts = {
        let path = path.clone();
        std::thread::spawn(move || {
            let s = AccountStore::open(&path).unwrap();
            for i in 0..500 {
                s.create_user(&format!("user{i}"), "U", None, &[UserRole::Learner])
                    .unwrap();
            }
        })
    };
    let events = {
        let path = path.clone();
        std::thread::spawn(move || {
            let s = ProgressStore::open(&path).unwrap();
            let l = s.create_learner("Sam").unwrap();
            for i in 0..500 {
                s.append(&Event {
                    event_id: format!("e{i}"),
                    learner_id: l.id.clone(),
                    device_id: "d".into(),
                    module_id: "mini".into(),
                    module_version: "1".into(),
                    lesson_id: "mini/01-hello".into(),
                    kind: EventKind::Attempt,
                    detail: json!({}),
                    at: i,
                })
                .unwrap();
            }
            l.id
        })
    };
    accounts.join().unwrap();
    let learner = events.join().unwrap();
    assert_eq!(
        AccountStore::open(&path).unwrap().list().unwrap().len(),
        500
    );
    assert_eq!(
        ProgressStore::open(&path)
            .unwrap()
            .events_for(&learner)
            .unwrap()
            .len(),
        500
    );
}

#[test]
fn tokens_are_random_url_safe_and_digest_to_hex() {
    use trainer::accounts::token;
    let a = token::new_secret();
    assert_eq!(a.len(), 43, "32 bytes, base64url without padding");
    assert!(a
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
    assert_ne!(a, token::new_secret());
    // SHA-256 of "abc" (FIPS 180-2 test vector).
    assert_eq!(
        token::digest("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
