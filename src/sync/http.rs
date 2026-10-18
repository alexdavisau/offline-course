//! A small HTTP/1.1 JSON client (approval A2): the local app's sync client
//! uses it, and so will the server image's `healthcheck`, so it is built
//! in both roles.
//!
//! Plain `http://` only. There is no TLS client crate yet, so an
//! `https://` URL is refused with a reason instead of being tried. Every
//! request has one deadline (connect, send and read together) and a cap
//! on the response size. A credential is never logged or printed: `Auth`
//! has a redacting `Debug`.

use std::fmt;
use std::time::Duration;

use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Bytes;
use hyper::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, HOST, USER_AGENT};
use hyper::{Method, Request, StatusCode};
use hyper_util::rt::TokioIo;
use serde_json::Value;

use crate::server::{PublicOrigin, Scheme};

/// The refusal for an `https://` URL until the server speaks TLS to us.
pub const HTTPS_REFUSED: &str = "HTTPS sync arrives with TLS on the server";
/// How long one request may take, connecting included.
pub const TIMEOUT: Duration = Duration::from_secs(10);
/// The largest response body read.
pub const MAX_RESPONSE_BYTES: usize = 4 * 1024 * 1024;

/// The credential sent in `Authorization`.
#[derive(Clone, PartialEq, Eq)]
pub enum Auth {
    /// A paired device's token.
    Bearer(String),
    /// A single-use pairing key.
    Pairing(String),
}

impl Auth {
    fn header(&self) -> String {
        match self {
            Auth::Bearer(t) => format!("Bearer {t}"),
            Auth::Pairing(k) => format!("Pairing {k}"),
        }
    }
}

impl fmt::Debug for Auth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Auth::Bearer(_) => f.write_str("Bearer(<redacted>)"),
            Auth::Pairing(_) => f.write_str("Pairing(<redacted>)"),
        }
    }
}

#[derive(Debug)]
pub enum HttpError {
    /// Not a URL this client will use; the message is for the person.
    BadUrl(String),
    /// No answer: refused, unreachable, reset or timed out.
    Unreachable(String),
    /// The response body is over the cap.
    TooLarge,
    /// The answer is not HTTP or not JSON.
    BadResponse(String),
}

impl fmt::Display for HttpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HttpError::BadUrl(m) => f.write_str(m),
            HttpError::Unreachable(m) => write!(f, "can't reach the server: {m}"),
            HttpError::TooLarge => write!(
                f,
                "the server's answer is over {} MB",
                MAX_RESPONSE_BYTES / (1024 * 1024)
            ),
            HttpError::BadResponse(m) => write!(f, "the server's answer can't be read: {m}"),
        }
    }
}

impl std::error::Error for HttpError {}

/// The server a sync URL names: `http://host[:port]`, nothing else. An
/// `https://` URL is refused with [`HTTPS_REFUSED`].
pub fn server_origin(url: &str) -> Result<PublicOrigin, HttpError> {
    let url = url.trim();
    if url
        .get(..8)
        .is_some_and(|s| s.eq_ignore_ascii_case("https://"))
    {
        return Err(HttpError::BadUrl(HTTPS_REFUSED.to_string()));
    }
    let origin: PublicOrigin = url
        .parse()
        .map_err(|e| HttpError::BadUrl(format!("{url:?} isn't a server address: {e}")))?;
    if origin.scheme != Scheme::Http {
        return Err(HttpError::BadUrl(HTTPS_REFUSED.to_string()));
    }
    Ok(origin)
}

/// `url` split into its server and its path (with any query), which must
/// start with `/`.
fn split_url(url: &str) -> Result<(PublicOrigin, String), HttpError> {
    let after_scheme = url.find("://").map_or(0, |i| i + 3);
    let (base, path) = match url[after_scheme..].find('/') {
        Some(i) => url.split_at(after_scheme + i),
        None => (url, "/"),
    };
    Ok((server_origin(base)?, path.to_string()))
}

#[derive(Clone, Debug)]
pub struct Client {
    timeout: Duration,
    max_response: usize,
}

impl Default for Client {
    fn default() -> Self {
        Client {
            timeout: TIMEOUT,
            max_response: MAX_RESPONSE_BYTES,
        }
    }
}

impl Client {
    pub fn new() -> Self {
        Self::default()
    }

    /// The same client with another response cap (tests).
    pub fn with_max_response(mut self, bytes: usize) -> Self {
        self.max_response = bytes;
        self
    }

