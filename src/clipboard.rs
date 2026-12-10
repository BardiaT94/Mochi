//! System clipboard: text for egui, plus file lists that interoperate with other
//! file managers (text/uri-list, x-special/gnome-copied-files, KDE cut marker).
//! Wayland uses our own wl_data_device client, X11 our own selection owner (xclip.rs),
//! Windows the system clipboard and the shell's drag (win/wlclip.rs), macOS the general
//! pasteboard (mac/wlclip.rs).

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

pub fn path_to_uri(p: &std::path::Path) -> String {
    let mut s = String::from("file://");
    for b in p.as_os_str().as_encoded_bytes() {
        let c = *b;
        if c.is_ascii_alphanumeric() || b"/-_.~".contains(&c) {
            s.push(c as char);
        } else {
            s.push_str(&format!("%{c:02X}"));
        }
    }
    s
}

/// The local path a `file://` URI names. One naming another host (`file://server/x`), or
/// no absolute path at all (`file://--uninstall`), names nothing here.
pub fn uri_to_path(u: &str) -> Option<PathBuf> {
    let rest = u.trim().strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    if !rest.starts_with('/') {
        return None;
    }
    Some(percent_decoded(rest))
}

/// `%XX` escapes turned back into the bytes they stand for; anything else as it is.
pub fn percent_decoded(rest: &str) -> PathBuf {
    let bytes = rest.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() && bytes[i + 1].is_ascii_hexdigit() && bytes[i + 2].is_ascii_hexdigit() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(v) = u8::from_str_radix(hex, 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    PathBuf::from(unsafe { std::ffi::OsString::from_encoded_bytes_unchecked(out) })
}

/// A text/uri-list body (CRLF-terminated lines).
pub fn uri_list(paths: &[PathBuf]) -> String {
    paths.iter().map(|p| format!("{}\r\n", path_to_uri(p))).collect()
}

/// Local files in a text/uri-list body (comments and other schemes skipped).
pub fn parse_uri_list(s: &str) -> Vec<PathBuf> {
    s.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).filter_map(uri_to_path).collect()
}

pub use crate::wlclip::Dnd;

/// Drags from other apps over the window (Wayland; X11 drops come through winit), and
/// Maia's own carried out and back.
pub fn take_dnd() -> Vec<Dnd> {
    crate::wlclip::take_events()
}

/// Called when drag events arrive (wakes the event loop).
pub fn set_dnd_waker(f: impl Fn() + Send + 'static) {
    crate::wlclip::set_waker(f);
}

/// Files can be carried out of the window to other apps.
pub fn can_drag_out() -> bool {
    #[cfg(test)]
    return true;
    #[cfg(all(not(test), target_os = "macos"))]
    return false;
    #[cfg(all(not(test), not(target_os = "macos")))]
    with(|_| Some(())).is_some()
}

#[cfg(test)]
pub static DRAGGED_OUT: Mutex<Vec<Vec<PathBuf>>> = Mutex::new(Vec::new());

/// Hand an in-window file drag over to the system (the button is still held); `scale`
/// is the window's pixels per logical pixel.
pub fn start_drag(paths: Vec<PathBuf>, picture: Option<crate::wlclip::Picture>, scale: f32) {
    #[cfg(test)]
    DRAGGED_OUT.lock().unwrap_or_else(|e| e.into_inner()).push(paths.clone());
    with(|c| {
        match c {
            #[cfg(target_os = "linux")]
            Clip::Wayland(w) => w.start_drag(paths, picture),
            #[cfg(target_os = "linux")]
            Clip::X11(x) => x.start_drag(paths, scale),
            #[cfg(windows)]
            Clip::Win(w) => {
                let _ = (picture, scale);
                w.start_drag(paths);
            }
            #[cfg(target_os = "macos")]
            Clip::Mac(_) => {
                let _ = (paths, picture, scale);
            }
        }
        Some(())
    });
}

enum Clip {
    #[cfg(target_os = "linux")]
    Wayland(crate::wlclip::WlClip),
    #[cfg(target_os = "linux")]
    X11(crate::xclip::XClip),
    #[cfg(windows)]
    Win(crate::wlclip::WinClip),
    #[cfg(target_os = "macos")]
    Mac(crate::wlclip::MacClip),
}

