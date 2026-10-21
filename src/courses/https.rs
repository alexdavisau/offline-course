//! The TLS client (Plan 2e, approval C3): the existing hyper `http1`
//! client over `tokio-rustls`, trusting `webpki-roots`, with `ring` as the
//! only crypto provider. GitHub sources ([`super::github`]) are its one
//! user; which hosts it may reach is decided there, not here.
//!
//! A request reaches its host through a [`Connector`] (TCP, then TLS).
//! In production that is [`TlsConnector::webpki`]: DNS, port 443 and the
//! public trust store. The seam is what tests swap (E12): a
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

use http_body_util::{BodyExt, Empty, Limited};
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

/// How a request reaches `host`: TCP, then TLS.
pub trait Connector: Send + Sync {
    fn connect(&self, host: &str) -> Connecting;
}

/// TCP to port 443, then TLS checked against a root store, the host name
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
    fn connect(&self, host: &str) -> Connecting {
        let config = self.config.clone();
        let addr = self.addrs.get(host).copied();
        let host = host.to_string();
        Box::pin(async move {
            let name = ServerName::try_from(host.clone())
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
            let tcp = match addr {
                Some(a) => tokio::net::TcpStream::connect(a).await?,
                None => tokio::net::TcpStream::connect((host.as_str(), 443)).await?,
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

/// One `GET https://{host}{path}` through `connector`, with `headers`
/// (plus `Host`), reading at most `max_body` bytes of the answer. One
/// connection per request, closed afterwards. Connecting has
/// `connect_timeout`; the caller bounds the whole request.
pub async fn get(
    connector: &dyn Connector,
    host: &str,
    path: &str,
    headers: Vec<(HeaderName, HeaderValue)>,
    max_body: usize,
    connect_timeout: Duration,
) -> Result<Response, FetchError> {
    let io = tokio::time::timeout(connect_timeout, connector.connect(host))
        .await
        .map_err(|_| FetchError::Connect)?
        .map_err(|_| FetchError::Connect)?;
    let (mut sender, conn) = hyper::client::conn::http1::handshake(TokioIo::new(io))
        .await
        .map_err(|_| FetchError::Connect)?;
    // The connection is driven alongside the request and ends with it.
    let driver = tokio::spawn(conn);
    let result = async {
        let mut req = Request::builder()
            .method(Method::GET)
            .uri(path)
            .header(HOST, host);
        for (k, v) in headers {
            req = req.header(k, v);
        }
        let req = req
            .body(Empty::<Bytes>::new())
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
