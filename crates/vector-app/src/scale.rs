//! Interface zoom and chat text size, in whole percent. Device settings, like motion.

use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use gpui::{App, Pixels, px};

use crate::backend::device;

pub const ZOOM_KEY: &str = "ui_zoom";
pub const CHAT_KEY: &str = "chat_text";

pub const ZOOMS: [u32; 8] = [80, 90, 100, 110, 125, 150, 175, 200];
pub const CHAT_SIZES: [u32; 10] = [75, 90, 100, 110, 125, 150, 175, 200, 250, 300];
const ZOOM_VALUES: [&str; 9] = ["system", "80", "90", "100", "110", "125", "150", "175", "200"];
const CHAT_VALUES: [&str; 11] = ["system", "75", "90", "100", "110", "125", "150", "175", "200", "250", "300"];

pub fn zoom_values() -> &'static [&'static str] {
    &ZOOM_VALUES
}

pub fn chat_values() -> &'static [&'static str] {
    &CHAT_VALUES
}

static CHAT: AtomicU32 = AtomicU32::new(100);

/// What the user chose, or "system" until they do.
pub fn zoom_choice() -> String {
    device::get(ZOOM_KEY).filter(|v| ZOOM_VALUES.contains(&v.as_str())).unwrap_or_else(|| "system".into())
}

pub fn chat_choice() -> String {
    device::get(CHAT_KEY).filter(|v| CHAT_VALUES.contains(&v.as_str())).unwrap_or_else(|| "system".into())
}

/// The nearest step of `allowed` to `pct`.
fn snap(pct: f32, allowed: &[u32]) -> u32 {
    *allowed.iter().min_by_key(|&&a| (a as f32 - pct).abs() as u32).unwrap_or(&100)
}

/// The system's text size as a percentage, 100 when it has none to read.
fn system_text_pct() -> u32 {
    static PCT: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *PCT.get_or_init(|| system::text_pct().clamp(75, 300))
}

/// Text follows the system's size in full; the interface around it grows half as fast, so
/// a large-text setting doesn't push whole screens out of reach.
fn system_zoom() -> u32 {
    snap(100. + (system_text_pct() as f32 - 100.) * 0.5, &ZOOMS)
}

fn system_chat() -> u32 {
    snap(system_text_pct() as f32, &CHAT_SIZES)
}

fn resolve(key: &str, env: &str, allowed: &[u32], system: fn() -> u32) -> u32 {
    let stored = std::env::var(env).ok().or_else(|| device::get(key));
    match stored.as_deref() {
        Some("system") | None => system(),
        Some(v) => v.parse().ok().filter(|v| allowed.contains(v)).unwrap_or_else(system),
    }
}

pub fn init(cx: &mut App) {
    CHAT.store(resolve(CHAT_KEY, "VECTOR_CHAT_TEXT", &CHAT_SIZES, system_chat), Relaxed);
    cx.set_ui_zoom(zoom() as f32 / 100.);
}

pub fn zoom() -> u32 {
    resolve(ZOOM_KEY, "VECTOR_ZOOM", &ZOOMS, system_zoom)
}

pub fn chat() -> u32 {
    CHAT.load(Relaxed)
}

pub fn set_zoom(value: &str, cx: &mut App) {
    device::set(ZOOM_KEY, value);
    cx.set_ui_zoom(zoom() as f32 / 100.);
}

/// Whether the chat size changed.
pub fn set_chat(value: &str) -> bool {
    device::set(CHAT_KEY, value);
    let new = resolve(CHAT_KEY, "VECTOR_CHAT_TEXT", &CHAT_SIZES, system_chat);
    CHAT.swap(new, Relaxed) != new
}

/// A size in the chat's text, which Chat Text Size scales and Zoom does not.
pub fn chat_px(size: f32) -> Pixels {
    px(size * chat() as f32 / 100.)
}

pub fn chat_f(size: f32) -> f32 {
    size * chat() as f32 / 100.
}

/// The message box's look: the default field's, at the chat's text size.
pub fn composer_look() -> crate::composer::Look {
    crate::composer::Look { size: chat_px(15.), line_height: chat_px(21.), ..Default::default() }
}

pub fn zoom_bits() -> u32 {
    gpui::ui_zoom().to_bits()
}

