//! Vector Web's unlock field as a real form over the drawn one: password managers only see
//! inputs in the page.

use futures::StreamExt as _;
use futures::channel::mpsc;
use gpui::{Bounds, Pixels, Rgba};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
let at = null;
export function password_show(account, masked, x, y, width, height, ground, ink, placeholder, on) {
    const canvas = document.querySelector('canvas');
    if (!canvas) return;
    if (!at) {
        const form = document.createElement('form');
        form.style.cssText = 'position:fixed;margin:0;z-index:10';
        const input = (type, name, autocomplete) => {
            const el = document.createElement('input');
            el.type = type;
            el.name = el.id = name;
            el.autocomplete = autocomplete;
            el.spellcheck = false;
            el.setAttribute('autocapitalize', 'off');
            form.append(el);
            return el;
        };
        // Which account the saved password belongs to; off screen rather than hidden, which managers skip.
        const user = input('text', 'username', 'username');
        user.readOnly = true;
        user.tabIndex = -1;
        user.setAttribute('aria-hidden', 'true');
        user.style.cssText = 'position:absolute;left:-9999px;width:1px;height:1px';
        const pass = input('password', 'password', 'current-password');
        const go = document.createElement('button');
        go.type = 'submit';
        go.hidden = true;
        form.append(go);
        pass.addEventListener('input', () => at && at.on(pass.value, false));
        pass.addEventListener('change', () => at && at.on(pass.value, false));
        form.addEventListener('submit', (e) => {
            e.preventDefault();
            if (at) at.on(pass.value, true);
        });
        // Presses on the drawn page hand focus to its own hidden input: take it back.
        const back = (e) => {
            if (e.target !== pass && e.target instanceof HTMLTextAreaElement) setTimeout(() => at && pass.focus({ preventScroll: true }), 0);
        };
        document.addEventListener('focusin', back);
        document.body.append(form);
        at = { form, user, pass, back };
        setTimeout(() => at && pass.focus({ preventScroll: true }), 0);
    }
    at.on = on;
    const { form, user, pass } = at;
    const r = canvas.getBoundingClientRect();
    Object.assign(form.style, { left: `${r.left + x}px`, top: `${r.top + y}px`, width: `${width}px`, height: `${height}px` });
    pass.style.cssText = `box-sizing:border-box;width:100%;height:100%;margin:0;padding:0;border:0;outline:0;`
        + `font:${masked ? 20 : 16}px system-ui,sans-serif;background:${ground};color:${ink};caret-color:${ink};`
        + '-webkit-user-select:text;user-select:text';
    if (user.value !== account) user.value = account;
    pass.placeholder = placeholder;
    pass.setAttribute('aria-label', placeholder);
    const type = masked ? 'password' : 'text';
    if (pass.type !== type) pass.type = type;
}
export function password_clear() { if (at) at.pass.value = ''; }
export function password_hide() {
    if (!at) return;
    const { form, pass, back } = at;
    at = null;
    document.removeEventListener('focusin', back);
    form.remove();
    pass.value = '';
}
"#)]
extern "C" {
    #[allow(clippy::too_many_arguments)]
    fn password_show(
        account: &str,
        masked: bool,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        ground: &str,
        ink: &str,
        placeholder: &str,
        on: &js_sys::Function,
    );
    fn password_clear();
    fn password_hide();
}

/// The form in the page, gone when this is dropped.
pub struct Field {
    on: Closure<dyn Fn(String, bool)>,
    account: String,
}

/// What the page's field holds, and whether it was submitted.
pub type Typed = (zeroize::Zeroizing<String>, bool);

impl Field {
    pub fn new(account: String) -> (Self, impl futures::Stream<Item = Typed> + Unpin) {
        let (tx, rx) = mpsc::unbounded();
        let on = Closure::new(move |value: String, submitted| {
            let _ = tx.unbounded_send((zeroize::Zeroizing::new(value), submitted));
        });
        (Self { on, account }, rx.fuse())
    }

    pub fn show(&self, masked: bool, at: Bounds<Pixels>, ground: Rgba, ink: Rgba, placeholder: &str) {
        let css = |c: Rgba| format!("rgb({},{},{})", (c.r * 255.) as u8, (c.g * 255.) as u8, (c.b * 255.) as u8);
        password_show(
            &self.account,
            masked,
            at.origin.x.into(),
            at.origin.y.into(),
            at.size.width.into(),
            at.size.height.into(),
            &css(ground),
            &css(ink),
            placeholder,
            self.on.as_ref().unchecked_ref(),
        );
    }

    pub fn clear(&self) {
        password_clear();
    }
}

impl Drop for Field {
    fn drop(&mut self) {
        password_hide();
    }
}
