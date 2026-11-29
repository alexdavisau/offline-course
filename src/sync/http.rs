//! The sync client's HTTP/1.1 JSON requests (approval A2), over the
//! shared transport in [`crate::https`] (approval C3, used for sync since
//! Plan 2f R1). The local app's sync client uses it, and so does the
//! server image's `healthcheck` (loopback), so it is built in both roles.
//!
//! Sync is HTTPS only: an `https://` origin goes through
//! [`TlsConnector::webpki`] (or the connector a test sets), and plain
//! `http://` is allowed only for a loopback host (tests and development).
//! Any other `http://` address is refused with [`HTTP_REFUSED`] before
//! anything connects. A redirect is never followed: any 3xx is refused
//! with [`REDIRECT_REFUSED`], without reading its `Location`. Every
//! request has one deadline (connect, send and read together) and a cap
//! on the response size. A credential is never logged or printed: `Auth`
//! has a redacting `Debug`, and no error carries a header, a path or a
//! query.

use std::fmt;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use hyper::body::Bytes;
use hyper::header::{HeaderName, HeaderValue, ACCEPT, AUTHORIZATION, CONTENT_TYPE, USER_AGENT};
use hyper::{Method, StatusCode};
use serde_json::Value;

use crate::https::{self, Connector, FetchError, PlainTcp, TlsConnector};
use crate::server::{PublicOrigin, Scheme};

/// The refusal for a plain `http://` address that isn't this computer.
pub const HTTP_REFUSED: &str = "Sync needs the server's https:// address. Plain http:// works only for this computer (127.0.0.1, ::1 or localhost).";
/// The refusal for any 3xx answer.
pub const REDIRECT_REFUSED: &str = "The server answered with a redirect, which sync never follows. Check the address: use the server's own https:// address.";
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
    /// The server answered with a redirect (any 3xx), which is never
    /// followed.
    Redirect,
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
            HttpError::Redirect => f.write_str(REDIRECT_REFUSED),
        }
    }
}

impl std::error::Error for HttpError {}

