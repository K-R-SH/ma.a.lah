//! Fetching one module's zip into a file, with progress, a size limit and a way to stop.
//!
//! The network is read on its own thread. A read that hangs cannot be interrupted, so a cancel
//! returns at once and leaves that thread to end by its time limit; the part file is deleted by
//! whoever last holds it.

use crate::cleanup;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Fetch;
use crate::error::{Error, ErrorCode, Result};

/// The largest package the app downloads, counted on the bytes received.
pub(super) const MAX_BYTES: u64 = 2 << 30;
/// How often progress is told, in bytes.
const STEP: u64 = 256 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub module: String,
    #[ts(type = "number")]
    pub received: u64,
    /// The size of the package, when the server says it.
    #[ts(type = "number | null")]
    pub total: Option<u64>,
}

/// A downloaded file, deleted when dropped.
#[derive(Debug)]
pub(super) struct Part(pub PathBuf);

impl Drop for Part {
    fn drop(&mut self) {
        cleanup::report("remove a file", fs::remove_file(&self.0));
    }
}

enum Message {
    Progress(u64, Option<u64>),
    Ended(Result<Part>),
}

pub(super) fn cancelled() -> Error {
    Error::new(ErrorCode::DownloadCancelled, "The download was cancelled.")
}

fn failed(why: impl std::fmt::Display) -> Error {
    Error::new(
        ErrorCode::DownloadFailed,
        format!("The download did not finish: {why}."),
    )
}

/// Download `url` into the file `to`. `progress` is told the bytes received and the total.
pub(super) fn fetch_to(
    fetch: Arc<dyn Fetch>,
    url: String,
    to: PathBuf,
    cancel: &Arc<AtomicBool>,
    max_bytes: u64,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<Part> {
    let (tell, told) = mpsc::channel();
    let stop = cancel.clone();
    std::thread::spawn(move || {
        let ended = read(&*fetch, &url, to, &stop, max_bytes, &tell);
        // Nobody listens after a cancel: the message is dropped, and the file with it.
        drop(tell.send(Message::Ended(ended))); // nobody left to tell
    });
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(cancelled());
        }
        match told.recv_timeout(Duration::from_millis(50)) {
            Ok(Message::Progress(received, total)) => progress(received, total),
            Ok(Message::Ended(ended)) => return ended,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Err(failed("the reader stopped")),
        }
    }
}

fn read(
    fetch: &dyn Fetch,
    url: &str,
    to: PathBuf,
    cancel: &AtomicBool,
    max_bytes: u64,
    tell: &Sender<Message>,
) -> Result<Part> {
    let too_large = || Error::new(ErrorCode::TooLarge, "The module is too large to download.");
    let response = fetch.get(url)?;
    let total = response.length;
    if total.is_some_and(|t| t > max_bytes) {
        return Err(too_large());
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(cancelled());
    }
    let mut file = File::create(&to).map_err(|e| Error::io("create the download file", e))?;
    let part = Part(to);
    let mut body = response.body;
    let mut buf = vec![0u8; 64 * 1024];
    let (mut received, mut told) = (0u64, 0u64);
    drop(tell.send(Message::Progress(0, total))); // nobody left to tell
    loop {
        let n = body.read(&mut buf).map_err(failed)?;
        if cancel.load(Ordering::Relaxed) {
            return Err(cancelled());
        }
        if n == 0 {
            break;
        }
        received += n as u64;
        if received > max_bytes {
            return Err(too_large());
        }
        file.write_all(buf.get(..n).unwrap_or_default())
            .map_err(|e| Error::io("write the download file", e))?;
        if received - told >= STEP {
            told = received;
            drop(tell.send(Message::Progress(received, total))); // nobody left to tell
        }
    }
    if total.is_some_and(|t| t != received) {
        return Err(failed("the connection was lost"));
    }
    drop(tell.send(Message::Progress(received, total))); // nobody left to tell
    Ok(part)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;
    use crate::repository::Response;

    struct Bytes(usize, Option<u64>);

    impl Fetch for Bytes {
        fn get(&self, _: &str) -> Result<Response> {
            Ok(Response {
                length: self.1,
                body: Box::new(Cursor::new(vec![7; self.0])),
            })
        }
    }

    fn run(fetch: Bytes, max: u64) -> (Result<Part>, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let got = fetch_to(
            Arc::new(fetch),
            "u".into(),
            dir.path().join("m.part"),
            &Arc::new(AtomicBool::new(false)),
            max,
            &mut |_, _| {},
        );
        (got, dir)
    }

    #[test]
    fn the_size_limit_and_a_short_body_are_refused_and_leave_no_file() {
        for (fetch, code) in [
            (Bytes(2000, None), ErrorCode::TooLarge),
            (Bytes(10, Some(2000)), ErrorCode::TooLarge),
            (Bytes(10, Some(20)), ErrorCode::DownloadFailed),
        ] {
            let (got, dir) = run(fetch, 1000);
            assert_eq!(got.unwrap_err().code, code);
            assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
        }
        let (got, dir) = run(Bytes(1000, Some(1000)), 1000);
        let part = got.unwrap();
        assert_eq!(fs::read(&part.0).unwrap().len(), 1000);
        drop(part);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }
}
