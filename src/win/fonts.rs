//! Installing fonts on Windows the way Explorer's "Install" does for one user, so no admin
//! rights: the file goes into %LOCALAPPDATA%\Microsoft\Windows\Fonts, a value under
//! HKCU\Software\Microsoft\Windows NT\CurrentVersion\Fonts names it, and running apps are
//! told. C:\Windows\Fonts takes only an administrator's copy, so a font pasted or dropped
//! there is installed this way instead. A WOFF font is unpacked into the TTF or OTF it
//! was made from, which Windows needs.

use std::path::{Path, PathBuf};

const KEY: &str = r"Software\Microsoft\Windows NT\CurrentVersion\Fonts";

fn wide(p: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt as _;
    p.as_os_str().encode_wide().chain(std::iter::once(0)).collect()
}

/// The fonts folder of this user.
pub fn user_dir() -> Option<PathBuf> {
    dirs::data_local_dir().map(|d| d.join(r"Microsoft\Windows\Fonts"))
}

/// The fonts folder every user shares (C:\Windows\Fonts).
pub fn system_dir() -> PathBuf {
    std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows")).join("Fonts")
}

/// Either fonts folder: what lands there is installed rather than copied.
pub fn is_fonts_dir(p: &Path) -> bool {
    let same = |a: &Path, b: &Path| a.to_string_lossy().trim_end_matches('\\').eq_ignore_ascii_case(b.to_string_lossy().trim_end_matches('\\'));
    same(p, &system_dir()) || user_dir().is_some_and(|u| same(p, &u))
}

/// The name the installed file gets: its own, with `.ttf` or `.otf` for a WOFF.
fn target_name(path: &Path, raw: &[u8], sfnt: &[u8]) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    if raw.starts_with(b"wOFF") {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        format!("{stem}.{}", if sfnt.starts_with(b"OTTO") { "otf" } else { "ttf" })
    } else {
        name
    }
}

/// Whether this font is in either fonts folder already (same name, same size).
pub fn is_installed(path: &Path, raw: &[u8], sfnt: &[u8]) -> bool {
    let name = target_name(path, raw, sfnt);
    let there = |d: PathBuf| std::fs::metadata(d.join(&name)).is_ok_and(|m| m.len() == sfnt.len() as u64);
    path.parent().is_some_and(is_fonts_dir) || there(system_dir()) || user_dir().is_some_and(there)
}

/// Install `path` for this user. Returns the installed file, and None when the same font
/// is installed already.
pub fn install(path: &Path) -> Result<Option<PathBuf>, String> {
    let raw = std::fs::read(path).map_err(|e| e.to_string())?;
    let sfnt = crate::fontview::sfnt(&raw)?;
    if is_installed(path, &raw, &sfnt) {
        return Ok(None);
    }
    let dir = user_dir().ok_or("There is no fonts folder to install into")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let name = target_name(path, &raw, &sfnt);
    let dest = crate::fsx::unique_dest(&dir, &name);
    let part = dir.join(format!(".{name}.part"));
    std::fs::write(&part, &sfnt).and_then(|_| std::fs::rename(&part, &dest)).map_err(|e| {
        let _ = std::fs::remove_file(&part);
        e.to_string()
    })?;
    let info = crate::fontview::info(&sfnt);
    let family = if info.family.is_empty() { path.file_stem().unwrap_or_default().to_string_lossy().into_owned() } else { info.family };
    let full = match info.style.as_str() {
        "" | "Regular" => family,
        s => format!("{family} {s}"),
    };
    let kind = if sfnt.starts_with(b"OTTO") { "OpenType" } else { "TrueType" };
    crate::shellfolder::set(KEY, Some(&format!("{full} ({kind})")), &dest.to_string_lossy())?;
    tell_apps(&dest);
    Ok(Some(dest))
}

/// Load the font into this session and let running apps reread their font lists.
fn tell_apps(font: &Path) {
    use windows_sys::Win32::Graphics::Gdi::AddFontResourceW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{HWND_BROADCAST, PostMessageW, WM_FONTCHANGE};
    unsafe {
        AddFontResourceW(wide(font).as_ptr());
        PostMessageW(HWND_BROADCAST, WM_FONTCHANGE, 0, 0);
    }
}
