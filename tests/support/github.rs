//! A fake GitHub for the source tests (Plan 2e Task 5, E12): two plain
//! HTTP stubs on 127.0.0.1, one answering as `api.github.com` and one as
//! `codeload.github.com`, and a connector that dials them by host name and
//! records every host it is asked for. No test reaches the network.
//!
//! The stubs are std threads, so a test server can be built outside a
//! tokio runtime. Each records every request it gets (its target and
//! headers), so a test can say what was sent where.
#![allow(dead_code)]

use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use trainer::courses::github::{GithubHooks, API_HOST, CODELOAD_HOST};
use trainer::courses::https::{Connecting, Connector, Io};

use crate::zips::{zip_courses, Entry, Files};

/// One request a stub got.
#[derive(Clone, Debug)]
pub struct Seen {
    /// Which stub got it: `api.github.com` or `codeload.github.com`.
    pub stub: String,
    pub method: String,
    /// The path and query.
    pub target: String,
    pub headers: Vec<(String, String)>,
}

impl Seen {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// What a stub answers.
#[derive(Clone, Debug)]
pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub framing: Framing,
}

/// How a reply's body is sent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Framing {
    /// With `Content-Length`, at once.
    #[default]
    Length,
    /// `Transfer-Encoding: chunked`, no length declared.
    Chunked,
    /// No length at all: the body runs until the connection closes.
    UntilClose,
    /// A declared length, then one byte every `every`: a slow drip.
    Drip(Duration),
}

/// Holds requests at a stub until released; counts those it holds.
#[derive(Default)]
pub struct Stall {
    entered: Mutex<usize>,
    open: Mutex<bool>,
    cv: std::sync::Condvar,
}

impl Stall {
    fn hold(&self) {
        *self.entered.lock().unwrap() += 1;
        let mut open = self.open.lock().unwrap();
        while !*open {
            open = self.cv.wait(open).unwrap();
        }
    }

    /// How many requests it has held.
    pub fn entered(&self) -> usize {
        *self.entered.lock().unwrap()
    }

    pub fn release(&self) {
        *self.open.lock().unwrap() = true;
        self.cv.notify_all();
    }
}

impl Reply {
    pub fn new(status: u16, body: impl Into<Vec<u8>>) -> Self {
        Reply {
            status,
            headers: Vec::new(),
            body: body.into(),
            framing: Framing::Length,
        }
    }

    pub fn framed(mut self, f: Framing) -> Self {
        self.framing = f;
        self
    }

    pub fn header(mut self, k: &str, v: &str) -> Self {
        self.headers.push((k.to_string(), v.to_string()));
        self
    }
}

pub type Handler = Arc<dyn Fn(&Seen) -> Reply + Send + Sync>;

/// A plain HTTP/1.1 stub, one connection per request.
pub struct Stub {
    pub addr: SocketAddr,
    pub seen: Arc<Mutex<Vec<Seen>>>,
}

fn read_head(s: &mut TcpStream) -> io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
        let n = s.read(&mut chunk)?;
        if n == 0 || buf.len() > 64 * 1024 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
    }
    Ok(buf)
}

