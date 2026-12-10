//! macOS: following a file as it grows (a log being written). A worker looks at the file
//! a few times a second, reads what was appended and hands it over. A file that is
//! truncated or replaced (rotated) is read again from its last megabyte. Dropping the
//! `Tail` ends the worker.

use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::compat::fs::MetadataExt;

/// Read again from at most this far before the end, after a reset.
pub const TAIL: u64 = 1 << 20;
/// What waits to be taken: past this the oldest goes (the view shows the newest).
const PENDING: usize = 8 << 20;

#[derive(Default)]
struct Got {
    data: Vec<u8>,
    /// What was shown before is no longer the file's start: start over with `data`.
    reset: bool,
}

pub struct Tail {
    got: Arc<Mutex<Got>>,
    stop: Arc<AtomicBool>,
}

impl Drop for Tail {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

impl Tail {
    /// Follow `path` from byte `from` (None: from its last megabyte, as a reset).
    pub fn start(path: PathBuf, from: Option<u64>, ctx: egui::Context) -> Option<Tail> {
        let got = Arc::new(Mutex::new(Got::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let (g2, s2) = (got.clone(), stop.clone());
        std::thread::Builder::new().name("follow".into()).spawn(move || follow(path, from, g2, s2, ctx)).ok()?;
        Some(Tail { got, stop })
    }

    /// What arrived since last asked: (start over, bytes).
    pub fn take(&self) -> Option<(bool, Vec<u8>)> {
        let mut g = self.got.lock().unwrap_or_else(|e| e.into_inner());
        if g.data.is_empty() && !g.reset {
            return None;
        }
        let reset = std::mem::take(&mut g.reset);
        Some((reset, std::mem::take(&mut g.data)))
    }
}

fn follow(path: PathBuf, from: Option<u64>, got: Arc<Mutex<Got>>, stop: Arc<AtomicBool>, ctx: egui::Context) {
    let (mut pos, mut ino) = (from.unwrap_or(u64::MAX), 0u64);
    if let Ok(m) = std::fs::metadata(&path) {
        ino = m.ino();
    }
    let mut first = true;
    loop {
        if !first {
            std::thread::sleep(Duration::from_millis(250));
        }
        first = false;
        if stop.load(Ordering::Acquire) {
            return;
        }
        let Ok(m) = std::fs::metadata(&path) else { continue };
        let len = m.len();
        let reset = pos == u64::MAX || m.ino() != ino || len < pos;
        if reset {
            ino = m.ino();
            pos = len.saturating_sub(TAIL);
        }
        if len <= pos && !reset {
            continue;
        }
        let Ok(mut f) = std::fs::File::open(&path) else { continue };
        if f.seek(SeekFrom::Start(pos)).is_err() {
            continue;
        }
        let mut data = vec![];
        let want = (len - pos).min(PENDING as u64);
        if f.take(want).read_to_end(&mut data).is_err() {
            continue;
        }
        // Read from the middle of the file: the first, partial line goes.
        if reset && pos > 0 {
            let cut = data.iter().position(|&b| b == b'\n').map_or(data.len(), |p| p + 1);
            data.drain(..cut);
        }
        pos += want;
        {
            let mut g = got.lock().unwrap_or_else(|e| e.into_inner());
            if reset {
                g.data.clear();
                g.reset = true;
            }
            g.data.extend_from_slice(&data);
            if g.data.len() > PENDING {
                let over = g.data.len() - PENDING;
                let cut = g.data[over..].iter().position(|&b| b == b'\n').map_or(over, |p| over + p + 1);
                g.data.drain(..cut);
                g.reset = true;
            }
        }
        ctx.request_repaint();
    }
}
