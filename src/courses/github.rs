//! GitHub course sources (Plan 2e Task 5): a repository's ref resolved to
//! a commit, and that commit's zipball, over the C3 client
//! ([`super::https`]).
//!
//! **Hosts are pinned here** (E17: the stack's network has no egress
//! filter). A source fetch contacts `api.github.com`, and follows one
//! redirect from it to `codeload.github.com` only, over HTTPS on port 443.
//! A redirect anywhere else, or a second one, is refused before anything
//! connects. The token goes only to the API host, only in `Authorization`;
//! the redirect carries its own short-lived token in its query string, and
//! neither is ever logged, kept or shown: [`SourceError`]'s messages are
//! fixed strings.
//!
//! Every request sends `User-Agent: trainer/<version>` (GitHub's API
//! answers 403 without one, E13) and `X-GitHub-Api-Version: 2022-11-28`.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use hyper::header::{HeaderName, HeaderValue, ACCEPT, AUTHORIZATION, LOCATION, USER_AGENT};
use hyper::StatusCode;
use serde_json::{json, Value};

use super::https::{self, Connector, FetchError, TlsConnector};
use super::package::MAX_PACKAGE_BYTES;
use super::secrets::Secret;

/// Where refs are resolved and zipballs asked for.
pub const API_HOST: &str = "api.github.com";
/// Where the zipball redirect may lead, and nowhere else.
pub const CODELOAD_HOST: &str = "codeload.github.com";
/// Sent with every request.
pub const USER_AGENT_VALUE: &str = concat!("trainer/", env!("CARGO_PKG_VERSION"));
/// The REST API version asked for.
pub const API_VERSION: &str = "2022-11-28";
/// How long connecting (TCP and TLS) may take.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
/// How long one operation (a resolve, or a zipball with its redirect) may
/// take in all.
pub const TOTAL_TIMEOUT: Duration = Duration::from_secs(120);
/// The largest answer read for a resolve (a 40-character SHA).
const MAX_SHA_BODY: usize = 4096;

/// A commit's full SHA, 40 lower-case hex digits.
pub type CommitSha = String;

/// How the server reaches GitHub. Production: [`TlsConnector::webpki`]
/// and the timeouts and cap above. Tests swap the connector for a local
/// stub (E12) and shorten the timeouts.
#[derive(Clone)]
pub struct GithubHooks {
    pub connector: Arc<dyn Connector>,
    pub connect_timeout: Duration,
    pub total_timeout: Duration,
    /// The largest zipball read: the package cap.
    pub max_zipball: usize,
}

impl Default for GithubHooks {
    fn default() -> Self {
        GithubHooks {
            connector: Arc::new(TlsConnector::webpki()),
            connect_timeout: CONNECT_TIMEOUT,
            total_timeout: TOTAL_TIMEOUT,
            max_zipball: MAX_PACKAGE_BYTES,
        }
    }
}

impl fmt::Debug for GithubHooks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GithubHooks")
            .field("connect_timeout", &self.connect_timeout)
            .field("total_timeout", &self.total_timeout)
            .field("max_zipball", &self.max_zipball)
            .finish()
    }
}

impl GithubHooks {
    /// The default hooks reaching GitHub through `connector`.
    pub fn with_connector(connector: Arc<dyn Connector>) -> Self {
        GithubHooks {
            connector,
            ..Self::default()
        }
    }
}

/// What a source names on GitHub.
#[derive(Clone, Copy, Debug)]
pub struct Repo<'a> {
    pub owner: &'a str,
    pub repo: &'a str,
    /// A branch, tag or commit; `None` is the default branch.
    pub git_ref: Option<&'a str>,
}

/// Why a fetch from GitHub failed. Each message is a fixed string: never
/// the URL, a header, a token or the body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceError {
    /// 401, 403 (not a rate limit) or 404: a bad token, or a repository
    /// the token can't see (GitHub answers 404 for both).
    Rejected,
    /// 422: the ref names no commit.
    RefNotFound,
    /// The rate limit: `reset` is `x-ratelimit-reset`, Unix seconds (E29).
    RateLimited { reset: Option<i64> },
    /// No connection, a timeout, a broken connection or a 5xx.
    Unreachable,
    /// The zipball is over the package cap.
    TooLarge,
    /// A redirect to a host other than `codeload.github.com` (or not over
    /// HTTPS on 443), refused before connecting.
    WrongHost,
    /// GitHub redirected within its API: the repository was renamed or
    /// transferred. Never followed to the new name (Task 5 review M2).
    Moved,
    /// Any other answer.
    Unexpected,
}