impl Clip {
    fn store(&self, items: Vec<crate::wlclip::Item>) {
        match self {
            #[cfg(target_os = "linux")]
            Clip::Wayland(w) => w.store(items),
            #[cfg(target_os = "linux")]
            Clip::X11(x) => x.store(items),
            #[cfg(windows)]
            Clip::Win(w) => w.store(items),
            #[cfg(target_os = "macos")]
            Clip::Mac(m) => m.store(items),
        }
    }

    fn load(&self, prefer: &[&str]) -> std::io::Result<crate::wlclip::Item> {
        match self {
            #[cfg(target_os = "linux")]
            Clip::Wayland(w) => w.load(prefer),
            #[cfg(target_os = "linux")]
            Clip::X11(x) => x.load(prefer),
            #[cfg(windows)]
            Clip::Win(w) => w.load(prefer),
            #[cfg(target_os = "macos")]
            Clip::Mac(m) => m.load(prefer),
        }
    }
}

static CLIP: OnceLock<Mutex<Option<Clip>>> = OnceLock::new();

const TEXT_MIMES: [&str; 3] = ["text/plain;charset=utf-8", "UTF8_STRING", "text/plain"];

/// Connect to the window's display server (call once, after the window exists).
pub fn init(window: &winit::window::Window) {
    use winit::raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
    let clip = match window.display_handle().map(|h| h.as_raw()) {
        #[cfg(target_os = "linux")]
        Ok(RawDisplayHandle::Wayland(w)) => Some(Clip::Wayland(unsafe { crate::wlclip::WlClip::new(w.display.as_ptr()) })),
        #[cfg(target_os = "linux")]
        Ok(RawDisplayHandle::Xlib(_)) | Ok(RawDisplayHandle::Xcb(_)) => crate::xclip::XClip::new(window).map(Clip::X11),
        #[cfg(windows)]
        Ok(RawDisplayHandle::Windows(_)) => {
            use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
            match window.window_handle().map(|h| h.as_raw()) {
                Ok(RawWindowHandle::Win32(h)) => Some(Clip::Win(crate::wlclip::WinClip::new(h.hwnd.get() as usize))),
                _ => None,
            }
        }
        #[cfg(target_os = "macos")]
        Ok(RawDisplayHandle::AppKit(_)) => Some(Clip::Mac(crate::wlclip::MacClip::new())),
        _ => None,
    };
    let _ = CLIP.set(Mutex::new(clip));
}

fn with<R>(f: impl FnOnce(&mut Clip) -> Option<R>) -> Option<R> {
    let mut g = CLIP.get()?.lock().ok()?;
    f(g.as_mut()?)
}

pub fn set_text(s: &str) {
    with(|c| {
        c.store(TEXT_MIMES.iter().map(|m| (m.to_string(), s.as_bytes().to_vec())).collect());
        Some(())
    });
}

/// Test builds: what another app offers on the clipboard (its type and bytes), as a
/// simulation sets it; the sandbox has no clipboard of its own.
#[cfg(test)]
pub static OFFER: Mutex<Option<(String, Vec<u8>)>> = Mutex::new(None);

/// The clipboard's contents in the first of `prefer` it is offered in.
pub fn get_bytes(prefer: &[&str]) -> Option<(String, Vec<u8>)> {
    #[cfg(test)]
    if let Some((m, b)) = OFFER.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        return prefer.contains(&m.as_str()).then_some((m, b));
    }
    with(|c| c.load(prefer).ok())
}

/// The system clipboard can be read (there is a display server to ask).
pub fn available() -> bool {
    #[cfg(test)]
    if OFFER.lock().unwrap_or_else(|e| e.into_inner()).is_some() {
        return true;
    }
    with(|_| Some(())).is_some()
}