/// Whether `host` (as [`PublicOrigin`] keeps it) is this computer:
/// `localhost`, 127.0.0.0/8 or `[::1]`. `localhost` is never looked up:
/// [`PlainTcp`] dials it as `127.0.0.1`.
fn is_loopback(host: &str) -> bool {
    if host == "localhost" {
        return true;
    }
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    bare.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

/// The server a sync URL names: `https://host[:port]`, or `http://` for a
/// loopback host only; any other `http://` address is refused with
/// [`HTTP_REFUSED`]. The origin comes back lower case, without a default
/// port; a path, a query or another scheme is refused.
pub fn server_origin(url: &str) -> Result<PublicOrigin, HttpError> {
    let url = url.trim();
    let origin: PublicOrigin = url
        .parse()
        .map_err(|e| HttpError::BadUrl(format!("{url:?} isn't a server address: {e}")))?;
    match origin.scheme {
        Scheme::Https => Ok(origin),
        Scheme::Http if is_loopback(&origin.host) => Ok(origin),
        Scheme::Http => Err(HttpError::BadUrl(HTTP_REFUSED.to_string())),
    }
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

#[derive(Clone)]
pub struct Client {
    timeout: Duration,
    max_response: usize,
    /// TCP then TLS for an `https://` origin.
    tls: Arc<dyn Connector>,
    /// Plain TCP for a loopback `http://` origin.
    plain: Arc<dyn Connector>,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("timeout", &self.timeout)
            .field("max_response", &self.max_response)
            .finish_non_exhaustive()
    }
}

impl Default for Client {
    fn default() -> Self {
        Client {
            timeout: TIMEOUT,
            max_response: MAX_RESPONSE_BYTES,
            tls: Arc::new(TlsConnector::webpki()),
            plain: Arc::new(PlainTcp),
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

    /// The same client reaching `https://` origins through `connector`
    /// (tests: a test-only CA and a local TLS front). The default is
    /// [`TlsConnector::webpki`]. A loopback `http://` origin is always
    /// plain TCP.
    pub fn with_connector(mut self, connector: Arc<dyn Connector>) -> Self {
        self.tls = connector;
        self
    }

    /// The same client reaching loopback `http://` origins through
    /// `connector` (tests: a counting stub, so a regressed scheme rule
    /// can never reach a real host). The default is [`PlainTcp`].
    pub fn with_plain_connector(mut self, connector: Arc<dyn Connector>) -> Self {
        self.plain = connector;
        self
    }

    /// Sends one request and reads the JSON answer, whatever its status;
    /// an empty body reads as `null`. Any 3xx is [`HttpError::Redirect`].
    /// One connection per request, closed afterwards.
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
        let (connector, port): (&dyn Connector, u16) = match origin.scheme {
            Scheme::Https => (self.tls.as_ref(), origin.port.unwrap_or(443)),
            // Loopback only: `server_origin` refused any other.
            Scheme::Http => (self.plain.as_ref(), origin.port.unwrap_or(80)),
        };
        let mut headers: Vec<(HeaderName, HeaderValue)> = vec![
            (
                USER_AGENT,
                HeaderValue::from_static(concat!("trainer/", env!("CARGO_PKG_VERSION"))),
            ),
            (ACCEPT, HeaderValue::from_static("application/json")),
        ];
        if let Some(a) = auth {
            // The message never names the credential.
            let mut v = HeaderValue::from_str(&a.header())
                .map_err(|_| HttpError::BadUrl("the credential can't be sent".to_string()))?;
            v.set_sensitive(true);
            headers.push((AUTHORIZATION, v));
        }
        let body = match json {
            Some(v) => {
                headers.push((CONTENT_TYPE, HeaderValue::from_static("application/json")));
                Bytes::from(serde_json::to_vec(v).map_err(|e| HttpError::BadUrl(e.to_string()))?)
            }
            None => Bytes::new(),
        };
        let res = https::request(
            connector,
            &origin.host,
            port,
            method,
            &path,
            headers,
            body,
            self.max_response,
            self.timeout,
        )
        .await
        .map_err(|e| match e {
            FetchError::TooLarge => HttpError::TooLarge,
            e @ (FetchError::Connect | FetchError::Protocol) => {
                HttpError::Unreachable(e.to_string())
            }
        })?;
        let status = res.status;
        if status.is_redirection() {
            return Err(HttpError::Redirect);
        }
        if res.body.is_empty() {
            return Ok((status, Value::Null));
        }
        let value = serde_json::from_slice(&res.body)
            .map_err(|_| HttpError::BadResponse(format!("HTTP {status} without JSON")))?;
        Ok((status, value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_origins_normalise_or_refuse() {
        // Review Focus 3: one stored origin, or refused; never half-accepted.
        for url in [
            "HTTPS://Trainer.Example.org/",
            "https://trainer.example.org:443",
            " https://trainer.example.org ",
        ] {
            assert_eq!(
                server_origin(url).unwrap().origin(),
                "https://trainer.example.org",
                "{url}"
            );
        }
        assert_eq!(
            server_origin("https://trainer.test:8443").unwrap().origin(),
            "https://trainer.test:8443"
        );
        for bad in [
            "https://trainer.example.org/api",
            "https://trainer.example.org/api/sync/pair",
            "https://trainer.example.org?x=1",
            "https://trainer.example.org#x",
            "https://u:p@trainer.example.org",
            "ftp://trainer.example.org",
            "trainer.example.org",
            "",
        ] {
            match server_origin(bad) {
                Err(HttpError::BadUrl(_)) => {}
                other => panic!("{bad}: {other:?}"),
            }
        }
        for (url, origin) in [
            ("http://localhost:4812", "http://localhost:4812"),
            ("http://127.0.0.1:1", "http://127.0.0.1:1"),
            ("http://[::1]:2", "http://[::1]:2"),
            ("HTTP://LOCALHOST:80/", "http://localhost"),
            ("http://127.8.9.10:3", "http://127.8.9.10:3"),
        ] {
            assert_eq!(server_origin(url).unwrap().origin(), origin, "{url}");
        }
    }

    #[test]
    fn lan_and_public_http_refused_with_reason() {
        for url in [
            "http://192.0.2.22:8747",
            "http://trainer.local:8747",
            "http://trainer.example.org",
            "HTTP://Trainer.Example.org:80/",
            "http://10.0.0.1",
            "http://[fd00::a]:8747",
            "http://[::ffff:192.0.2.22]",
            "http://[::ffff:10.0.0.1]",
            "http://0.0.0.0:8747",
            "http://localhost.example.org",
        ] {
            match server_origin(url) {
                Err(HttpError::BadUrl(m)) => assert_eq!(m, HTTP_REFUSED, "{url}"),
                other => panic!("{url}: {other:?}"),
            }
        }
    }

    #[test]
    fn redirect_reads_as_its_refusal() {
        assert_eq!(HttpError::Redirect.to_string(), REDIRECT_REFUSED);
    }

    #[test]
    fn urls_split_into_server_and_path() {
        let (o, p) = split_url("https://trainer.test:8443/api/sync/pull?limit=5").unwrap();
        assert_eq!(o.origin(), "https://trainer.test:8443");
        assert_eq!(p, "/api/sync/pull?limit=5");
        let (o, p) = split_url("http://[::1]:4812").unwrap();
        assert_eq!(o.host, "[::1]");
        assert_eq!(p, "/");
        assert!(server_origin("ftp://x").is_err());
        assert!(server_origin("http://x/path").is_err());
        assert!(server_origin("192.0.2.22:8747").is_err());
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