pub const REJECTED: &str = "token rejected or repo not found";
pub const REF_NOT_FOUND: &str = "branch, tag or commit not found";
pub const RATE_LIMITED: &str = "rate limited";
pub const UNREACHABLE: &str = "GitHub unreachable";
pub const TOO_LARGE: &str = "the repository's archive is over the 25 MB package limit";
pub const WRONG_HOST: &str = "GitHub redirected to a host the server doesn't contact";
pub const UNEXPECTED: &str = "GitHub answered unexpectedly";
pub const MOVED: &str =
    "This repository has moved on GitHub; remove this source and add it again under its new name";

impl SourceError {
    pub fn message(&self) -> &'static str {
        match self {
            SourceError::Rejected => REJECTED,
            SourceError::RefNotFound => REF_NOT_FOUND,
            SourceError::RateLimited { .. } => RATE_LIMITED,
            SourceError::Unreachable => UNREACHABLE,
            SourceError::TooLarge => TOO_LARGE,
            SourceError::WrongHost => WRONG_HOST,
            SourceError::Moved => MOVED,
            SourceError::Unexpected => UNEXPECTED,
        }
    }

    /// The HTTP status a route answers with.
    pub fn status(&self) -> u16 {
        match self {
            SourceError::Rejected
            | SourceError::RefNotFound
            | SourceError::TooLarge
            | SourceError::Moved => 422,
            SourceError::RateLimited { .. } => 429,
            SourceError::Unreachable | SourceError::WrongHost | SourceError::Unexpected => 502,
        }
    }

    /// `{error, reset?}`: the reset in Unix seconds, which the browser
    /// shows in local time.
    pub fn to_json(&self) -> Value {
        match self {
            SourceError::RateLimited { reset } => {
                json!({ "error": self.message(), "reset": reset })
            }
            _ => json!({ "error": self.message() }),
        }
    }
}

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for SourceError {}

/// Whether `host` is one a source fetch may contact.
pub fn is_pinned(host: &str) -> bool {
    host == API_HOST || host == CODELOAD_HOST
}

/// `s` as a source's owner, repository or ref may be written:
/// `[A-Za-z0-9._/-]+`, no `..`, no `/` at either end or twice running.
/// No part is `.` or `..` (Task 5 review M1), so nothing that normalises
/// dot segments can make the API path name another resource.
fn plain_name(s: &str, max: usize) -> bool {
    !s.is_empty()
        && s.len() <= max
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'/' | b'-'))
        && !s.contains("..")
        && !s.starts_with('/')
        && !s.ends_with('/')
        && !s.contains("//")
        && s.split('/').all(|part| part != ".")
}

/// A source as given (`{repo: "owner/name", ref?, path?}`), checked:
/// `owner` and `name` are plain names with no `/`; `ref` may hold `/`
/// (`feature/x`); `path` is a plain relative folder (no `.` or `..` part,
/// no empty part, no leading `/`; a trailing `/` is dropped). An empty
/// `ref` or `path` is none. The message says what is wrong, never echoing
/// more than the field's name.
pub fn parse_source(
    repo: &str,
    git_ref: Option<&str>,
    path: Option<&str>,
) -> Result<(String, String, Option<String>, Option<String>), String> {
    let (owner, name) = repo
        .split_once('/')
        .ok_or_else(|| "repo is owner/name, as in github.com/owner/name".to_string())?;
    if !plain_name(owner, 39) || owner.contains('/') {
        return Err("the owner may use letters, digits, '.', '_' and '-' only".into());
    }
    if !plain_name(name, 100) || name.contains('/') {
        return Err("the repository name may use letters, digits, '.', '_' and '-' only".into());
    }
    let git_ref = git_ref.filter(|r| !r.is_empty());
    if let Some(r) = git_ref {
        // Git's own rule as well: no ref component starts with `.`.
        if !plain_name(r, 255) || r.split('/').any(|part| part.starts_with('.')) {
            return Err(
                "ref may use letters, digits, '.', '_', '/' and '-' only, with no part starting with '.'".into(),
            );
        }
    }
    let path = path
        .map(|p| p.strip_suffix('/').unwrap_or(p))
        .filter(|p| !p.is_empty());
    if let Some(p) = path {
        let parts_ok = p.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        });
        if p.len() > 255 || p.starts_with('/') || !parts_ok {
            return Err(
                "path is a plain relative folder in the repository, like courses/intro".into(),
            );
        }
    }
    Ok((
        owner.to_string(),
        name.to_string(),
        git_ref.map(str::to_string),
        path.map(str::to_string),
    ))
}

