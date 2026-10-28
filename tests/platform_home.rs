// Its own test binary with one test: set_var is process-wide.
#[test]
fn home_dir_reads_the_platform_variable() {
    let dir = std::env::temp_dir().join("platform-home-test");
    if cfg!(windows) {
        std::env::set_var("USERPROFILE", &dir);
    } else {
        std::env::set_var("HOME", &dir);
    }
    assert_eq!(trainer::platform::home_dir(), Some(dir));

    // Empty values count as unset (sequential in this one test: no race).
    if cfg!(windows) {
        std::env::set_var("USERPROFILE", "");
        std::env::set_var("HOMEDRIVE", "");
        std::env::set_var("HOMEPATH", "");
    } else {
        std::env::set_var("HOME", "");
    }
    assert_eq!(trainer::platform::home_dir(), None);
}
