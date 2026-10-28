use std::path::PathBuf;

pub fn home_dir() -> Option<PathBuf> {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty());
    if let Some(p) = var("USERPROFILE") {
        return Some(PathBuf::from(p));
    }
    let mut p = PathBuf::from(var("HOMEDRIVE")?);
    p.push(var("HOMEPATH")?);
    Some(p)
}

/// The URL must not contain cmd metacharacters (& ^ % and so on); fine for the
/// app's 127.0.0.1 URLs.
pub fn browser_command(url: &str) -> Vec<String> {
    ["cmd", "/c", "start", "", url]
        .iter()
        .map(|s| s.to_string())
        .collect()
}