fn header(name: HeaderName, value: &str) -> (HeaderName, HeaderValue) {
    (
        name,
        HeaderValue::from_str(value).expect("a fixed header value"),
    )
}

/// The headers every request sends, and `Authorization` for the API host
/// when a token is set (marked sensitive).
fn headers(
    accept: &str,
    token: Option<&Secret>,
) -> Result<Vec<(HeaderName, HeaderValue)>, SourceError> {
    let mut h = vec![
        header(USER_AGENT, USER_AGENT_VALUE),
        header(HeaderName::from_static("x-github-api-version"), API_VERSION),
        header(ACCEPT, accept),
    ];
    if let Some(t) = token {
        // A token that can't be a header value is a token GitHub rejects.
        let mut v = HeaderValue::from_str(&format!("Bearer {}", t.expose()))
            .map_err(|_| SourceError::Rejected)?;
        v.set_sensitive(true);
        h.push((AUTHORIZATION, v));
    }
    Ok(h)
}

/// One GET to a pinned host; a host that isn't pinned is refused here,
/// before connecting.
async fn fetch(
    hooks: &GithubHooks,
    host: &str,
    path: &str,
    headers: Vec<(HeaderName, HeaderValue)>,
    max_body: usize,
) -> Result<https::Response, SourceError> {
    if !is_pinned(host) {
        return Err(SourceError::WrongHost);
    }
    https::get(
        hooks.connector.as_ref(),
        host,
        443,
        path,
        headers,
        max_body,
        hooks.connect_timeout,
    )
    .await
    .map_err(|e| match e {
        FetchError::TooLarge => SourceError::TooLarge,
        FetchError::Connect | FetchError::Protocol => SourceError::Unreachable,
    })
}

/// What a non-success answer means.
fn classify(res: &https::Response) -> SourceError {
    let h = |name: &str| {
        res.headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
    };
    let reset = h("x-ratelimit-reset").and_then(|v| v.parse::<i64>().ok());
    let limited = h("x-ratelimit-remaining") == Some("0") || h("retry-after").is_some();
    match res.status {
        StatusCode::TOO_MANY_REQUESTS => SourceError::RateLimited { reset },
        StatusCode::FORBIDDEN if limited => SourceError::RateLimited { reset },
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN | StatusCode::NOT_FOUND => {
            SourceError::Rejected
        }
        StatusCode::UNPROCESSABLE_ENTITY => SourceError::RefNotFound,
        s if s.is_server_error() => SourceError::Unreachable,
        _ => SourceError::Unexpected,
    }
}

fn is_sha(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// `src`'s ref (its default branch when it has none) as a commit:
/// `GET https://api.github.com/repos/{owner}/{repo}/commits/{ref}` with
/// `Accept: application/vnd.github.sha`, the token (if any) in
/// `Authorization`.
pub async fn resolve(
    hooks: &GithubHooks,
    src: Repo<'_>,
    token: Option<&Secret>,
) -> Result<CommitSha, SourceError> {
    let path = format!(
        "/repos/{}/{}/commits/{}",
        src.owner,
        src.repo,
        src.git_ref.unwrap_or("HEAD")
    );
    let work = async {
        let res = fetch(
            hooks,
            API_HOST,
            &path,
            headers("application/vnd.github.sha", token)?,
            MAX_SHA_BODY,
        )
        .await?;
        if res.status.is_redirection() {
            // A renamed or transferred repository: never followed.
            return Err(SourceError::Moved);
        }
        if res.status != StatusCode::OK {
            return Err(classify(&res));
        }
        let sha = std::str::from_utf8(&res.body)
            .map(str::trim)
            .map_err(|_| SourceError::Unexpected)?;
        if !is_sha(sha) {
            return Err(SourceError::Unexpected);
        }
        Ok(sha.to_string())
    };
    tokio::time::timeout(hooks.total_timeout, work)
        .await
        .unwrap_or(Err(SourceError::Unreachable))
}

/// The path (and query) of a redirect to `https://codeload.github.com`
/// (port 443 at most written out), or `None` for anywhere else.
fn codeload_path(location: &str) -> Option<&str> {
    pinned_path(location, CODELOAD_HOST)
}

/// The path (and query) of `https://{host}[:443]/…`, or `None`.
fn pinned_path<'a>(location: &'a str, pinned: &str) -> Option<&'a str> {
    let rest = location
        .get(..8)
        .filter(|s| s.eq_ignore_ascii_case("https://"))
        .map(|_| &location[8..])?;
    let split = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, path) = rest.split_at(split);
    let host = match authority.strip_suffix(":443") {
        Some(h) => h,
        None => authority,
    };
    if !host.eq_ignore_ascii_case(pinned) || !path.starts_with('/') {
        return None;
    }
    Some(path)
}

