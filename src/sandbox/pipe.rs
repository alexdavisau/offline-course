//! The guest's stdout and stderr: keep the first `cap` bytes, drop the rest
//! and remember that something was dropped.
//!
//! wasmtime's stock `MemoryOutputPipe` reports "closed" once it is full, and
//! the guest then sees `EIO` (Task 1: a 3 MiB write raised `OSError: [Errno 29]
//! I/O error`). That would turn a long print into a crash, so this stream
//! accepts every write, as the local app's capped pipe reader does.
//!
//! It implements `OutputStream` itself, so a guest write lands in the buffer
//! in the same host call. The default adapter over `AsyncWrite` hands each
//! write to a background task, which made every small write cost about
//! 20 µs, and it could still hold the last bytes when a run was stopped.

use std::io;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard};
use std::task::{Context, Poll};

use tokio::io::AsyncWrite;
use wasmtime_wasi::cli::{IsTerminal, StdoutStream};
use wasmtime_wasi::p2::{OutputStream, Pollable, StreamResult};
use wasmtime_wasi_io::bytes::Bytes;

#[derive(Default)]
struct Captured {
    kept: Vec<u8>,
    truncated: bool,
}

/// One capped output stream. Clones share the same buffer, so the run keeps
/// one handle and gives another to the WASI context.
#[derive(Clone)]
pub(crate) struct CappedPipe {
    cap: usize,
    inner: Arc<Mutex<Captured>>,
}

impl CappedPipe {
    pub(crate) fn new(cap: usize) -> Self {
        Self {
            cap,
            inner: Arc::new(Mutex::new(Captured::default())),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Captured> {
        // A poisoned lock still holds bytes that were written in full.
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn push(&self, buf: &[u8]) {
        let mut c = self.lock();
        let room = self.cap.saturating_sub(c.kept.len());
        if buf.len() > room {
            c.truncated = true;
        }
        let n = buf.len().min(room);
        c.kept.extend_from_slice(&buf[..n]);
    }

    /// What was kept, and whether anything was dropped.
    pub(crate) fn take(&self) -> (Vec<u8>, bool) {
        let mut c = self.lock();
        (std::mem::take(&mut c.kept), c.truncated)
    }
}

impl IsTerminal for CappedPipe {
    fn is_terminal(&self) -> bool {
        false
    }
}

impl StdoutStream for CappedPipe {
    // preview1's `fd_write` goes through this one.
    fn p2_stream(&self) -> Box<dyn OutputStream> {
        Box::new(self.clone())
    }

    fn async_stream(&self) -> Box<dyn AsyncWrite + Send + Sync> {
        Box::new(self.clone())
    }
}

#[wasmtime_wasi::async_trait]
impl Pollable for CappedPipe {
    async fn ready(&mut self) {}
}

impl OutputStream for CappedPipe {
    fn write(&mut self, bytes: Bytes) -> StreamResult<()> {
        self.push(&bytes);
        Ok(())
    }

    fn flush(&mut self) -> StreamResult<()> {
        Ok(())
    }

    fn check_write(&mut self) -> StreamResult<usize> {
        // Always ready: what doesn't fit is dropped in `write`.
        Ok(1 << 20)
    }
}

impl AsyncWrite for CappedPipe {
    fn poll_write(
        self: Pin<&mut Self>,
        _cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        self.push(buf);
        // Report every byte as written: the excess is dropped, not refused.
        Poll::Ready(Ok(buf.len()))
    }

    fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_first_bytes_and_flags_the_rest() {
        let p = CappedPipe::new(4);
        p.push(b"ab");
        p.push(b"cdef");
        p.push(b"gh");
        assert_eq!(p.take(), (b"abcd".to_vec(), true));
    }

    #[test]
    fn exactly_full_is_not_truncated() {
        let p = CappedPipe::new(4);
        p.push(b"abcd");
        p.push(b"");
        assert_eq!(p.take(), (b"abcd".to_vec(), false));
    }
}
