//! Who is really asking: the TCP peer, or the client a trusted proxy (the
//! Cloudflare tunnel) says it forwarded.

use std::convert::Infallible;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use axum::extract::connect_info::{ConnectInfo, MockConnectInfo};
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{Extensions, HeaderMap};

use crate::server::IpNet;

/// The TCP peer's address. It comes from `ConnectInfo` in the request's
/// extensions when present (the real server); `oneshot` tests and the local
/// role have none, and then the peer is `127.0.0.1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Peer(pub IpAddr);

impl Peer {
    pub fn from_extensions(ext: &Extensions) -> Self {
        let addr = ext
            .get::<ConnectInfo<SocketAddr>>()
            .map(|c| c.0)
            .or_else(|| ext.get::<MockConnectInfo<SocketAddr>>().map(|c| c.0));
        Peer(addr.map_or(IpAddr::V4(Ipv4Addr::LOCALHOST), |a| a.ip()))
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Peer {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        Ok(Peer::from_extensions(&parts.extensions))
    }
}

pub fn is_trusted(ip: IpAddr, trusted: &[IpNet]) -> bool {
    trusted.iter().any(|n| n.contains(ip))
}

/// The client's address. From a trusted peer: a single valid IP in
/// `CF-Connecting-IP`; else the right-most `X-Forwarded-For` hop that is
/// not itself trusted; else the peer. From an untrusted peer both headers
/// are ignored. A malformed header is skipped, never half-believed.
pub fn client_ip(peer: IpAddr, headers: &HeaderMap, trusted: &[IpNet]) -> IpAddr {
    if !is_trusted(peer, trusted) {
        return peer;
    }
    if let Some(ip) = single_header(headers, "cf-connecting-ip").and_then(|v| parse_ip(v.trim())) {
        return ip;
    }
    forwarded_for(headers)
        .into_iter()
        .rev()
        .find(|ip| !is_trusted(*ip, trusted))
        .unwrap_or(peer)
}

/// The header's value when it appears exactly once and is text.
fn single_header<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    let mut values = headers.get_all(name).iter();
    let first = values.next()?;
    if values.next().is_some() {
        return None;
    }
    first.to_str().ok()
}

/// The `X-Forwarded-For` hops that are IP addresses, in order, across
/// repeated headers. A malformed hop (even one that is not text) is skipped: each proxy appends the
/// address it saw on the right, so only text the client wrote can be
/// malformed, and skipping it never reaches past a proxy-written hop.
fn forwarded_for(headers: &HeaderMap) -> Vec<IpAddr> {
    headers
        .get_all("x-forwarded-for")
        .iter()
        .flat_map(|v| v.as_bytes().split(|b| *b == b','))
        .filter_map(|hop| parse_ip(std::str::from_utf8(hop).ok()?.trim()))
        .collect()
}

/// An IP address, canonical (an IPv4-mapped IPv6 address becomes IPv4).
fn parse_ip(s: &str) -> Option<IpAddr> {
    s.parse::<IpAddr>().ok().map(|ip| ip.to_canonical())
}
