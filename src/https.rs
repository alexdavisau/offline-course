//! The TLS client (Plan 2e, approval C3): the existing hyper `http1`
//! client over `tokio-rustls`, trusting `webpki-roots`, with `ring` as the
//! only crypto provider. It has two users, and each decides which hosts
//! it may reach, not this module:
//!
//! - the server's course sources ([`crate::courses::github`], and the
//!   Kuma push in [`crate::courses::updates`]);
//! - the local app's device sync ([`crate::sync::http`], Plan 2f R1),
//!   which pins every request to the origin it paired with.
//!
//! A request reaches its host through a [`Connector`] (TCP, then TLS).
//! In production that is [`TlsConnector::webpki`]: DNS, the origin's port
//! and the public trust store. [`PlainTcp`] is plain TCP, for loopback
//! sync (tests and development) and an `http://` Kuma push URL. The seam is what tests swap (E12): a
//! [`TlsConnector`] that trusts a test-only CA and dials a local stub for a
//! host name, keeping the name for SNI, the certificate check and `Host`;
//! or a plain-TCP connector of their own. Nothing here logs, and no error
//! carries a header, a path or a query string.

use std::collections::HashMap;
use std::fmt;
use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Bytes;
use hyper::header::{HeaderMap, HeaderName, HeaderValue, CONTENT_LENGTH, HOST};
use hyper::{Method, Request, StatusCode};
use hyper_util::rt::TokioIo;
use rustls::pki_types::{CertificateDer, ServerName};
use rustls::{ClientConfig, RootCertStore};
use tokio::io::{AsyncRead, AsyncWrite};

/// A connection a request can be written to: TCP, or TLS over it.
pub trait Io: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> Io for T {}

/// A connection being made.
pub type Connecting = Pin<Box<dyn Future<Output = io::Result<Box<dyn Io>>> + Send>>;

/// How a request reaches `host` on `port`: TCP, then TLS. `host` is a
/// name or an IP address, without brackets.
pub trait Connector: Send + Sync {
    fn connect(&self, host: &str, port: u16) -> Connecting;

    /// The port `Host` leaves out: the scheme's default (443 for TLS, 80
    /// for plain TCP).
    fn default_port(&self) -> u16 {
        443
    }
}

/// Plain TCP, no TLS. Sync uses it only for a loopback `http://` origin
/// ([`crate::sync::http::server_origin`] refuses any other). `localhost`
/// is dialled as `127.0.0.1` without the system resolver, so a hosts file
/// can't send it elsewhere.
#[derive(Clone, Copy, Debug, Default)]
pub struct PlainTcp;

impl Connector for PlainTcp {
    fn connect(&self, host: &str, port: u16) -> Connecting {
        let host = if host.eq_ignore_ascii_case("localhost") {
            "127.0.0.1".to_string()
        } else {
            host.to_string()
        };
        Box::pin(async move {
            let tcp = tokio::net::TcpStream::connect((host.as_str(), port)).await?;
            Ok(Box::new(tcp) as Box<dyn Io>)
        })
    }

    fn default_port(&self) -> u16 {
        80
    }
}

/// TCP to the port asked for, then TLS checked against a root store, the host name
/// sent as SNI and matched against the certificate.
#[derive(Clone)]
pub struct TlsConnector {
    config: Arc<ClientConfig>,
    /// Hosts dialled at another address (tests: a local stub). The name
    /// is still the one checked and sent.
    addrs: HashMap<String, SocketAddr>,
}

impl fmt::Debug for TlsConnector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TlsConnector")
            .field("addrs", &self.addrs)
            .finish()
    }
}

