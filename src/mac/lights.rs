//! macOS: the window's own close, minimise and zoom buttons, set in the middle of Mochi's
//! top bar. The system puts them in a title bar of 28 points; Mochi's is taller, and left
//! alone they stood above the row of its other buttons.

use objc2_app_kit::{NSView, NSWindowButton, NSWindowStyleMask};
use objc2_foundation::NSPoint;
use winit::raw_window_handle::{HasWindowHandle as _, RawWindowHandle};

/// Put them with their middle `mid` points below the window's top, the first `left` points
/// from its edge. The system puts them back on a resize or a change of focus, so this is
/// asked with each picture; it does nothing while they are where they should be.
pub fn place(window: &winit::window::Window, left: f64, mid: f64) {
    let Ok(RawWindowHandle::AppKit(h)) = window.window_handle().map(|h| h.as_raw()) else { return };
    // The view is winit's, alive as long as `window`, and this is the main thread.
    let view: &NSView = unsafe { h.ns_view.cast::<NSView>().as_ref() };
    let Some(win) = view.window() else { return };
    // Full screen has its own bar, which slides in from the top.
    if win.styleMask().contains(NSWindowStyleMask::FullScreen) {
        return;
    }
    let kinds = [NSWindowButton::CloseButton, NSWindowButton::MiniaturizeButton, NSWindowButton::ZoomButton];
    let buttons: Vec<_> = kinds.into_iter().filter_map(|k| win.standardWindowButton(k)).collect();
    let [close, mini, _] = buttons.as_slice() else { return };
    let Some(bar) = (unsafe { close.superview() }) else { return };
    let Some(holder) = (unsafe { bar.superview() }) else { return };
    let top = win.frame().size.height;
    let off = |a: f64, b: f64| (a - b).abs() > 0.5;
    // What holds them reaches as far down as the bar, or they would be cut off.
    let mut f = holder.frame();
    if off(f.size.height, 2.0 * mid) || off(f.origin.y, top - 2.0 * mid) {
        f.size.height = 2.0 * mid;
        f.origin.y = top - 2.0 * mid;
        holder.setFrame(f);
    }
    let step = mini.frame().origin.x - close.frame().origin.x;
    if !(10.0..60.0).contains(&step) {
        return;
    }
    let up = if bar.isFlipped() { -1.0 } else { 1.0 };
    for (i, b) in buttons.iter().enumerate() {
        let own = b.frame();
        // Where it is in the window, whose y grows upward.
        let at = bar.convertRect_toView(own, None);
        let (dx, dy) = (left + i as f64 * step - at.origin.x, top - mid - (at.origin.y + at.size.height / 2.0));
        if off(dx, 0.0) || off(dy, 0.0) {
            b.setFrameOrigin(NSPoint::new(own.origin.x + dx, own.origin.y + up * dy));
        }
    }
}