/// Parses a request head into a [`Seen`].
pub fn parse_head(stub: &str, head: &[u8]) -> Option<Seen> {
    let text = String::from_utf8_lossy(head);
    let mut lines = text.split("\r\n");
    let mut first = lines.next()?.split(' ');
    let method = first.next()?.to_string();
    let target = first.next()?.to_string();
    let mut headers = Vec::new();
    for l in lines {
        if l.is_empty() {
            break;
        }
        if let Some((k, v)) = l.split_once(':') {
            headers.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    Some(Seen {
        stub: stub.to_string(),
        method,
        target,
        headers,
    })
}

/// A response's bytes.
pub fn render(r: &Reply) -> Vec<u8> {
    let mut out = format!(
        "HTTP/1.1 {} Stub\r\nContent-Length: {}\r\nConnection: close\r\n",
        r.status,
        r.body.len()
    )
    .into_bytes();
    for (k, v) in &r.headers {
        out.extend_from_slice(format!("{k}: {v}\r\n").as_bytes());
    }
    out.extend_from_slice(b"\r\n");
    out.extend_from_slice(&r.body);
    out
}

/// Writes `r` with its framing.
fn write_reply(s: &mut TcpStream, r: &Reply) {
    let head = |len: Option<usize>, extra: &str| {
        let mut out = format!("HTTP/1.1 {} Stub\r\nConnection: close\r\n{extra}", r.status);
        if let Some(n) = len {
            out.push_str(&format!("Content-Length: {n}\r\n"));
        }
        for (k, v) in &r.headers {
            out.push_str(&format!("{k}: {v}\r\n"));
        }
        out.push_str("\r\n");
        out.into_bytes()
    };
    match r.framing {
        Framing::Length => {
            let _ = s.write_all(&render(r));
        }
        Framing::Chunked => {
            let _ = s.write_all(&head(None, "Transfer-Encoding: chunked\r\n"));
            for c in r.body.chunks(256) {
                let _ = s.write_all(format!("{:x}\r\n", c.len()).as_bytes());
                let _ = s.write_all(c);
                let _ = s.write_all(b"\r\n");
            }
            let _ = s.write_all(b"0\r\n\r\n");
        }
        Framing::UntilClose => {
            let _ = s.write_all(&head(None, ""));
            let _ = s.write_all(&r.body);
        }
        Framing::Drip(every) => {
            let _ = s.write_all(&head(Some(r.body.len()), ""));
            for b in &r.body {
                if s.write_all(&[*b]).is_err() {
                    return;
                }
                let _ = s.flush();
                std::thread::sleep(every);
            }
        }
    }
}

/// Serves `handler` as the stub named `stub` on a free local port.
pub fn serve(stub: &str, handler: Handler) -> Stub {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let (name, log) = (stub.to_string(), seen.clone());
    std::thread::spawn(move || {
        for conn in listener.incoming() {
            let Ok(mut s) = conn else { continue };
            let (name, log, handler) = (name.clone(), log.clone(), handler.clone());
            std::thread::spawn(move || {
                let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
                let Ok(head) = read_head(&mut s) else { return };
                let Some(req) = parse_head(&name, &head) else {
                    return;
                };
                log.lock().unwrap().push(req.clone());
                let reply = handler(&req);
                write_reply(&mut s, &reply);
                let _ = s.flush();
                let _ = s.shutdown(std::net::Shutdown::Both);
            });
        }
    });
    Stub { addr, seen }
}

/// Dials each stubbed host name's stub over plain TCP; any other host is
/// refused. Records every host it is asked for.
pub struct StubConnector {
    pub map: HashMap<String, SocketAddr>,
    pub asked: Arc<Mutex<Vec<String>>>,
}

impl Connector for StubConnector {
    fn connect(&self, host: &str, _port: u16) -> Connecting {
        self.asked.lock().unwrap().push(host.to_string());
        let addr = self.map.get(host).copied();
        Box::pin(async move {
            let Some(a) = addr else {
                return Err(io::Error::new(
                    io::ErrorKind::ConnectionRefused,
                    "not a stubbed host",
                ));
            };
            let s = tokio::net::TcpStream::connect(a).await?;
            Ok(Box::new(s) as Box<dyn Io>)
        })
    }
}

/// A repository the fake serves.
#[derive(Clone, Debug)]
pub struct FakeRepo {
    pub owner: String,
    pub repo: String,
    /// The token the API host wants, if the repository is private.
    pub token: Option<String>,
    /// What every ref resolves to.
    pub sha: String,
    pub zip: Vec<u8>,
}

/// What the fake's API host does instead of answering as GitHub.
#[derive(Default)]
pub struct Overrides {
    /// Every API request gets this.
    pub api: Option<Reply>,
    /// The zipball redirect goes here instead of codeload.
    pub location: Option<String>,
    /// Every codeload request gets this.
    pub codeload: Option<Reply>,
    /// API requests wait here until it is released.
    pub stall_api: Option<Arc<Stall>>,
}

/// The two stubs and what they serve.
pub struct FakeGithub {
    pub api: Stub,
    pub codeload: Stub,
    pub asked: Arc<Mutex<Vec<String>>>,
    pub repos: Arc<Mutex<Vec<FakeRepo>>>,
    pub overrides: Arc<Mutex<Overrides>>,
}

/// The query token codeload's redirect carries, as GitHub's does.
pub const CODELOAD_QUERY_TOKEN: &str = "CODELOADQUERYTOKEN0123";

fn find<'a>(repos: &'a [FakeRepo], owner: &str, repo: &str) -> Option<&'a FakeRepo> {
    repos
        .iter()
        .find(|r| r.owner.eq_ignore_ascii_case(owner) && r.repo.eq_ignore_ascii_case(repo))
}

