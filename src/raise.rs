//! Bringing the window forward when another app asks for a folder ("Show in folder" in a
//! browser, a second launch). Wayland compositors move focus only for a token the app
//! that was clicked made from the click (xdg-activation); a window asking for itself, as
//! winit does, is refused, so the window stayed on its workspace or minimised while the
//! new tab opened in it. The token comes with the request and is used here; on Niri,
//! Hyprland and Sway the compositor is also asked over its own socket, which works when
//! the app sent no token or one too old.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use egui_winit::winit;
use sctk::reexports::client::backend::{Backend, ObjectId};
use sctk::reexports::client::globals::{GlobalListContents, registry_queue_init};
use sctk::reexports::client::protocol::wl_registry::WlRegistry;
use sctk::reexports::client::protocol::wl_surface::WlSurface;
use sctk::reexports::client::{Connection, Dispatch, Proxy, QueueHandle, delegate_noop};
use sctk::reexports::protocols::xdg::activation::v1::client::xdg_activation_v1::XdgActivationV1;
use winit::raw_window_handle::{HasDisplayHandle as _, HasWindowHandle as _, RawDisplayHandle, RawWindowHandle};

/// Bring `window` forward, with `token` when the request came with one.
pub fn raise(window: &winit::window::Window, token: Option<String>) {
    let display = window.display_handle().ok().map(|h| h.as_raw());
    let surface = window.window_handle().ok().map(|h| h.as_raw());
    if let (Some(RawDisplayHandle::Wayland(d)), Some(RawWindowHandle::Wayland(s)), Some(t)) = (display, surface, token.as_deref()) {
        activate(d.display.as_ptr(), s.surface.as_ptr(), t);
    }
    if matches!(display, Some(RawDisplayHandle::Wayland(_))) {
        std::thread::spawn(by_compositor);
    }
}

struct St;

impl Dispatch<WlRegistry, GlobalListContents> for St {
    fn event(_: &mut St, _: &WlRegistry, _: <WlRegistry as Proxy>::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<St>) {}
}
delegate_noop!(St: ignore XdgActivationV1);
delegate_noop!(St: ignore WlSurface);

/// xdg-activation on the window's own connection, in a queue of its own.
fn activate(display: *mut std::ffi::c_void, surface: *mut std::ffi::c_void, token: &str) {
    let conn = Connection::from_backend(unsafe { Backend::from_foreign_display(display.cast()) });
    let Ok((globals, mut queue)) = registry_queue_init::<St>(&conn) else { return };
    let qh = queue.handle();
    let Ok(act) = globals.bind::<XdgActivationV1, _, _>(&qh, 1..=1, ()) else { return };
    let Ok(id) = (unsafe { ObjectId::from_ptr(WlSurface::interface(), surface.cast()) }) else { return };
    let Ok(surf) = WlSurface::from_id(&conn, id) else { return };
    act.activate(token.to_string(), &surf);
    act.destroy();
    let _ = queue.roundtrip(&mut St);
}

/// The compositor's own way to focus a window, for the window of this process.
fn by_compositor() {
    let pid = std::process::id();
    if let Some(sock) = std::env::var_os("NIRI_SOCKET") {
        let ask = |req: &str| -> Option<serde_json::Value> {
            let mut s = UnixStream::connect(&sock).ok()?;
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            s.write_all(format!("{req}\n").as_bytes()).ok()?;
            let mut line = String::new();
            BufReader::new(s).read_line(&mut line).ok()?;
            serde_json::from_str(&line).ok()
        };
        let windows = ask("\"Windows\"");
        let id = windows.as_ref().and_then(|w| w["Ok"]["Windows"].as_array()).and_then(|w| w.iter().find(|w| w["pid"].as_u64() == Some(pid as u64))).and_then(|w| w["id"].as_u64());
        if let Some(id) = id {
            ask(&format!("{{\"Action\":{{\"FocusWindow\":{{\"id\":{id}}}}}}}"));
        }
    } else if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        run("hyprctl", &["dispatch", "focuswindow", &format!("pid:{pid}")]);
    } else if std::env::var_os("SWAYSOCK").is_some() {
        run("swaymsg", &[&format!("[pid={pid}]"), "focus"]);
    }
}

fn run(prog: &str, args: &[&str]) {
    use std::process::Stdio;
    let _ = std::process::Command::new(prog).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}
