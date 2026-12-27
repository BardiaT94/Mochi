//! Mochi on a PC without OpenGL 3 (no graphics driver, a virtual machine, Remote Desktop):
//! Mesa's OpenGL, which draws on the processor. It is 78 MB that few PCs need, so it is
//! downloaded the first time one does, after asking. The Store's package carries it.
//!
//! Windows loads opengl32.dll from the program's folder first, and a process that has
//! loaded the system's can't switch. So Mesa sits in a folder with a copy of mochi.exe,
//! and that copy is started in this one's place.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::compat::win::{ask, message_box, shell_open};

const DLLS: [&str; 2] = ["opengl32.dll", "libgallium_wgl.dll"];
const LICENSE: &str = "MESA-LICENSE.txt";
/// Mesa as the release carries it: the files above, zipped.
const ZIP: &str = "mochi-software-gl.zip";
/// The checksum of the release's zip, set when the release is built (release.yml,
/// tools/win-build.sh). Without it nothing is downloaded.
const SHA256: Option<&str> = option_env!("MOCHI_MESA_SHA256");
/// Another address for the zip, for trying the download before there is a release.
const URL: Option<&str> = option_env!("MOCHI_MESA_URL");
/// The mochi.exe that started a copy, for the copy.
const MAIN: &str = "MOCHI_SOFTWARE_GL";
const TITLE: &str = "Mochi";

fn url() -> String {
    URL.map_or_else(|| format!("https://github.com/{}/releases/download/v{}/{ZIP}", crate::update::REPO, crate::mochi::version()), String::from)
}

fn has_mesa(dir: &Path) -> bool {
    DLLS.iter().all(|d| dir.join(d).is_file())
}

/// Where a downloaded Mesa is kept.
fn own_dir() -> PathBuf {
    dirs::cache_dir().unwrap_or_else(std::env::temp_dir).join("maia").join("software-gl")
}

/// The main mochi.exe, also when this is the copy beside Mesa.
pub fn main_exe() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("mochi.exe"));
    let Some(dir) = exe.parent().filter(|d| has_mesa(d)) else { return exe };
    let beside = dir.parent().map(|d| d.join(exe.file_name().unwrap_or_default()));
    std::env::var_os(MAIN).map(PathBuf::from).into_iter().chain(beside).find(|p| p.is_file() && *p != exe).unwrap_or(exe)
}

/// OpenGL failed: go on in the copy that draws with Mesa, downloading Mesa first if the
/// user agrees. Returns when there is nothing more to try, and the caller says what failed.
pub fn start() {
    let Ok(exe) = std::env::current_exe() else { return };
    let Some(home) = exe.parent() else { return };
    // This is the copy already. (Not asked of the environment: a Mochi that the copy's
    // update starts inherits that.)
    if has_mesa(home) {
        return;
    }
    let own = own_dir();
    for dir in [home.join("software-gl"), own.clone()] {
        if has_mesa(&dir) && launch(&exe, &dir) {
            std::process::exit(0);
        }
    }
    let Some(sum) = SHA256.filter(|_| !crate::mochi::STORE) else { return };
    // A zip fetched by hand, where a browser or the user put it.
    let by_hand = [Some(home.to_path_buf()), dirs::download_dir()].into_iter().flatten().map(|d| d.join(ZIP)).find(|z| z.is_file() && matches(z, sum));
    let got = match by_hand {
        Some(z) => unpack(&z, &own),
        None => {
            let why = "Mochi needs OpenGL 3, and this PC has no graphics driver that offers it. That is usual in a virtual machine or over Remote Desktop; on other PCs, installing the graphics card's driver is the better fix.\n\nMochi can use Mesa instead, which draws with the processor. It is downloaded once, about 30 MB.\n\nDownload Mesa now?";
            if !ask(TITLE, why) {
                std::process::exit(1);
            }
            download(&own, sum)
        }
    };
    match got {
        Ok(()) if launch(&exe, &own) => std::process::exit(0),
        Ok(()) => message_box(TITLE, &format!("Mesa is in place, but Mochi couldn't start with it from {}.", own.display())),
        Err(e) => {
            crate::signals::log(&format!("Mesa: {e}"));
            if ask(TITLE, &format!("Mesa couldn't be downloaded: {e}.\n\nA browser can fetch it too: save {ZIP} in your Downloads folder, then start Mochi again.\n\nOpen the download in your browser?")) {
                let _ = shell_open(std::ffi::OsStr::new(&url()), None);
            }
        }
    }
    std::process::exit(1)
}

fn matches(zip: &Path, sum: &str) -> bool {
    crate::update::sha256(zip).is_some_and(|s| s.eq_ignore_ascii_case(sum))
}

