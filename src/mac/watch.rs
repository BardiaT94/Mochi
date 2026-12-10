//! macOS: live folder updates through kqueue, coalesced as on Linux. Each shown folder is
//! opened for events only (O_EVTONLY, so a drive can still be ejected) and watched for
//! writes, renames and deletes: a file added, removed or renamed in it. A file whose
//! contents change in place does not change its folder, so `changed_files` stays empty
//! (Linux's inotify names them).

use std::collections::{HashMap, HashSet};
use std::ffi::CString;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::compat::ffi::OsStrExt;

const NOTES: u32 = libc::NOTE_WRITE | libc::NOTE_DELETE | libc::NOTE_RENAME | libc::NOTE_ATTRIB | libc::NOTE_EXTEND | libc::NOTE_LINK;

pub struct Watch {
    kq: Option<Arc<OwnedFd>>,
    /// Written on drop: ends the thread's wait.
    stop: Option<OwnedFd>,
    by_fd: Arc<Mutex<HashMap<i32, PathBuf>>>,
    by_path: HashMap<PathBuf, OwnedFd>,
    rx: Receiver<PathBuf>,
    /// Directory -> time of first unprocessed change.
    dirty: HashMap<PathBuf, Instant>,
    pub changed_files: Vec<PathBuf>,
}

fn change(kq: i32, ident: usize, filter: i16, flags: u16, fflags: u32) -> bool {
    let ev = libc::kevent { ident, filter, flags, fflags, data: 0, udata: std::ptr::null_mut() };
    unsafe { libc::kevent(kq, &ev, 1, std::ptr::null_mut(), 0, std::ptr::null()) == 0 }
}

impl Watch {
    pub fn new(ctx: egui::Context) -> Watch {
        let by_fd: Arc<Mutex<HashMap<i32, PathBuf>>> = Arc::default();
        let (tx, rx) = channel();
        let mut w = Watch { kq: None, stop: None, by_fd: by_fd.clone(), by_path: HashMap::new(), rx, dirty: HashMap::new(), changed_files: vec![] };
        let kq = unsafe { libc::kqueue() };
        if kq < 0 {
            return w;
        }
        let kq = Arc::new(unsafe { OwnedFd::from_raw_fd(kq) });
        let mut p = [0; 2];
        if unsafe { crate::compat::lx::pipe2(p.as_mut_ptr(), libc::O_CLOEXEC) } != 0 {
            return w;
        }
        let (rd, wr) = unsafe { (OwnedFd::from_raw_fd(p[0]), OwnedFd::from_raw_fd(p[1])) };
        if !change(kq.as_raw_fd(), rd.as_raw_fd() as usize, libc::EVFILT_READ, libc::EV_ADD, 0) {
            return w;
        }
        let k2 = kq.clone();
        let spawned = std::thread::Builder::new().name("watch".into()).spawn(move || {
            let _rd = rd;
            let mut evs: [libc::kevent; 32] = unsafe { std::mem::zeroed() };
            loop {
                let n = unsafe { libc::kevent(k2.as_raw_fd(), std::ptr::null(), 0, evs.as_mut_ptr(), evs.len() as i32, std::ptr::null()) };
                if n < 0 {
                    if std::io::Error::last_os_error().raw_os_error() == Some(libc::EINTR) {
                        continue;
                    }
                    return;
                }
                let mut any = false;
                for ev in &evs[..n as usize] {
                    if ev.filter == libc::EVFILT_READ {
                        return;
                    }
                    let Some(dir) = by_fd.lock().unwrap_or_else(|e| e.into_inner()).get(&(ev.ident as i32)).cloned() else { continue };
                    if tx.send(dir).is_err() {
                        return;
                    }
                    any = true;
                }
                if any {
                    ctx.request_repaint_after(Duration::from_millis(120));
                }
            }
        });
        if spawned.is_ok() {
            w.kq = Some(kq);
            w.stop = Some(wr);
        }
        w
    }

    /// Make the set of watched dirs equal to `want`.
    pub fn sync(&mut self, want: &HashSet<PathBuf>) {
        let Some(kq) = self.kq.clone() else { return };
        let gone: Vec<PathBuf> = self.by_path.keys().filter(|p| !want.contains(*p)).cloned().collect();
        for p in gone {
            // Closing the descriptor takes its events off the queue.
            if let Some(fd) = self.by_path.remove(&p) {
                self.by_fd.lock().unwrap_or_else(|e| e.into_inner()).remove(&fd.as_raw_fd());
            }
        }
        for p in want {
            if self.by_path.contains_key(p) {
                continue;
            }
            let Ok(c) = CString::new(p.as_os_str().as_bytes()) else { continue };
            let fd = unsafe { libc::open(c.as_ptr(), libc::O_EVTONLY | libc::O_CLOEXEC) };
            if fd < 0 {
                continue;
            }
            let fd = unsafe { OwnedFd::from_raw_fd(fd) };
            self.by_fd.lock().unwrap_or_else(|e| e.into_inner()).insert(fd.as_raw_fd(), p.clone());
            if change(kq.as_raw_fd(), fd.as_raw_fd() as usize, libc::EVFILT_VNODE, libc::EV_ADD | libc::EV_CLEAR, NOTES) {
                self.by_path.insert(p.clone(), fd);
            } else {
                self.by_fd.lock().unwrap_or_else(|e| e.into_inner()).remove(&fd.as_raw_fd());
            }
        }
    }

    /// Returns directories whose contents changed and have settled (debounced).
    pub fn poll(&mut self) -> Vec<PathBuf> {
        while let Ok(dir) = self.rx.try_recv() {
            self.dirty.entry(dir).or_insert_with(Instant::now);
        }
        let now = Instant::now();
        let ready: Vec<PathBuf> = self.dirty.iter().filter(|(_, t)| now.duration_since(**t) >= Duration::from_millis(100)).map(|(p, _)| p.clone()).collect();
        for p in &ready {
            self.dirty.remove(p);
        }
        ready
    }

    pub fn has_pending(&self) -> bool {
        !self.dirty.is_empty()
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        if let Some(w) = &self.stop {
            unsafe { libc::write(w.as_raw_fd(), b"x".as_ptr().cast(), 1) };
        }
    }
}