impl TlsConnector {
    /// The production connector: the public roots from `webpki-roots`.
    pub fn webpki() -> Self {
        let roots = RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        };
        Self::from_store(roots).expect("ring supports the safe default protocol versions")
    }

    /// A connector trusting only `roots` (DER certificates), e.g. a
    /// test-only CA.
    pub fn with_roots(roots: Vec<CertificateDer<'static>>) -> io::Result<Self> {
        let mut store = RootCertStore::empty();
        for c in roots {
            store
                .add(c)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
        }
        Self::from_store(store)
    }

    fn from_store(roots: RootCertStore) -> io::Result<Self> {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?
            .with_root_certificates(roots)
            .with_no_client_auth();
        Ok(TlsConnector {
            config: Arc::new(config),
            addrs: HashMap::new(),
        })
    }

    /// This connector, dialling `addr` for `host` (tests).
    pub fn resolving(mut self, host: &str, addr: SocketAddr) -> Self {
        self.addrs.insert(host.to_string(), addr);
        self
    }
}

impl Connector for TlsConnector {
    fn connect(&self, host: &str, port: u16) -> Connecting {
        let config = self.config.clone();
        let addr = self.addrs.get(host).copied();
        let host = host.to_string();
        Box::pin(async move {
            let name = ServerName::try_from(host.clone())
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
            let tcp = match addr {
                Some(a) => tokio::net::TcpStream::connect(a).await?,
                None => tokio::net::TcpStream::connect((host.as_str(), port)).await?,
            };
            let tls = tokio_rustls::TlsConnector::from(config)
                .connect(name, tcp)
                .await?;
            Ok(Box::new(tls) as Box<dyn Io>)
        })
    }
}

/// An answer, its body read in full.
#[derive(Debug)]
pub struct Response {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Bytes,
}

/// Why a request got no answer. Each says what went wrong and nothing
/// about the request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetchError {
    /// No connection: DNS, TCP or the TLS handshake (an untrusted or
    /// mismatched certificate) failed, or connecting took too long.
    Connect,
    /// The connection broke, or the answer wasn't HTTP/1.1.
    Protocol,
    /// The body is over the cap.
    TooLarge,
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            FetchError::Connect => "no connection",
            FetchError::Protocol => "the connection broke",
            FetchError::TooLarge => "the answer is too large",
        })
    }
}

impl std::error::Error for FetchError {}

/// One `GET` of `path` on `host:port` through `connector`: [`request`]
/// with no body.
pub async fn get(
    connector: &dyn Connector,
    host: &str,
    port: u16,
    path: &str,
    headers: Vec<(HeaderName, HeaderValue)>,
    max_body: usize,
    connect_timeout: Duration,
) -> Result<Response, FetchError> {
    request(
        connector,
        host,
        port,
        Method::GET,
        path,
        headers,
        Bytes::new(),
        max_body,
        connect_timeout,
    )
    .await
}

