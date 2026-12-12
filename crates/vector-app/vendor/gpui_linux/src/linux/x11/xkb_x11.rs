//! libxkbcommon-x11, opened at first use: Wayland sessions never need it, and a system without it
//! still gets a keyboard, with the default layout instead of the server's.

use std::ffi::{c_void, CStr};
use std::sync::OnceLock;

use as_raw_xcb_connection::AsRawXcbConnection;
use xkbcommon::xkb as xkbc;

pub(crate) const MIN_MAJOR_XKB_VERSION: u16 = 1;
pub(crate) const MIN_MINOR_XKB_VERSION: u16 = 0;

type Conn = *mut as_raw_xcb_connection::xcb_connection_t;

struct Lib {
    core_keyboard_device_id: unsafe extern "C" fn(Conn) -> i32,
    keymap_new_from_device:
        unsafe extern "C" fn(*mut xkbc::ffi::xkb_context, Conn, i32, u32) -> *mut xkbc::ffi::xkb_keymap,
    state_new_from_device: unsafe extern "C" fn(*mut xkbc::ffi::xkb_keymap, Conn, i32) -> *mut xkbc::ffi::xkb_state,
}

fn lib() -> Option<&'static Lib> {
    static LIB: OnceLock<Option<Lib>> = OnceLock::new();
    LIB.get_or_init(|| {
        // SAFETY: dlopen/dlsym with NUL-terminated names; the handle is never closed, so the
        // pointers stay valid for the process, and each is cast to its C prototype.
        unsafe {
            let handle = libc::dlopen(c"libxkbcommon-x11.so.0".as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL);
            if handle.is_null() {
                log::warn!("libxkbcommon-x11 not found: using the default keyboard layout");
                return None;
            }
            let sym = |name: &CStr| {
                let p = libc::dlsym(handle, name.as_ptr());
                (!p.is_null()).then_some(p)
            };
            Some(Lib {
                core_keyboard_device_id: std::mem::transmute::<*mut c_void, _>(
                    sym(c"xkb_x11_get_core_keyboard_device_id")?,
                ),
                keymap_new_from_device: std::mem::transmute::<*mut c_void, _>(sym(c"xkb_x11_keymap_new_from_device")?),
                state_new_from_device: std::mem::transmute::<*mut c_void, _>(sym(c"xkb_x11_state_new_from_device")?),
            })
        }
    })
    .as_ref()
}

pub(crate) fn core_keyboard_device_id(connection: impl AsRawXcbConnection) -> i32 {
    match lib() {
        // SAFETY: a live connection, as the prototype takes it.
        Some(l) => unsafe { (l.core_keyboard_device_id)(connection.as_raw_xcb_connection()) },
        None => -1,
    }
}

/// The device's keymap and state, or the default layout's when the library or the device has none.
pub(crate) fn state_from_device(
    context: &xkbc::Context,
    connection: impl AsRawXcbConnection,
    device_id: i32,
) -> Option<xkbc::State> {
    if let Some(l) = lib() {
        let conn = connection.as_raw_xcb_connection();
        // SAFETY: a live context and connection; a null keymap is checked before use, and each
        // returned pointer carries one reference, which the wrapper takes over.
        unsafe {
            let keymap =
                (l.keymap_new_from_device)(context.get_raw_ptr(), conn, device_id, xkbc::KEYMAP_COMPILE_NO_FLAGS);
            if !keymap.is_null() {
                let keymap = xkbc::Keymap::from_raw_ptr(keymap);
                let state = (l.state_new_from_device)(keymap.get_raw_ptr(), conn, device_id);
                if !state.is_null() {
                    return Some(xkbc::State::from_raw_ptr(state));
                }
            }
        }
    }
    // The shared context has no include paths, as keymaps normally come from the server.
    let named = xkbc::Context::new(xkbc::CONTEXT_NO_FLAGS);
    xkbc::Keymap::new_from_names(&named, "", "", "", "", None, xkbc::KEYMAP_COMPILE_NO_FLAGS)
        .map(|keymap| xkbc::State::new(&keymap))
}
