//! The menu bar item: an `NSStatusItem` with a template image and an `NSMenu`.

use std::cell::RefCell;
use std::sync::OnceLock;

use futures::channel::mpsc::UnboundedSender;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool, ClassBuilder, Sel};
use objc2::{Encode, Encoding, class, msg_send, sel};
use objc2_foundation::NSString;

use super::icon::{self, Ink};
use super::{Backend, Event, Look};

/// The bar's thickness in points; the image is drawn at twice that for Retina.
const POINTS: f64 = 18.;

thread_local! {
    static EVENTS: RefCell<Option<UnboundedSender<Event>>> = const { RefCell::new(None) };
}

fn send(event: Event) {
    EVENTS.with(|e| {
        if let Some(tx) = e.borrow().as_ref() {
            let _ = tx.unbounded_send(event);
        }
    });
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Size {
    width: f64,
    height: f64,
}

// SAFETY: laid out as CGSize, two doubles.
unsafe impl Encode for Size {
    const ENCODING: Encoding = Encoding::Struct("CGSize", &[f64::ENCODING, f64::ENCODING]); // i18n-exempt: ABI and type encoding names
}

extern "C-unwind" fn open(_: &AnyObject, _: Sel, _: *mut AnyObject) { // i18n-exempt: ABI and type encoding names
    send(Event::Open);
}

extern "C-unwind" fn quit(_: &AnyObject, _: Sel, _: *mut AnyObject) { // i18n-exempt: ABI and type encoding names
    send(Event::Quit);
}

/// The menu items' target, sending what was picked to the client.
fn target_class() -> &'static AnyClass {
    static CLASS: OnceLock<usize> = OnceLock::new();
    let ptr = *CLASS.get_or_init(|| {
        let mut decl = ClassBuilder::new(c"VectorTrayTarget", class!(NSObject)).expect("VectorTrayTarget");
        // SAFETY: the signatures match the selectors' (an action takes its sender).
        unsafe {
            decl.add_method(sel!(trayOpen:), open as extern "C-unwind" fn(_, Sel, *mut AnyObject)); // i18n-exempt: ABI and type encoding names
            decl.add_method(sel!(trayQuit:), quit as extern "C-unwind" fn(_, Sel, *mut AnyObject)); // i18n-exempt: ABI and type encoding names
        }
        decl.register() as *const AnyClass as usize
    });
    // SAFETY: a registered class lives for the process.
    unsafe { &*(ptr as *const AnyClass) }
}

struct Tray {
    item: Retained<AnyObject>,
    target: Retained<AnyObject>,
}

pub(super) fn create(events: UnboundedSender<Event>) -> Option<Box<dyn Backend>> {
    EVENTS.with(|e| *e.borrow_mut() = Some(events));
    // SAFETY: AppKit on the main thread (GPUI's); the status bar keeps no reference of its own,
    // so the item is retained here for as long as it shows.
    unsafe {
        let bar: *mut AnyObject = msg_send![class!(NSStatusBar), systemStatusBar];
        let item: *mut AnyObject = msg_send![bar, statusItemWithLength: -2.0f64];
        let item = Retained::retain(item)?;
        let target: *mut AnyObject = msg_send![target_class(), new];
        let target = Retained::from_raw(target)?;
        Some(Box::new(Tray { item, target }))
    }
}

fn ns(text: &str) -> Retained<NSString> {
    NSString::from_str(text)
}

impl Backend for Tray {
    fn update(&mut self, look: &Look) {
        let ink = Ink::of(look.style, false);
        let picture = icon::picture(ink, look.unread > 0, (POINTS * 2.) as u32);
        let png = picture.png();
        // SAFETY: AppKit on the main thread; every object made here is owned (alloc/init) or
        // autoreleased into the run loop's pool, and handed to the item, which retains it.
        unsafe {
            let data: *mut AnyObject = msg_send![class!(NSData), dataWithBytes: png.as_ptr().cast::<std::ffi::c_void>(), length: png.len()];
            let image: *mut AnyObject = msg_send![class!(NSImage), alloc];
            let image: *mut AnyObject = msg_send![image, initWithData: data];
            let Some(image) = Retained::from_raw(image) else { return };
            let _: () = msg_send![&*image, setSize: Size { width: POINTS, height: POINTS }];
            let _: () = msg_send![&*image, setTemplate: Bool::new(ink == Ink::Template)];
            let title = ns(&look.title);
            let _: () = msg_send![&*image, setAccessibilityDescription: &*title];
            let button: *mut AnyObject = msg_send![&*self.item, button];
            if !button.is_null() {
                let _: () = msg_send![button, setImage: &*image];
                let tip = if look.unread_line.is_empty() { title.clone() } else { ns(&format!("{} · {}", look.title, look.unread_line)) };
                let _: () = msg_send![button, setToolTip: &*tip];
            }

            let menu: *mut AnyObject = msg_send![class!(NSMenu), alloc];
            let menu: *mut AnyObject = msg_send![menu, initWithTitle: &*title];
            let Some(menu) = Retained::from_raw(menu) else { return };
            let _: () = msg_send![&*menu, setAutoenablesItems: Bool::NO];
            let empty = ns("");
            let add = |label: &str, action: Option<Sel>, key: &NSString| {
                let item: *mut AnyObject = msg_send![class!(NSMenuItem), alloc];
                let label = ns(label);
                let item: *mut AnyObject = msg_send![item, initWithTitle: &*label, action: action, keyEquivalent: key];
                let Some(item) = Retained::from_raw(item) else { return };
                if action.is_some() {
                    let _: () = msg_send![&*item, setTarget: &*self.target];
                } else {
                    let _: () = msg_send![&*item, setEnabled: Bool::NO];
                }
                let _: () = msg_send![&*menu, addItem: &*item];
            };
            if !look.unread_line.is_empty() {
                add(&look.unread_line, None, &empty);
                let sep: *mut AnyObject = msg_send![class!(NSMenuItem), separatorItem];
                let _: () = msg_send![&*menu, addItem: sep];
            }
            add(&look.open, Some(sel!(trayOpen:)), &empty);
            let sep: *mut AnyObject = msg_send![class!(NSMenuItem), separatorItem];
            let _: () = msg_send![&*menu, addItem: sep];
            add(&look.quit, Some(sel!(trayQuit:)), &ns("q"));
            let _: () = msg_send![&*self.item, setMenu: &*menu];
        }
    }

    fn shown(&self) -> bool {
        true
    }

    #[cfg(feature = "devctl")]
    fn press(&self, label: &str) -> bool {
        // SAFETY: AppKit on the main thread; the menu is the item's own.
        unsafe {
            let menu: *mut AnyObject = msg_send![&*self.item, menu];
            if menu.is_null() {
                return false;
            }
            let title = ns(label);
            let index: isize = msg_send![menu, indexOfItemWithTitle: &*title];
            if index < 0 {
                return false;
            }
            let _: () = msg_send![menu, performActionForItemAtIndex: index];
            true
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        // SAFETY: AppKit on the main thread, removing the item this owns.
        unsafe {
            let bar: *mut AnyObject = msg_send![class!(NSStatusBar), systemStatusBar];
            let _: () = msg_send![bar, removeStatusItem: &*self.item];
        }
    }
}
