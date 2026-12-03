//! Password policy and Argon2id hashing for server accounts.
//!
//! The policy is NIST-style: a minimum length, a common-password list and
//! not the username. No complexity rules.

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;

/// The minimum length, counted in characters.
pub const MIN_CHARS: usize = 12;

/// SecLists' top 100,000, filtered to entries of `MIN_CHARS` or more
/// (`VERSIONS.txt` records the source and its SHA-256).
const COMMON: &str = include_str!("common_passwords.txt");

/// `Ok` when `pw` may be used by `username`; otherwise a sentence for the
/// person choosing it. The message never repeats the password.
pub fn check_policy(pw: &str, username: &str) -> Result<(), String> {
    if pw.chars().count() < MIN_CHARS {
        return Err(format!(
            "Use a password of at least {MIN_CHARS} characters."
        ));
    }
    if pw.to_lowercase() == username.to_lowercase() {
        return Err("Use a password that is not your username.".into());
    }
    if is_common(pw) {
        return Err("That password is too common. Choose another.".into());
    }
    Ok(())
}

fn is_common(pw: &str) -> bool {
    let pw = pw.to_lowercase();
    COMMON.lines().any(|l| l.to_lowercase() == pw)
}

/// An Argon2id PHC string with the crate's defaults (v19, m = 19 MiB,
/// t = 2, p = 1) and a fresh 16-byte salt.
pub fn hash(pw: &str) -> String {
    let mut salt = [0u8; 16];
    getrandom::fill(&mut salt).expect("the OS random source is available");
    let salt = SaltString::encode_b64(&salt).expect("16 bytes is a valid salt length");
    Argon2::default()
        .hash_password(pw.as_bytes(), &salt)
        .expect("default Argon2 parameters accept any password")
        .to_string()
}

/// Whether `pw` matches the PHC string `hash`. A malformed hash is a
/// mismatch, not an error.
pub fn verify(pw: &str, hash: &str) -> bool {
    match PasswordHash::new(hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(pw.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}