/// The system's own text size setting, where it has one.
mod system {
    #[cfg(target_os = "android")]
    pub fn text_pct() -> u32 {
        crate::android::utils::with_android_context(|env, ctx| {
            let err = |e: jni::errors::Error| format!("{e:?}");
            let res = env.call_method(ctx, "getResources", "()Landroid/content/res/Resources;", &[]).and_then(|v| v.l()).map_err(err)?;
            let cfg = env.call_method(&res, "getConfiguration", "()Landroid/content/res/Configuration;", &[]).and_then(|v| v.l()).map_err(err)?;
            let scale = env.get_field(&cfg, "fontScale", "F").and_then(|v| v.f());
            if scale.is_err() {
                let _ = env.exception_clear();
            }
            scale.map_err(err)
        })
        .map_or(100, |s| (s * 100.).round() as u32)
    }

    #[cfg(windows)]
    pub fn text_pct() -> u32 {
        // Settings > Accessibility > Text size.
        // i18n-exempt: registry path
        let key = r"HKCU\Software\Microsoft\Accessibility";
        std::process::Command::new("reg")
            .args(["query", key, "/v", "TextScaleFactor"])
            .output()
            .ok()
            .and_then(|o| {
                let out = String::from_utf8_lossy(&o.stdout).into_owned();
                let hex = out.split("0x").nth(1)?.split_whitespace().next()?.to_string();
                u32::from_str_radix(&hex, 16).ok()
            })
            .unwrap_or(100)
    }

    #[cfg(all(unix, not(any(target_os = "macos", target_os = "android"))))]
    pub fn text_pct() -> u32 {
        std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "text-scaling-factor"])
            .output()
            .ok()
            .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<f32>().ok())
            .map_or(100, |f| (f * 100.).round() as u32)
    }

    #[cfg(target_os = "macos")]
    pub fn text_pct() -> u32 {
        100
    }

    /// The browser's default font size against its own 16 px.
    #[cfg(target_family = "wasm")]
    pub fn text_pct() -> u32 {
        (|| {
            let window = web_sys::window()?;
            let root = window.document()?.document_element()?;
            let style = window.get_computed_style(&root).ok()??;
            let px: f32 = style.get_property_value("font-size").ok()?.trim_end_matches("px").parse().ok()?;
            Some((px / 16. * 100.).round() as u32)
        })()
        .unwrap_or(100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::prelude::*;

    /// A message box on the floor of a phone's window, clear of what covers the edges.
    struct Floor(std::rc::Rc<std::cell::Cell<gpui::Bounds<Pixels>>>);

    impl gpui::Render for Floor {
        fn render(&mut self, window: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let (safe, at) = (window.insets().effective(), self.0.clone());
            let probe = gpui::canvas(move |b, _, _| at.set(b), |_, _, _, _| {});
            gpui::div().size_full().pt(safe.top).pb(safe.bottom).child(probe.size_full())
        }
    }

    #[gpui::test]
    fn at_every_zoom_the_page_ends_where_the_keyboard_and_bars_begin(cx: &mut gpui::TestAppContext) {
        let at = std::rc::Rc::new(std::cell::Cell::new(gpui::Bounds::default()));
        let (_, cx) = cx.add_window_view(|_, _| Floor(at.clone()));
        cx.simulate_resize(gpui::size(px(384.), px(832.)));
        for zoom in ZOOMS {
            let z = zoom as f32 / 100.;
            cx.update(|_, cx| cx.set_ui_zoom(z));
            // The keyboard comes up, grows a toolbar, loses it and goes.
            for ime in [304., 352., 304., 0.] {
                cx.simulate_insets(gpui::WindowInsets {
                    safe_area: gpui::Edges { top: px(35.), bottom: px(24.), ..Default::default() },
                    ime: gpui::Edges { bottom: px(ime), ..Default::default() },
                    ..Default::default()
                });
                let (top, bottom) = (f32::from(at.get().top()) * z, f32::from(at.get().bottom()) * z);
                assert!((top - 35.).abs() < 1., "{zoom}%: the page starts at {top}");
                assert!((bottom - (832. - ime.max(24.))).abs() < 1., "{zoom}%, keyboard {ime}: the page ends at {bottom}");
                let visible = cx.update(|window, _| window.fully_visible_bounds());
                assert!((f32::from(visible.bottom()) * z - bottom).abs() < 1., "{zoom}%: {visible:?}");
            }
        }
    }

    #[test]
    fn snaps_to_the_nearest_step() {
        assert_eq!(snap(100., &ZOOMS), 100);
        assert_eq!(snap(138., &ZOOMS), 150);
        assert_eq!(snap(131., &ZOOMS), 125);
        assert_eq!(snap(400., &CHAT_SIZES), 300);
        assert_eq!(snap(10., &CHAT_SIZES), 75);
    }

    #[test]
    fn chat_text_scales_from_each_elements_own_size() {
        assert_eq!(chat_f(15.), 15. * chat() as f32 / 100.);
    }
}
