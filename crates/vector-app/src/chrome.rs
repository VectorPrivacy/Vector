//! The window's own title strip on every OS, as the desktop client draws it (`decorations: false`).

/// macOS: a titled window under transparent chrome, since GPUI's untitled one can't resize,
/// minimise or close. Elsewhere none: the strip is all there is.
pub fn titlebar() -> Option<gpui::TitlebarOptions> {
    if cfg!(target_os = "macos") {
        Some(gpui::TitlebarOptions { title: None, appears_transparent: true, traffic_light_position: None })
    } else {
        None
    }
}

/// The traffic lights go: the strip's own buttons stand in for them.
#[cfg(target_os = "macos")]
pub fn hide_native_controls(window: &gpui::Window) {
    use objc2_app_kit::{NSView, NSWindowButton};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let Ok(handle) = HasWindowHandle::window_handle(window) else { return };
    let RawWindowHandle::AppKit(h) = handle.as_raw() else { return };
    // SAFETY: AppKit's handle is the window's live content view, used on the main thread.
    let view: &NSView = unsafe { h.ns_view.cast().as_ref() };
    let Some(ns_window) = view.window() else { return };
    for kind in [NSWindowButton::CloseButton, NSWindowButton::MiniaturizeButton, NSWindowButton::ZoomButton] {
        if let Some(button) = ns_window.standardWindowButton(kind) {
            button.setHidden(true);
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub fn hide_native_controls(_: &gpui::Window) {}

/// Drag handles for a window drawn without a frame, which X11 and Wayland leave the app to
/// answer. Windows and macOS resize such a window themselves.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub fn resize_handles(window: &gpui::Window) -> Option<gpui::AnyElement> {
    use gpui::{Decorations, MouseButton, deferred, div, prelude::*};
    let Decorations::Client { tiling } = window.window_decorations() else { return None };
    if window.is_fullscreen() || window.is_maximized() {
        return None;
    }
    let handles = handles(tiling).into_iter().map(|h| {
        let edge = h.edge;
        let d = div().absolute().occlude().cursor(cursor(edge));
        let d = match h.left {
            Some(x) => d.left(x),
            None => d,
        };
        let d = match h.right {
            Some(x) => d.right(x),
            None => d,
        };
        let d = match h.top {
            Some(y) => d.top(y),
            None => d,
        };
        let d = match h.bottom {
            Some(y) => d.bottom(y),
            None => d,
        };
        let d = match h.width {
            Some(w) => d.w(w),
            None => d,
        };
        match h.height {
            Some(h) => d.h(h),
            None => d,
        }
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            window.start_window_resize(edge);
        })
    });
    // Over modals and menus too: the window's edge stays the window's.
    Some(deferred(div().absolute().inset_0().children(handles)).with_priority(usize::MAX).into_any_element())
}

#[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
pub fn resize_handles(_: &gpui::Window) -> Option<gpui::AnyElement> {
    None
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn cursor(edge: gpui::ResizeEdge) -> gpui::CursorStyle {
    use gpui::{CursorStyle, ResizeEdge as E};
    match edge {
        E::Left | E::Right => CursorStyle::ResizeLeftRight,
        E::Top | E::Bottom => CursorStyle::ResizeUpDown,
        E::TopLeft | E::BottomRight => CursorStyle::ResizeUpLeftDownRight,
        E::TopRight | E::BottomLeft => CursorStyle::ResizeUpRightDownLeft,
    }
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
struct Handle {
    edge: gpui::ResizeEdge,
    left: Option<gpui::Pixels>,
    right: Option<gpui::Pixels>,
    top: Option<gpui::Pixels>,
    bottom: Option<gpui::Pixels>,
    width: Option<gpui::Pixels>,
    height: Option<gpui::Pixels>,
}

/// A strip along each side the window manager isn't holding, and a square where two meet.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn handles(tiling: gpui::Tiling) -> Vec<Handle> {
    use gpui::{ResizeEdge as E, px};
    let (strip, corner) = (px(5.), px(12.));
    let (l, r, t, b) = (!tiling.left, !tiling.right, !tiling.top, !tiling.bottom);
    let zero = px(0.);
    let blank = |edge| Handle { edge, left: None, right: None, top: None, bottom: None, width: None, height: None };
    let inset = |corner_there: bool| Some(if corner_there { corner } else { zero });
    let mut out = Vec::new();
    for (there, edge, x_left) in [(l, E::Left, true), (r, E::Right, false)] {
        if there {
            let side = Some(zero);
            out.push(Handle { left: x_left.then_some(zero), right: side.filter(|_| !x_left), top: inset(t), bottom: inset(b), width: Some(strip), ..blank(edge) });
        }
    }
    for (there, edge, y_top) in [(t, E::Top, true), (b, E::Bottom, false)] {
        if there {
            out.push(Handle { top: y_top.then_some(zero), bottom: (!y_top).then_some(zero), left: inset(l), right: inset(r), height: Some(strip), ..blank(edge) });
        }
    }
    for (there, edge, x_left, y_top) in [
        (t && l, E::TopLeft, true, true),
        (t && r, E::TopRight, false, true),
        (b && l, E::BottomLeft, true, false),
        (b && r, E::BottomRight, false, false),
    ] {
        if there {
            out.push(Handle {
                left: x_left.then_some(zero),
                right: (!x_left).then_some(zero),
                top: y_top.then_some(zero),
                bottom: (!y_top).then_some(zero),
                width: Some(corner),
                height: Some(corner),
                ..blank(edge)
            });
        }
    }
    out
}

#[cfg(all(test, any(target_os = "linux", target_os = "freebsd")))]
mod tests {
    use super::handles;
    use gpui::{ResizeEdge as E, Tiling};

    fn edges(tiling: Tiling) -> Vec<E> {
        handles(tiling).iter().map(|h| h.edge).collect()
    }

    #[test]
    fn a_floating_window_resizes_from_every_edge_and_corner() {
        assert_eq!(edges(Tiling::default()).len(), 8);
        assert!(edges(Tiling::tiled()).is_empty());
    }

    #[test]
    fn a_tiled_side_has_no_handle_nor_its_corners() {
        let left = edges(Tiling { left: true, top: true, bottom: true, right: false });
        assert!(matches!(left.as_slice(), [E::Right]));
    }
}