/// Commit `sha` of `src` as a zip: `GET …/repos/{owner}/{repo}/zipball/{sha}`,
/// following one redirect, to `codeload.github.com` only and **without**
/// `Authorization`. At most [`GithubHooks::max_zipball`] bytes.
pub async fn zipball(
    hooks: &GithubHooks,
    src: Repo<'_>,
    sha: &str,
    token: Option<&Secret>,
) -> Result<Vec<u8>, SourceError> {
    if !is_sha(sha) {
        return Err(SourceError::Unexpected);
    }
    let path = format!("/repos/{}/{}/zipball/{sha}", src.owner, src.repo);
    let work = async {
        let accept = "application/vnd.github+json";
        let res = fetch(
            hooks,
            API_HOST,
            &path,
            headers(accept, token)?,
            hooks.max_zipball,
        )
        .await?;
        let res = if res.status.is_redirection() {
            let location = res
                .headers
                .get(LOCATION)
                .and_then(|v| v.to_str().ok())
                .ok_or(SourceError::Unexpected)?;
            // Within the API: the repository moved (never followed).
            if pinned_path(location, API_HOST).is_some() {
                return Err(SourceError::Moved);
            }
            let next = codeload_path(location).ok_or(SourceError::WrongHost)?;
            // The redirect's own query token is what codeload checks; ours
            // never goes there.
            let res = fetch(
                hooks,
                CODELOAD_HOST,
                next,
                headers("*/*", None)?,
                hooks.max_zipball,
            )
            .await?;
            if res.status.is_redirection() {
                return Err(SourceError::WrongHost);
            }
            res
        } else {
            res
        };
        if res.status != StatusCode::OK {
            return Err(classify(&res));
        }
        Ok(res.body.to_vec())
    };
    tokio::time::timeout(hooks.total_timeout, work)
        .await
        .unwrap_or(Err(SourceError::Unreachable))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_codeload_over_https_on_443() {
        assert_eq!(
            codeload_path("https://codeload.github.com/o/r/legacy.zip/abc?token=x"),
            Some("/o/r/legacy.zip/abc?token=x")
        );
        assert_eq!(
            codeload_path("HTTPS://CODELOAD.github.com:443/o"),
            Some("/o")
        );
        for bad in [
            "http://codeload.github.com/o",
            "https://codeload.github.com.evil.example/o",
            "https://evil.example/codeload.github.com/o",
            "https://codeload.github.com:8443/o",
            "https://user@codeload.github.com/o",
            "https://codeload.github.com",
            "https://codeload.github.com?x=1",
            "//codeload.github.com/o",
            "/o/r",
        ] {
            assert_eq!(codeload_path(bad), None, "{bad}");
        }
    }

    #[test]
    fn errors_are_fixed_strings() {
        for e in [
            SourceError::Rejected,
            SourceError::RefNotFound,
            SourceError::RateLimited { reset: Some(5) },
            SourceError::Unreachable,
            SourceError::TooLarge,
            SourceError::WrongHost,
            SourceError::Moved,
            SourceError::Unexpected,
        ] {
            let shown = format!("{e} {e:?} {}", e.to_json());
            assert!(!shown.contains("http"), "{shown}");
        }
    }
}
