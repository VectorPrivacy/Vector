//! WebKitGTK before 2.55 hands a page X and Y traded for the controllers libmanette maps; those it
//! passes raw come out right. `overlay/pads.js` trades them back.

use std::ffi::{CStr, c_char, c_int, c_void};

/// Tells a page's `pads.js` how this engine and the pads plugged in now report.
pub fn script() -> String {
    // SAFETY: plain getters on the linked WebKitGTK.
    let engine = unsafe { (webkit2gtk::ffi::webkit_get_major_version(), webkit2gtk::ffi::webkit_get_minor_version()) };
    let trade = engine < (2, 55);
    let raw = if trade { raw_pads() } else { Vec::new() };
    let raw: serde_json::Map<String, serde_json::Value> = raw.into_iter().map(|name| (name, true.into())).collect();
    // `xy` tells a game the two are right, so it does not trade them itself.
    format!("window.__vectorPads&&(__vectorPads.trade={trade},__vectorPads.asIs={},__vectorPads.xy=true)", serde_json::Value::Object(raw)) // i18n-exempt: script
}

/// The names of the pads libmanette has no mapping for. Empty where it can't say.
fn raw_pads() -> Vec<String> {
    type New = unsafe extern "C" fn() -> *mut c_void;
    type Iterate = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
    type Next = unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> c_int;
    type Free = unsafe extern "C" fn(*mut c_void);
    type Name = unsafe extern "C" fn(*mut c_void) -> *const c_char;
    type Supports = unsafe extern "C" fn(*mut c_void) -> c_int;
    type Mapping = unsafe extern "C" fn(*mut c_void) -> *mut c_char;
    type Guid = unsafe extern "C" fn(*mut c_void) -> *const c_char;
    type Looked = unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_char;
    let mut raw = Vec::new();
    // SAFETY: each symbol is used by its documented signature; the monitor and its strings are ours
    // to release, its devices are not.
    unsafe {
        // WebKitGTK has it loaded already.
        let lib = libc::dlopen(c"libmanette-0.2.so.0".as_ptr(), libc::RTLD_NOW); // i18n-exempt: a library
        if lib.is_null() {
            return raw;
        }
        let symbol = |name: &CStr| {
            let found = libc::dlsym(lib, name.as_ptr());
            (!found.is_null()).then_some(found)
        };
        let (Some(new), Some(iterate), Some(next), Some(free), Some(name)) = (
            symbol(c"manette_monitor_new"),
            symbol(c"manette_monitor_iterate"),
            symbol(c"manette_monitor_iter_next"),
            symbol(c"manette_monitor_iter_free"),
            symbol(c"manette_device_get_name"),
        ) else {
            return raw;
        };
        let new: New = std::mem::transmute(new);
        let iterate: Iterate = std::mem::transmute(iterate);
        let next: Next = std::mem::transmute(next);
        let free: Free = std::mem::transmute(free);
        let name: Name = std::mem::transmute(name);
        // 0.2.8 asks the device; older ones only its mapping manager, by the device's GUID.
        let mapping: Option<Mapping> = symbol(c"manette_device_get_mapping").map(|f| std::mem::transmute(f));
        let mut manager = std::ptr::null_mut();
        let mut by_guid: Option<(Guid, Looked)> = None;
        if mapping.is_none() {
            let (Some(make), Some(guid), Some(look)) =
                (symbol(c"manette_mapping_manager_new"), symbol(c"manette_device_get_guid"), symbol(c"manette_mapping_manager_get_mapping"))
            else {
                return raw;
            };
            let make: New = std::mem::transmute(make);
            manager = make();
            if manager.is_null() {
                return raw;
            }
            by_guid = Some((std::mem::transmute(guid), std::mem::transmute(look)));
        }
        // Devices it reads itself take no mapping and report as mapped ones do.
        let supports: Option<Supports> = symbol(c"manette_device_supports_mapping").map(|f| std::mem::transmute(f));
        let monitor = new();
        if monitor.is_null() {
            return raw;
        }
        let devices = iterate(monitor);
        let mut device = std::ptr::null_mut();
        while !devices.is_null() && next(devices, &mut device) != 0 {
            if supports.is_some_and(|s| s(device) == 0) {
                continue;
            }
            let found = match (mapping, by_guid) {
                (Some(mapping), _) => mapping(device),
                (None, Some((guid, look))) => look(manager, guid(device)),
                (None, None) => continue,
            };
            if !found.is_null() {
                libc::free(found.cast());
                continue;
            }
            let called = name(device);
            if !called.is_null() {
                raw.push(CStr::from_ptr(called).to_string_lossy().into_owned());
            }
        }
        if !devices.is_null() {
            free(devices);
        }
        webkit2gtk::glib::gobject_ffi::g_object_unref(monitor.cast());
        if !manager.is_null() {
            webkit2gtk::glib::gobject_ffi::g_object_unref(manager.cast());
        }
    }
    raw
}