/// One `method` request for `path` (with any query) on `host:port`
/// through `connector`, with `headers` and `body`, reading at most
/// `max_body` bytes of the answer. It sets `Host` (`host`, with `:port`
/// unless it is the connector's [`Connector::default_port`]: 443 for TLS,
/// 80 for [`PlainTcp`]) and `Content-Length`. `host` may be a
/// bracketed IPv6 address; the connector gets it without brackets. One
/// connection per request, closed afterwards. Connecting has
/// `connect_timeout`; the caller bounds the whole request. No redirect is
/// followed: a 3xx comes back as an answer like any other.
#[allow(clippy::too_many_arguments)]
pub async fn request(
    connector: &dyn Connector,
    host: &str,
    port: u16,
    method: Method,
    path: &str,
    headers: Vec<(HeaderName, HeaderValue)>,
    body: Bytes,
    max_body: usize,
    connect_timeout: Duration,
) -> Result<Response, FetchError> {
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    let io = tokio::time::timeout(connect_timeout, connector.connect(bare, port))
        .await
        .map_err(|_| FetchError::Connect)?
        .map_err(|_| FetchError::Connect)?;
    let (mut sender, conn) = hyper::client::conn::http1::handshake(TokioIo::new(io))
        .await
        .map_err(|_| FetchError::Connect)?;
    // The connection is driven alongside the request and ends with it.
    let driver = tokio::spawn(conn);
    let result = async {
        let host_header = if port == connector.default_port() {
            host.to_string()
        } else {
            format!("{host}:{port}")
        };
        let mut req = Request::builder()
            .method(method.clone())
            .uri(path)
            .header(HOST, host_header);
        for (k, v) in headers {
            req = req.header(k, v);
        }
        if !body.is_empty() || !matches!(method, Method::GET | Method::HEAD) {
            req = req.header(CONTENT_LENGTH, body.len());
        }
        let req = req
            .body(Full::new(body))
            .map_err(|_| FetchError::Protocol)?;
        let res = sender
            .send_request(req)
            .await
            .map_err(|_| FetchError::Protocol)?;
        let status = res.status();
        let headers = res.headers().clone();
        let declared = headers
            .get(CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok());
        if declared.is_some_and(|n| n > max_body as u64) {
            return Err(FetchError::TooLarge);
        }
        let body = Limited::new(res.into_body(), max_body)
            .collect()
            .await
            .map_err(|e| {
                if e.is::<http_body_util::LengthLimitError>() {
                    FetchError::TooLarge
                } else {
                    FetchError::Protocol
                }
            })?
            .to_bytes();
        Ok(Response {
            status,
            headers,
            body,
        })
    }
    .await;
    driver.abort();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    /// Plain TCP to `addr` whatever is asked, with `default` as the port
    /// `Host` leaves out.
    struct To {
        addr: SocketAddr,
        default: u16,
    }

    impl Connector for To {
        fn connect(&self, _host: &str, _port: u16) -> Connecting {
            let addr = self.addr;
            Box::pin(async move {
                let s = tokio::net::TcpStream::connect(addr).await?;
                Ok(Box::new(s) as Box<dyn Io>)
            })
        }

        fn default_port(&self) -> u16 {
            self.default
        }
    }

    /// A listener answering one empty 200 per connection, keeping each
    /// request's `Host` line.
    async fn host_stub() -> (SocketAddr, Arc<std::sync::Mutex<Vec<String>>>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let seen: Arc<std::sync::Mutex<Vec<String>>> = Arc::default();
        let log = seen.clone();
        tokio::spawn(async move {
            while let Ok((mut s, _)) = listener.accept().await {
                let mut head = Vec::new();
                let mut buf = [0u8; 1024];
                while !head.windows(4).any(|w| w == b"\r\n\r\n") {
                    match s.read(&mut buf).await {
                        Ok(0) | Err(_) => break,
                        Ok(n) => head.extend_from_slice(&buf[..n]),
                    }
                }
                let text = String::from_utf8_lossy(&head).to_string();
                if let Some(h) = text
                    .lines()
                    .find(|l| l.to_ascii_lowercase().starts_with("host:"))
                {
                    log.lock().unwrap().push(h[5..].trim().to_string());
                }
                let _ = s
                    .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n")
                    .await;
            }
        });
        (addr, seen)
    }

    #[tokio::test]
    async fn host_drops_only_the_schemes_default_port() {
        let (addr, seen) = host_stub().await;
        let t = Duration::from_secs(5);
        for (default, port) in [(443, 443), (443, 80), (80, 80), (80, 443), (443, 8443)] {
            let c = To { addr, default };
            let r = get(&c, "h.test", port, "/", vec![], 1024, t).await.unwrap();
            assert_eq!(r.status, StatusCode::OK);
        }
        assert_eq!(
            *seen.lock().unwrap(),
            ["h.test", "h.test:80", "h.test", "h.test:443", "h.test:8443"]
        );
        assert_eq!(PlainTcp.default_port(), 80);
        assert_eq!(TlsConnector::webpki().default_port(), 443);
    }

    #[tokio::test]
    async fn plain_tcp_dials_localhost_as_127_0_0_1() {
        let (addr, seen) = host_stub().await;
        let r = get(
            &PlainTcp,
            "LocalHost",
            addr.port(),
            "/",
            vec![],
            1024,
            Duration::from_secs(5),
        )
        .await
        .unwrap();
        assert_eq!(r.status, StatusCode::OK);
        assert_eq!(seen.lock().unwrap().len(), 1);
    }
}
