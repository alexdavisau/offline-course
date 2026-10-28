use std::path::PathBuf;

pub fn home_dir() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("USERPROFILE") {
        return Some(PathBuf::from(p));
    }
    let mut p = PathBuf::from(std::env::var_os("HOMEDRIVE")?);
    p.push(std::env::var_os("HOMEPATH")?);
    Some(p)
}

pub fn browser_command(url: &str) -> Vec<String> {
    ["cmd", "/c", "start", "", url]
        .iter()
        .map(|s| s.to_string())
        .collect()
}