    /// The same client with another deadline per request, connecting
    /// included.
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Sends one request and reads the JSON answer, whatever its status;
    /// an empty body reads as `null`. One connection per request, closed
    /// afterwards.
    pub async fn request(
        &self,
        method: Method,
        url: &str,
        auth: Option<&Auth>,
        json: Option<&Value>,
    ) -> Result<(StatusCode, Value), HttpError> {
        let (origin, path) = split_url(url)?;
        let work = self.send(origin, path, method, auth, json);
        match tokio::time::timeout(self.timeout, work).await {
            Ok(r) => r,
            Err(_) => Err(HttpError::Unreachable(format!(
                "no answer within {} seconds",
                self.timeout.as_secs()
            ))),
        }
    }

    async fn send(
        &self,
        origin: PublicOrigin,
        path: String,
        method: Method,
        auth: Option<&Auth>,
        json: Option<&Value>,
    ) -> Result<(StatusCode, Value), HttpError> {
        let unreachable = |e: &dyn fmt::Display| HttpError::Unreachable(e.to_string());
        let host = origin.host.trim_start_matches('[').trim_end_matches(']');
        let port = origin.port.unwrap_or(80);
        let stream = tokio::net::TcpStream::connect((host, port))
            .await
            .map_err(|e| unreachable(&e))?;
        let (mut sender, conn) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
            .await
            .map_err(|e| unreachable(&e))?;
        // The connection is driven alongside the request and ends with it.
        let driver = tokio::spawn(conn);

        let mut req = Request::builder()
            .method(method)
            .uri(path)
            .header(HOST, origin.host_header())
            .header(USER_AGENT, concat!("trainer/", env!("CARGO_PKG_VERSION")))
            .header(ACCEPT, "application/json");
        if let Some(a) = auth {
            req = req.header(AUTHORIZATION, a.header());
        }
        let body = match json {
            Some(v) => {
                req = req.header(CONTENT_TYPE, "application/json");
                Bytes::from(serde_json::to_vec(v).map_err(|e| HttpError::BadUrl(e.to_string()))?)
            }
            None => Bytes::new(),
        };
        let req = req
            .body(Full::new(body))
            .map_err(|e| HttpError::BadUrl(e.to_string()))?;
        let res = sender
            .send_request(req)
            .await
            .map_err(|e| unreachable(&e))?;
        let status = res.status();
        let bytes = Limited::new(res.into_body(), self.max_response)
            .collect()
            .await
            .map_err(|e| {
                if e.is::<http_body_util::LengthLimitError>() {
                    HttpError::TooLarge
                } else {
                    HttpError::Unreachable(e.to_string())
                }
            })?
            .to_bytes();
        drop(sender);
        driver.abort();
        if bytes.is_empty() {
            return Ok((status, Value::Null));
        }
        let value = serde_json::from_slice(&bytes)
            .map_err(|_| HttpError::BadResponse(format!("HTTP {status} without JSON")))?;
        Ok((status, value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn https_is_refused_with_its_reason() {
        for url in [
            "https://trainer.herpaderpa.cc",
            "HTTPS://x:443/",
            " https://x",
        ] {
            match server_origin(url) {
                Err(HttpError::BadUrl(m)) => assert_eq!(m, HTTPS_REFUSED, "{url}"),
                other => panic!("{url}: {other:?}"),
            }
        }
    }

    #[test]
    fn urls_split_into_server_and_path() {
        let (o, p) = split_url("http://192.168.1.22:8747/api/sync/pull?limit=5").unwrap();
        assert_eq!(o.origin(), "http://192.168.1.22:8747");
        assert_eq!(p, "/api/sync/pull?limit=5");
        let (o, p) = split_url("http://[::1]:4812").unwrap();
        assert_eq!(o.host, "[::1]");
        assert_eq!(p, "/");
        assert!(server_origin("ftp://x").is_err());
        assert!(server_origin("http://x/path").is_err());
        assert!(server_origin("192.168.1.22:8747").is_err());
    }

    #[test]
    fn auth_debug_never_shows_the_secret() {
        let s = format!(
            "{:?} {:?}",
            Auth::Bearer("tok-123".into()),
            Auth::Pairing("KEY-9".into())
        );
        assert!(!s.contains("tok-123") && !s.contains("KEY-9"), "{s}");
    }
}