/// Clipboard text; a copied file list is returned as one path per line.
pub fn get_text() -> Option<String> {
    #[cfg(windows)]
    return with(|c| {
        let Clip::Win(w) = c;
        match w.load(&TEXT_MIMES) {
            Ok((_, b)) => Some(String::from_utf8_lossy(&b).replace("\r\n", "\n")),
            Err(_) => w.files().map(|(paths, _)| paths.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>().join("\n")),
        }
    });
    #[cfg(not(windows))]
    with(|c| {
        let (mime, bytes) = c.load(&["text/plain;charset=utf-8", "UTF8_STRING", "text/plain", "text/uri-list"]).ok()?;
        let s = String::from_utf8_lossy(&bytes).replace("\r\n", "\n");
        if mime == "text/uri-list" {
            Some(s.lines().filter_map(uri_to_path).map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>().join("\n"))
        } else {
            Some(s)
        }
    })
}

/// A copied or cut file list as other file managers read it, with the paths as text.
pub fn file_items(paths: &[PathBuf], cut: bool) -> Vec<crate::wlclip::Item> {
    let uris: Vec<String> = paths.iter().map(|p| path_to_uri(p)).collect();
    let plain = paths.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>().join("\n");
    let mut items: Vec<(String, Vec<u8>)> = vec![
        ("text/uri-list".into(), uri_list(paths).into_bytes()),
        ("x-special/gnome-copied-files".into(), format!("{}\n{}", if cut { "cut" } else { "copy" }, uris.join("\n")).into_bytes()),
    ];
    items.extend(TEXT_MIMES.iter().map(|m| (m.to_string(), plain.clone().into_bytes())));
    if cut {
        items.push(("application/x-kde-cutselection".into(), b"1".to_vec()));
    }
    items
}

/// Files in an x-special/gnome-copied-files body, and whether they were cut.
pub fn parse_gnome_files(s: &str) -> (Vec<PathBuf>, bool) {
    let mut lines = s.lines();
    let cut = lines.next().map(|l| l.trim() == "cut").unwrap_or(false);
    (lines.filter_map(uri_to_path).collect(), cut)
}

/// Publish files to the system clipboard. Returns false if only the internal clipboard is used.
pub fn set_files(paths: &[PathBuf], cut: bool) -> bool {
    #[cfg(windows)]
    return with(|c| {
        let Clip::Win(w) = c;
        w.set_files(paths, cut);
        Some(true)
    })
    .unwrap_or(false);
    #[cfg(not(windows))]
    with(|c| {
        c.store(file_items(paths, cut));
        Some(true)
    })
    .unwrap_or(false)
}

/// Read files from the system clipboard: (paths, is_cut).
pub fn get_files() -> Option<(Vec<PathBuf>, bool)> {
    let from_text = |s: &str| -> Vec<PathBuf> {
        s.lines().map(|l| l.trim().trim_matches('"').trim_matches('\'')).filter(|l| std::path::Path::new(l).is_absolute()).map(PathBuf::from).filter(|p| p.exists()).collect()
    };
    #[cfg(windows)]
    return with(|c| {
        let Clip::Win(w) = c;
        w.files().or_else(|| {
            let (_, b) = w.load(&TEXT_MIMES).ok()?;
            let paths = from_text(&String::from_utf8_lossy(&b));
            (!paths.is_empty()).then_some((paths, false))
        })
    });
    #[cfg(not(windows))]
    with(|c| {
        let (mime, bytes) = c.load(&["x-special/gnome-copied-files", "text/uri-list", "text/plain;charset=utf-8", "text/plain"]).ok()?;
        let s = String::from_utf8_lossy(&bytes).into_owned();
        let (paths, cut) = match mime.as_str() {
            "x-special/gnome-copied-files" => parse_gnome_files(&s),
            "text/uri-list" => {
                let cut = c.load(&["application/x-kde-cutselection"]).map(|(_, b)| b.first() == Some(&b'1')).unwrap_or(false);
                (parse_uri_list(&s), cut)
            }
            _ => (from_text(&s), false),
        };
        (!paths.is_empty()).then_some((paths, cut))
    })
}

/// Quote a path for shells only when needed.
pub fn quote_if_needed(s: &str) -> String {
    if s.chars().any(|c| c.is_whitespace() || "'\"$`\\!*?&;|<>()[]{}#~".contains(c)) {
        format!("'{}'", s.replace('\'', "'\\''"))
    } else {
        s.to_string()
    }
}
