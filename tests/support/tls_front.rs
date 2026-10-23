//! A TLS front for sync tests (Plan 2f R1): a `tokio-rustls` acceptor on
//! an ephemeral 127.0.0.1 port serving the test-only `trainer.test` leaf
//! (`tests/fixtures_sync/_tls/`, trusted by nothing but these tests). Each
//! connection whose handshake completes is copied both ways to a plain
//! HTTP listener (`backend`), as the Cloudflare tunnel fronts the server.
#![allow(dead_code)]

use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};

pub const SYNC_CA_PEM: &[u8] = include_bytes!("../fixtures_sync/_tls/test-only-sync-ca.pem");
const LEAF_PEM: &[u8] = include_bytes!("../fixtures_sync/_tls/test-only-sync-leaf.pem");
const LEAF_KEY_PEM: &[u8] = include_bytes!("../fixtures_sync/_tls/test-only-sync-leaf-key.pem");

/// The name the test leaf certificate is for.
pub const TLS_HOST: &str = "trainer.test";

/// The test-only CA, as a root store's input.
pub fn sync_ca() -> Vec<CertificateDer<'static>> {
    CertificateDer::pem_slice_iter(SYNC_CA_PEM)
        .map(Result::unwrap)
        .collect()
}

pub struct TlsFront {
    pub addr: SocketAddr,
    /// TCP connections accepted.
    pub accepted: Arc<AtomicUsize>,
    /// Connections whose handshake completed and were passed to `backend`.
    pub forwarded: Arc<AtomicUsize>,
}

impl TlsFront {
    pub fn accepted(&self) -> usize {
        self.accepted.load(Ordering::SeqCst)
    }

    pub fn forwarded(&self) -> usize {
        self.forwarded.load(Ordering::SeqCst)
    }
}

/// Starts a TLS front for `backend`.
pub async fn tls_front(backend: SocketAddr) -> TlsFront {
    let certs: Vec<CertificateDer<'static>> = CertificateDer::pem_slice_iter(LEAF_PEM)
        .map(Result::unwrap)
        .collect();
    let key = PrivateKeyDer::from_pem_slice(LEAF_KEY_PEM).unwrap();
    let config = rustls::ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_no_client_auth()
    .with_single_cert(certs, key)
    .unwrap();
    let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(config));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let accepted = Arc::new(AtomicUsize::new(0));
    let forwarded = Arc::new(AtomicUsize::new(0));
    let (a, f) = (accepted.clone(), forwarded.clone());
    tokio::spawn(async move {
        loop {
            let Ok((tcp, _)) = listener.accept().await else {
                return;
            };
            a.fetch_add(1, Ordering::SeqCst);
            let (acceptor, f) = (acceptor.clone(), f.clone());
            tokio::spawn(async move {
                let Ok(mut tls) = acceptor.accept(tcp).await else {
                    return;
                };
                let Ok(mut plain) = tokio::net::TcpStream::connect(backend).await else {
                    return;
                };
                f.fetch_add(1, Ordering::SeqCst);
                let _ = tokio::io::copy_bidirectional(&mut tls, &mut plain).await;
            });
        }
    });
    TlsFront {
        addr,
        accepted,
        forwarded,
    }
}
