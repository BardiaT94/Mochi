//! One Maia per desktop session: a second launch hands its folders to the window that is
//! already open, which shows them as new tabs, and exits. The first launch listens on a
//! socket in the runtime directory. Records are `kind\0value\0`, so any file name works.

use std::io::{Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::Duration;

/// What a later launch asked for.
#[derive(Debug, PartialEq)]
pub enum Request {
    /// Show these folders (and files, in their folder) as new tabs.
    Open(Vec<PathBuf>),
    /// Launched without paths: bring the window forward.
    Focus,
    /// Show these in their folders, selected ("Show in folder" from another app).
    Show(Vec<PathBuf>),
    /// Show these files' properties.
    Properties(Vec<PathBuf>),
}

/// The socket for this session (one per display, so two sessions of one user are apart).
pub fn socket_path() -> PathBuf {
    let uid = unsafe { libc::getuid() };
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let display = std::env::var("WAYLAND_DISPLAY").or_else(|_| std::env::var("DISPLAY")).unwrap_or_default().replace('/', "_");
    dir.join(format!("{}-{uid}-{display}.sock", crate::mochi::BIN))
}

/// Hand `paths` to the Maia listening at `sock`, with the activation token this launch
/// was given. True when it took them.
pub fn forward_to(sock: &Path, paths: &[PathBuf]) -> bool {
    forward_with(sock, &if paths.is_empty() { Request::Focus } else { Request::Open(paths.to_vec()) }, launch_token().as_deref())
}

/// The token the program that started this launch handed it to bring a window forward
/// with (Wayland's xdg-activation, X11's startup notification).
pub fn launch_token() -> Option<String> {
    ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"].iter().find_map(|k| std::env::var(k).ok().filter(|t| !t.is_empty()))
}

/// The newest token a request came with, until the window uses it to come forward.
static TOKEN: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

pub fn set_token(t: Option<String>) {
    if let Some(t) = t.filter(|t| !t.is_empty()) {
        *TOKEN.lock().unwrap_or_else(|e| e.into_inner()) = Some(t);
    }
}

pub fn take_token() -> Option<String> {
    TOKEN.lock().unwrap_or_else(|e| e.into_inner()).take()
}

/// The `token` record of a message, if it has one.
pub fn token_of(msg: &[u8]) -> Option<String> {
    let mut it = msg.split(|b| *b == 0);
    while let Some(kind) = it.next() {
        if kind.is_empty() {
            continue;
        }
        let value = it.next()?;
        if kind == b"token" && !value.is_empty() {
            return Some(String::from_utf8_lossy(value).into_owned());
        }
    }
    None
}

/// A request as the socket carries it: kind and value pairs, each ended by a nul.
pub fn encode(r: &Request) -> Vec<u8> {
    let (kind, paths): (&[u8], &[PathBuf]) = match r {
        Request::Focus => return b"focus\0\0".to_vec(),
        Request::Open(p) => (b"open", p),
        Request::Show(p) => (b"show", p),
        Request::Properties(p) => (b"props", p),
    };
    let mut msg = vec![];
    for p in paths {
        msg.extend_from_slice(kind);
        msg.push(0);
        msg.extend_from_slice(p.as_os_str().as_bytes());
        msg.push(0);
    }
    msg
}

/// Hand `r` to the Maia listening at `sock`. True when it took it.
pub fn forward(sock: &Path, r: &Request) -> bool {
    forward_with(sock, r, None)
}

/// `forward`, with a token for the window to come forward with.
pub fn forward_with(sock: &Path, r: &Request, token: Option<&str>) -> bool {
    let Ok(mut s) = UnixStream::connect(sock) else { return false };
    let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(2)));
    let mut msg = vec![];
    // Ahead of the request: a window that reads it has the token before it acts.
    if let Some(t) = token.filter(|t| !t.is_empty() && !t.contains('\0')) {
        msg.extend_from_slice(b"token\0");
        msg.extend_from_slice(t.as_bytes());
        msg.push(0);
    }
    msg.extend(encode(r));
    if s.write_all(&msg).is_err() || s.shutdown(std::net::Shutdown::Write).is_err() {
        return false;
    }
    let mut reply = [0u8; 2];
    s.read_exact(&mut reply).is_ok() && &reply == b"ok"
}

/// Become the listening instance at `sock`: a socket nobody answers on is left over from
/// a crash and is replaced. None when another Maia already listens there.
pub fn claim_at(sock: &Path) -> Option<UnixListener> {
    match UnixListener::bind(sock) {
        Ok(l) => Some(l),
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
            if UnixStream::connect(sock).is_ok() {
                return None;
            }
            std::fs::remove_file(sock).ok()?;
            UnixListener::bind(sock).ok()
        }
        Err(_) => None,
    }
}

pub fn parse(msg: &[u8]) -> Option<Request> {
    let mut it = msg.split(|b| *b == 0);
    let mut paths = vec![];
    // The kind the paths came under; one message carries one kind.
    let mut as_kind: &[u8] = b"open";
    let mut focus = false;
    while let Some(kind) = it.next() {
        if kind.is_empty() {
            continue;
        }
        let value = it.next()?;
        match kind {
            b"open" | b"show" | b"props" if !value.is_empty() => {
                as_kind = kind;
                paths.push(PathBuf::from(std::ffi::OsStr::from_bytes(value)));
            }
            b"focus" => focus = true,
            _ => {}
        }
    }
    if !paths.is_empty() {
        Some(match as_kind {
            b"show" => Request::Show(paths),
            b"props" => Request::Properties(paths),
            _ => Request::Open(paths),
        })
    } else if focus {
        Some(Request::Focus)
    } else {
        None
    }
}

/// Answer later launches on a worker thread until the listener goes away.
pub fn serve(listener: UnixListener, tx: Sender<Request>, wake: impl Fn() + Send + 'static) {
    std::thread::spawn(move || {
        for conn in listener.incoming() {
            let Ok(mut s) = conn else { continue };
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            let mut msg = vec![];
            // A client that never finishes its message must not hold the next one up.
            if Read::by_ref(&mut s).take(1 << 20).read_to_end(&mut msg).is_err() {
                continue;
            }
            if let Some(r) = parse(&msg) {
                set_token(token_of(&msg));
                if tx.send(r).is_err() {
                    return;
                }
                wake();
                let _ = s.write_all(b"ok");
            }
        }
    });
}
