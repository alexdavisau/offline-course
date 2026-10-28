use trainer::platform;

#[test]
fn browser_command_is_per_os() {
    let url = "http://127.0.0.1:4747/";
    let cmd = platform::browser_command(url);
    let program = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "cmd"
    } else {
        "xdg-open"
    };
    assert_eq!(cmd.first().map(String::as_str), Some(program));
    assert_eq!(cmd.last().map(String::as_str), Some(url));
    if cfg!(windows) {
        assert_eq!(cmd, ["cmd", "/c", "start", "", url]);
    }
}

#[test]
fn ssh_hint_only_over_ssh() {
    let none = |_: &str| None;
    assert_eq!(platform::ssh_tunnel_hint(&none, 4747), None);

    let over_ssh = |k: &str| match k {
        "SSH_CONNECTION" => Some("10.0.0.2 5000 10.0.0.9 22".to_string()),
        "USER" | "USERNAME" => Some("alex".to_string()),
        _ => None,
    };
    let hint = platform::ssh_tunnel_hint(&over_ssh, 4747).expect("hint over ssh");
    assert!(
        hint.contains("ssh -L 4747:127.0.0.1:4747 alex@10.0.0.9"),
        "{hint}"
    );
    assert!(hint.contains("http://127.0.0.1:4747"), "{hint}");
}

#[test]
fn ssh_hint_fallbacks() {
    let hint = |pairs: &[(&str, &str)]| {
        let env = |k: &str| {
            pairs
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| v.to_string())
        };
        platform::ssh_tunnel_hint(&env, 4747).unwrap()
    };
    let conn = ("SSH_CONNECTION", "10.0.0.2 5000 10.0.0.9 22");

    let no_user = hint(&[conn]);
    assert!(no_user.contains("<user>@10.0.0.9"), "{no_user}");

    let windows = hint(&[conn, ("USERNAME", "sam")]);
    assert!(windows.contains("sam@10.0.0.9"), "{windows}");

    let short = hint(&[("SSH_CONNECTION", "10.0.0.2 5000")]);
    assert!(short.contains("@<this host>"), "{short}");
}
