//! macOS: the types the clipboard and drag-and-drop code share with the Wayland client
//! (src/wlclip.rs), and the general pasteboard (MacClip). Files go on it as file URLs, one
//! pasteboard item each, as Finder puts them, so Finder, Mail and browsers paste them.
//! Drops from other apps come through winit (egui's dropped files); dragging files out
//! of the window is not wired up yet.

use std::path::PathBuf;
use std::sync::Mutex;

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSPasteboard, NSPasteboardItem, NSPasteboardWriting};
use objc2_foundation::{NSArray, NSData, NSString, NSURL};

/// (mime type, bytes)
pub type Item = (String, Vec<u8>);

/// Drag and drop as the app sees it. Positions are surface-local logical pixels.
#[derive(Clone, Debug, PartialEq)]
#[allow(dead_code)]
pub enum Dnd {
    Over { x: f32, y: f32, paths: Vec<PathBuf>, own: bool },
    Left,
    Dropped { x: f32, y: f32, paths: Vec<PathBuf>, own: bool },
}

static EVENTS: Mutex<Vec<Dnd>> = Mutex::new(Vec::new());
static WAKER: Mutex<Option<Box<dyn Fn() + Send>>> = Mutex::new(None);

pub fn set_waker(f: impl Fn() + Send + 'static) {
    *WAKER.lock().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(f));
}

pub fn take_events() -> Vec<Dnd> {
    std::mem::take(&mut *EVENTS.lock().unwrap_or_else(|e| e.into_inner()))
}

#[allow(dead_code)]
pub fn emit(ev: Dnd) {
    EVENTS.lock().unwrap_or_else(|e| e.into_inner()).push(ev);
    if let Some(w) = WAKER.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        w();
    }
}

/// The picture under the pointer while files are dragged out: premultiplied ARGB8888
/// (little-endian BGRA) at `scale` pixels per logical pixel.
#[allow(dead_code)]
pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub scale: i32,
    pub px: Vec<u8>,
}

/// Uniform type identifiers the pasteboard uses for the mime types the app asks for.
const TEXT_UTI: &str = "public.utf8-plain-text";
const FILE_UTI: &str = "public.file-url";
/// Mochi's own mark on files it cut: macOS has no cut for files (Finder moves on
/// Option+Cmd+V), so only Mochi reads it.
const CUT_UTI: &str = "io.github.bardiat94.mochi.cut";

fn uti_of(mime: &str) -> Option<&'static str> {
    Some(match mime {
        "text/plain;charset=utf-8" | "UTF8_STRING" | "text/plain" => TEXT_UTI,
        "image/png" => "public.png",
        "image/jpeg" => "public.jpeg",
        "image/gif" => "com.compuserve.gif",
        "image/tiff" => "public.tiff",
        "application/x-kde-cutselection" => CUT_UTI,
        _ => return None,
    })
}

fn ns(s: &str) -> Retained<NSString> {
    NSString::from_str(s)
}

/// A file reference URL (`file:///.file/id=…`, as some apps copy files) as the path URL
/// it stands for; any other URL as it is.
fn path_url(u: &str) -> String {
    if !u.starts_with("file:///.file/") {
        return u.to_string();
    }
    NSURL::URLWithString(&ns(u)).and_then(|url| url.filePathURL()).and_then(|p| p.absoluteString()).map(|s| s.to_string()).unwrap_or_else(|| u.to_string())
}

/// The general pasteboard.
pub struct MacClip;

impl MacClip {
    pub fn new() -> MacClip {
        MacClip
    }

    fn board() -> Retained<NSPasteboard> {
        NSPasteboard::generalPasteboard()
    }

    /// Put `items` on the pasteboard: a file list as file URLs, else text.
    pub fn store(&self, items: Vec<Item>) {
        let get = |m: &str| items.iter().find(|(k, _)| k == m).map(|(_, b)| b.clone());
        if let Some(list) = get("text/uri-list") {
            let paths = crate::clipboard::parse_uri_list(&String::from_utf8_lossy(&list));
            let cut = get("application/x-kde-cutselection").is_some_and(|b| b.first() == Some(&b'1'));
            self.set_files(&paths, cut);
            return;
        }
        let Some(text) = ["text/plain;charset=utf-8", "UTF8_STRING", "text/plain"].iter().find_map(|m| get(m)) else { return };
        let pb = Self::board();
        pb.clearContents();
        pb.setString_forType(&ns(&String::from_utf8_lossy(&text)), &ns(TEXT_UTI));
    }

    /// The pasteboard's contents in the first of `prefer` it has.
    pub fn load(&self, prefer: &[&str]) -> std::io::Result<Item> {
        let pb = Self::board();
        for &mime in prefer {
            let found = match mime {
                "text/uri-list" => self.file_urls().filter(|u| !u.is_empty()).map(|u| u.iter().map(|s| format!("{s}\r\n")).collect::<String>().into_bytes()),
                "x-special/gnome-copied-files" => None,
                _ => uti_of(mime).and_then(|uti| pb.dataForType(&ns(uti))).map(|d| d.to_vec()),
            };
            if let Some(b) = found {
                return Ok((mime.to_string(), b));
            }
        }
        Err(std::io::Error::new(std::io::ErrorKind::NotFound, "nothing of that type on the clipboard"))
    }

    /// Each pasteboard item's file URL (`file:///…`), in order.
    fn file_urls(&self) -> Option<Vec<String>> {
        let items = Self::board().pasteboardItems()?;
        Some(items.iter().filter_map(|it| it.stringForType(&ns(FILE_UTI))).map(|s| path_url(&s.to_string())).collect())
    }

    /// Copied or cut files: one item each with its file URL; the first also carries every
    /// path as text, for apps that paste text.
    pub fn set_files(&self, paths: &[PathBuf], cut: bool) {
        let text = paths.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>().join("\n");
        let mut items: Vec<Retained<ProtocolObject<dyn NSPasteboardWriting>>> = Vec::with_capacity(paths.len());
        for (i, p) in paths.iter().enumerate() {
            let item = NSPasteboardItem::new();
            item.setString_forType(&ns(&crate::clipboard::path_to_uri(p)), &ns(FILE_UTI));
            if i == 0 {
                item.setString_forType(&ns(&text), &ns(TEXT_UTI));
                if cut {
                    item.setData_forType(&NSData::with_bytes(b"1"), &ns(CUT_UTI));
                }
            }
            items.push(ProtocolObject::from_retained(item));
        }
        let pb = Self::board();
        pb.clearContents();
        pb.writeObjects(&NSArray::from_retained_slice(&items));
    }
}
