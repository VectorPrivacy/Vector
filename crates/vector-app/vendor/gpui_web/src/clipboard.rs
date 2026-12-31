//! The clipboard as the browser hands it out. It can only be read while a `paste` event is being
//! dispatched (or through the asynchronous API), so the event's contents are held for that long.

use std::cell::RefCell;

use gpui::ClipboardItem;

thread_local! {
    static PASTING: RefCell<Option<(ClipboardItem, Option<String>)>> = const { RefCell::new(None) };
    static COPYING: RefCell<Option<Option<ClipboardItem>>> = const { RefCell::new(None) };
}

/// What the paste now being dispatched carries.
pub(crate) fn pasting() -> Option<ClipboardItem> {
    PASTING.with_borrow(|p| p.as_ref().map(|(item, _)| item.clone()))
}

/// The styled form of the paste now being dispatched, which [`ClipboardItem`] has no room for.
pub fn pasted_html() -> Option<String> {
    PASTING.with_borrow(|p| p.as_ref().and_then(|(_, html)| html.clone()))
}

pub(crate) fn while_pasting<R>(item: ClipboardItem, html: Option<String>, run: impl FnOnce() -> R) -> R {
    PASTING.set(Some((item, html)));
    let out = run();
    PASTING.set(None);
    out
}

/// Hands a write to the copy in progress, if there is one, instead of the browser.
pub(crate) fn take_for_copy(item: &ClipboardItem) -> bool {
    COPYING.with_borrow_mut(|c| match c {
        Some(taken) => {
            *taken = Some(item.clone());
            true
        }
        None => false,
    })
}

/// What `run` writes to the clipboard, for a `copy` event to carry.
pub(crate) fn while_copying(run: impl FnOnce()) -> Option<ClipboardItem> {
    COPYING.set(Some(None));
    run();
    COPYING.take().flatten()
}