/// Starts the copy of `exe` in `dir` with this process's arguments, made or renewed first:
/// after an update it is still the old version.
fn launch(exe: &Path, dir: &Path) -> bool {
    let copy = dir.join(exe.file_name().unwrap_or_default());
    let same = || std::fs::metadata(&copy).ok().map(|m| m.len()) == std::fs::metadata(exe).ok().map(|m| m.len()) && matches!((std::fs::read(&copy), std::fs::read(exe)), (Ok(a), Ok(b)) if a == b);
    if !same() {
        let new = dir.join(format!("mochi-{}.new", std::process::id()));
        if std::fs::copy(exe, &new).is_ok() {
            // An update starts the new version while the old copy may still be closing.
            let until = Instant::now() + Duration::from_secs(10);
            while std::fs::rename(&new, &copy).is_err() && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(200));
            }
        }
        let _ = std::fs::remove_file(&new);
    }
    // An old copy that can't be replaced still beats no window. Nothing is inherited: after
    // a download this process's output is the console that has gone, and starting would fail.
    let mut c = std::process::Command::new(&copy);
    c.args(std::env::args_os().skip(1)).env(MAIN, exe).env("GALLIUM_DRIVER", "llvmpipe");
    c.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    c.spawn().map_err(|e| crate::signals::log(&format!("{}: {e}", copy.display()))).is_ok()
}

/// The release's zip, fetched, checked and unpacked into `own`. curl's progress shows in a
/// console window, as there is no window of Mochi's to show it in; closing it stops.
fn download(own: &Path, sum: &str) -> Result<(), String> {
    use std::io::Write as _;
    use windows_sys::Win32::System::Console::{AllocConsole, FreeConsole, SetConsoleTitleW};
    let base = own.parent().ok_or("no folder to keep it in")?;
    std::fs::create_dir_all(base).map_err(|e| e.to_string())?;
    let zip = base.join(format!("software-gl-{}.zip", std::process::id()));
    let title: Vec<u16> = "Downloading Mesa for Mochi\0".encode_utf16().collect();
    unsafe {
        FreeConsole();
        AllocConsole();
        SetConsoleTitleW(title.as_ptr());
    }
    let mut c = std::process::Command::new("curl");
    c.args(["-q", "--fail", "--location", "--max-redirs", "5", "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "20"]);
    // A slow line may take its time; one that stopped is given up after a minute.
    c.args(["--speed-limit", "500", "--speed-time", "60", "--max-filesize", "134217728", "--user-agent", "Mochi", "--progress-bar", "--output"]).arg(&zip).arg(url());
    c.stdin(std::process::Stdio::null());
    if let Ok(mut con) = std::fs::OpenOptions::new().write(true).open("CONOUT$") {
        let _ = write!(con, "\r\n  Downloading Mesa for Mochi (about 30 MB, only this once).\r\n  Mochi opens when it is done. Closing this window stops it.\r\n\r\n");
        if let Ok(out) = con.try_clone() {
            c.stdout(out);
        }
        c.stderr(con);
    }
    let ran = c.status();
    unsafe { FreeConsole() };
    let done = match ran {
        Err(_) => Err("curl, which Windows 10 and 11 come with, is missing".to_string()),
        Ok(s) => match s.code() {
            Some(0) if matches(&zip, sum) => unpack(&zip, own),
            Some(0) => Err("the file doesn't match its checksum".into()),
            Some(5..=7) => Err("no connection to GitHub".into()),
            Some(28) => Err("the connection stopped".into()),
            n => Err(format!("curl stopped with error {}", n.unwrap_or(-1))),
        },
    };
    let _ = std::fs::remove_file(&zip);
    done
}

/// Mesa's files out of `zip` into `own`, which appears only once they are all there.
fn unpack(zip: &Path, own: &Path) -> Result<(), String> {
    let part = own.with_extension(format!("part-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&part);
    std::fs::create_dir_all(&part).map_err(|e| e.to_string())?;
    let run = || -> Result<(), String> {
        let mut z = zip::ZipArchive::new(std::fs::File::open(zip).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        for i in 0..z.len() {
            let mut f = z.by_index(i).map_err(|e| e.to_string())?;
            let name = f.name().map_err(|e| e.to_string())?.rsplit('/').next().unwrap_or_default().to_string();
            // Only these names, never a path from the zip.
            if DLLS.contains(&name.as_str()) || name == LICENSE {
                let mut out = std::fs::File::create(part.join(&name)).map_err(|e| e.to_string())?;
                std::io::copy(&mut f, &mut out).map_err(|e| e.to_string())?;
            }
        }
        if !has_mesa(&part) {
            return Err("the zip has no Mesa in it".into());
        }
        // Left from a try that didn't finish; a whole one would have been used.
        if !has_mesa(own) {
            let _ = std::fs::remove_dir_all(own);
            std::fs::rename(&part, own).map_err(|e| e.to_string())?;
        }
        Ok(())
    };
    let r = run();
    let _ = std::fs::remove_dir_all(&part);
    r
}