fn not_found() -> Reply {
    Reply::new(404, r#"{"message":"Not Found"}"#).header("Content-Type", "application/json")
}

impl FakeGithub {
    pub fn new() -> Self {
        let repos: Arc<Mutex<Vec<FakeRepo>>> = Arc::default();
        let overrides: Arc<Mutex<Overrides>> = Arc::default();
        let api = {
            let (repos, overrides) = (repos.clone(), overrides.clone());
            serve(
                API_HOST,
                Arc::new(move |req: &Seen| {
                    let stall = overrides.lock().unwrap().stall_api.clone();
                    if let Some(st) = stall {
                        st.hold();
                    }
                    let o = overrides.lock().unwrap();
                    if let Some(r) = &o.api {
                        return r.clone();
                    }
                    let parts: Vec<&str> = req.target.split('/').collect();
                    // ["", "repos", owner, repo, kind, rest...]
                    if parts.len() < 6 || parts[1] != "repos" {
                        return not_found();
                    }
                    let repos = repos.lock().unwrap();
                    let Some(r) = find(&repos, parts[2], parts[3]) else {
                        return not_found();
                    };
                    if let Some(t) = &r.token {
                        if req.header("authorization") != Some(&format!("Bearer {t}")) {
                            return not_found();
                        }
                    }
                    match parts[4] {
                        "commits" => Reply::new(200, r.sha.clone()),
                        "zipball" if parts[5] == r.sha => {
                            let location = o.location.clone().unwrap_or_else(|| {
                                let q = if r.token.is_some() {
                                    format!("?token={CODELOAD_QUERY_TOKEN}")
                                } else {
                                    String::new()
                                };
                                format!(
                                    "https://codeload.github.com/{}/{}/legacy.zip/{}{q}",
                                    r.owner, r.repo, r.sha
                                )
                            });
                            Reply::new(302, "").header("Location", &location)
                        }
                        _ => not_found(),
                    }
                }),
            )
        };
        let codeload = {
            let (repos, overrides) = (repos.clone(), overrides.clone());
            serve(
                CODELOAD_HOST,
                Arc::new(move |req: &Seen| {
                    if let Some(r) = &overrides.lock().unwrap().codeload {
                        return r.clone();
                    }
                    let path = req.target.split('?').next().unwrap_or("");
                    let parts: Vec<&str> = path.split('/').collect();
                    // ["", owner, repo, "legacy.zip", sha]
                    if parts.len() != 5 || parts[3] != "legacy.zip" {
                        return not_found();
                    }
                    let repos = repos.lock().unwrap();
                    match find(&repos, parts[1], parts[2]) {
                        Some(r) if r.sha == parts[4] => {
                            Reply::new(200, r.zip.clone()).header("Content-Type", "application/zip")
                        }
                        _ => not_found(),
                    }
                }),
            )
        };
        FakeGithub {
            api,
            codeload,
            asked: Arc::default(),
            repos,
            overrides,
        }
    }

    /// The hooks reaching this fake, with short timeouts.
    pub fn hooks(&self) -> GithubHooks {
        let mut map = HashMap::new();
        map.insert(API_HOST.to_string(), self.api.addr);
        map.insert(CODELOAD_HOST.to_string(), self.codeload.addr);
        GithubHooks {
            connect_timeout: Duration::from_secs(5),
            total_timeout: Duration::from_secs(20),
            ..GithubHooks::with_connector(Arc::new(StubConnector {
                map,
                asked: self.asked.clone(),
            }))
        }
    }

    pub fn add(&self, repo: FakeRepo) {
        self.repos.lock().unwrap().push(repo);
    }

    /// Every request either stub got, in order per stub.
    pub fn seen(&self) -> Vec<Seen> {
        let mut all = self.api.seen.lock().unwrap().clone();
        all.extend(self.codeload.seen.lock().unwrap().iter().cloned());
        all
    }

    pub fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }

    pub fn set(&self, f: impl FnOnce(&mut Overrides)) {
        f(&mut self.overrides.lock().unwrap());
    }
}

/// A fake commit SHA from `seed`.
pub fn sha(seed: char) -> String {
    std::iter::repeat_n(seed, 40).collect()
}

/// A zipball as GitHub makes one: everything under
/// `<owner>-<repo>-<short sha>/`, a README at its top and each course
/// under `modules/<id>/`, then `extra` (names inside the wrapper).
pub fn zipball(
    owner: &str,
    repo: &str,
    sha: &str,
    courses: &[(&str, &Files)],
    extra: &[Entry<'_>],
) -> Vec<u8> {
    let wrapper = format!("{owner}-{repo}-{}/", &sha[..7]);
    let prefixes: Vec<String> = courses
        .iter()
        .map(|(id, _)| format!("{wrapper}modules/{id}/"))
        .collect();
    let with_prefix: Vec<(&str, &Files)> = prefixes
        .iter()
        .zip(courses)
        .map(|(p, (_, f))| (p.as_str(), *f))
        .collect();
    let readme = format!("{wrapper}README.md");
    let names: Vec<String> = extra
        .iter()
        .map(|e| match e {
            Entry::File(n, _) | Entry::Dir(n) | Entry::Link(n, _) => format!("{wrapper}{n}"),
        })
        .collect();
    let mut all: Vec<Entry<'_>> = vec![Entry::File(&readme, b"# A course library\n")];
    for (e, n) in extra.iter().zip(&names) {
        all.push(match e {
            Entry::File(_, b) => Entry::File(n, b),
            Entry::Dir(_) => Entry::Dir(n),
            Entry::Link(_, t) => Entry::Link(n, t),
        });
    }
    zip_courses(&with_prefix, &all)
}
