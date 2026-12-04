//! The retired wallet's key export: a warning, the account's credential where it has one,
//! then each key as WIF with a QR code, the codes received in chats, and import steps.

use std::sync::Arc;

use super::*;
use crate::backend::oldwallet::Export;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Copied {
    Key(usize),
    Code(usize),
    All,
}

pub(super) struct WalletKeys {
    proceed: Option<oneshot::Sender<bool>>,
    export: Option<Export>,
    /// The key whose QR code shows, and its picture.
    qr: Option<(usize, Arc<gpui::RenderImage>)>,
    copied: Option<(Copied, u32)>,
    copies: u32,
}

const QR_SIDE: f32 = 220.;

impl SecurityFlow {
    pub fn show_wallet_keys(&mut self, fixture: Option<serde_json::Value>, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        cx.spawn(async move |this, cx| {
            show_wallet_keys(&this, fixture, cx).await;
            this.update(cx, |f, _| f.busy = false).ok();
        })
        .detach();
    }

    pub(super) fn close_wallet(&mut self, cx: &mut Context<Self>) {
        if let Some(w) = self.wallet.take()
            && let Some(tx) = w.proceed
        {
            let _ = tx.send(false);
        }
        cx.notify();
    }

    fn copy_wallet(&mut self, what: Copied, cx: &mut Context<Self>) {
        let Some(w) = self.wallet.as_mut() else { return };
        let Some(e) = w.export.as_ref() else { return };
        let text = Zeroizing::new(match what {
            Copied::Key(i) => e.keys.get(i).map(|k| k.wif.to_string()).unwrap_or_default(),
            Copied::Code(i) => e.codes.get(i).map(|c| c.code.to_string()).unwrap_or_default(),
            Copied::All => e.keys.iter().map(|k| k.wif.as_str()).collect::<Vec<_>>().join("\n"),
        });
        if text.is_empty() {
            return;
        }
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.to_string()));
        w.copies += 1;
        let tick = w.copies;
        w.copied = Some((what, tick));
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(1600)).await;
            this.update(cx, |f, cx| {
                if let Some(w) = f.wallet.as_mut()
                    && w.copied.is_some_and(|(_, t)| t == tick)
                {
                    w.copied = None;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn toggle_qr(&mut self, i: usize, scale: f32, cx: &mut Context<Self>) {
        let Some(w) = self.wallet.as_mut() else { return };
        if w.qr.as_ref().is_some_and(|(at, _)| *at == i) {
            w.qr = None;
        } else if let Some(k) = w.export.as_ref().and_then(|e| e.keys.get(i)) {
            w.qr = crate::qr::image(&k.wif, (QR_SIDE * scale).round() as u32).map(|img| (i, img));
        }
        cx.notify();
    }

    pub(super) fn wallet_card(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let w = self.wallet.as_ref()?;
        let me = cx.entity().downgrade();
        let close = {
            let me = me.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
                me.update(cx, |f, cx| f.close_wallet(cx)).ok();
            }
        };
        let title = if w.export.is_some() { t::oldwallet_title() } else { t::oldwallet_ask() };
        let mut card = card("wallet-card").child(head("icons/key.svg", title, Some(Box::new(close.clone()))));
        let Some(e) = w.export.as_ref() else {
            let me = me.clone();
            card = card.child(lead(t::oldwallet_warning(), false)).child(
                actions()
                    .child(button("wallet-proceed", t::oldwallet_proceed(), false, true, move |_, _, cx| {
                        me.update(cx, |f, cx| {
                            if let Some(tx) = f.wallet.as_mut().and_then(|w| w.proceed.take()) {
                                let _ = tx.send(true);
                            }
                            cx.notify();
                        })
                        .ok();
                    }))
                    .child(button("wallet-cancel", t::dialog_cancel(), true, true, close)),
            );
            return Some(overlay("wallet-overlay", 12, card));
        };
        let scale = window.scale_factor();
        let done = |what: Copied| w.copied.is_some_and(|(c, _)| c == what);
        let pill = |id: SharedString, label: SharedString, glyph: &'static str, on: bool, what: Copied| {
            let me = me.clone();
            div()
                .id(id)
                .h(px(25.))
                .px(px(10.))
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(6.))
                .rounded_full()
                .bg(c(0x1b1c1d))
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if on { c(ACCENT) } else { white_a(0.8) })
                .hover(|d| d.bg(c(0x232425)).text_color(if on { c(ACCENT) } else { c(0xffffff) }))
                .cursor_pointer()
                .on_click(move |_, _, cx| {
                    me.update(cx, |f, cx| match what {
                        Copied::Key(i) if glyph == "ui/qr.svg" => f.toggle_qr(i, scale, cx),
                        _ => f.copy_wallet(what, cx),
                    })
                    .ok();
                })
                .child(svg().path(if on && glyph == "icons/copy.svg" { "icons/check.svg" } else { glyph }).size(px(13.)).text_color(if on { c(ACCENT) } else { white_a(0.8) }))
                .child(label)
        };
        let section = |title: SharedString| {
            div()
                .text_size(px(11.))
                .font_weight(FontWeight::BOLD)
                .text_color(white_a(0.45))
                .child(kit::spaced(title.to_uppercase(), 0.6))
        };
        let boxed = || div().rounded(px(12.)).border_1().border_color(c(0x232526)).bg(c(0x161718));
        let mono = |s: SharedString| {
            div()
                .min_w_0()
                .font_family(crate::markdown::MONO)
                .text_size(px(12.5))
                .line_height(px(19.))
                .child(s)
        };

        card = card.child(
            boxed()
                .px(px(14.))
                .py(px(12.))
                .flex()
                .items_center()
                .justify_between()
                .child(lead(t::oldwallet_total(), false))
                .child(
                    div()
                        .text_size(px(18.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(t::oldwallet_amount(e.total())),
                ),
        );

        let mut body = div().flex().flex_col().gap(px(14.));
        if e.keys.is_empty() && e.codes.is_empty() {
            body = body.child(lead(t::oldwallet_none(), false));
        }
        if !e.keys.is_empty() {
            body = body.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(section(t::oldwallet_keys()))
                    .child(pill("wallet-copy-all".into(), if done(Copied::All) { t::oldwallet_copied_all() } else { t::oldwallet_copy_all() }, "icons/copy.svg", done(Copied::All), Copied::All)),
            );
            for (i, k) in e.keys.iter().enumerate() {
                let shown = w.qr.as_ref().filter(|(at, _)| *at == i).map(|(_, img)| img.clone());
                let meta = if k.sent {
                    format!("{} · {}", t::oldwallet_key_amount(k.amount), t::oldwallet_key_sent())
                } else {
                    t::oldwallet_key_amount(k.amount).to_string()
                };
                body = body.child(
                    boxed()
                        .px(px(14.))
                        .py(px(12.))
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .text_size(px(12.))
                                .line_height(px(17.))
                                .text_color(white_a(0.55))
                                .child(mono(SharedString::from(k.address.clone())))
                                .child(div().child(meta)),
                        )
                        .child(mono(SharedString::from(k.wif.to_string())).text_color(c(0xffffff)))
                        .child(
                            div()
                                .flex()
                                .gap(px(8.))
                                .child(pill(SharedString::from(format!("wallet-copy-{i}")), if done(Copied::Key(i)) { t::copied() } else { t::security_keys_copy() }, "icons/copy.svg", done(Copied::Key(i)), Copied::Key(i)))
                                .child(pill(SharedString::from(format!("wallet-qr-{i}")), t::oldwallet_qr(), "ui/qr.svg", shown.is_some(), Copied::Key(i))),
                        )
                        .children(shown.map(|img| {
                            div()
                                .self_center()
                                .p(px(12.))
                                .rounded(px(10.))
                                .bg(c(0xffffff))
                                .child(crate::pic::img(img).size(px(QR_SIDE)))
                        })),
                );
            }
        }
        if !e.codes.is_empty() {
            body = body.child(section(t::oldwallet_codes())).child(lead(t::oldwallet_codes_hint(), false));
            for (i, code) in e.codes.iter().enumerate() {
                body = body.child(
                    boxed()
                        .px(px(14.))
                        .py(px(10.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(mono(SharedString::from(code.code.to_string())).flex_1().text_color(c(0xffffff)))
                        .child(div().text_size(px(12.)).text_color(white_a(0.55)).child(t::oldwallet_key_amount(code.amount)))
                        .child(pill(SharedString::from(format!("wallet-code-{i}")), if done(Copied::Code(i)) { t::copied() } else { t::security_keys_copy() }, "icons/copy.svg", done(Copied::Code(i)), Copied::Code(i))),
                );
            }
        }
        body = body
            .child(section(t::oldwallet_how()))
            .child(lead_rich(&t::oldwallet_how_mpw()))
            .child(lead_rich(&t::oldwallet_how_core()));
        let tall = (f32::from(window.viewport_size().height) - 260.).max(200.);
        card = card
            .child(div().id("wallet-scroll").max_h(px(tall)).overflow_y_scroll().child(body))
            .child(actions().child(button("wallet-done", t::security_keys_done(), false, true, close)));
        Some(overlay("wallet-overlay", 12, card))
    }
}

async fn show_wallet_keys(this: &This, fixture: Option<serde_json::Value>, cx: &mut AsyncApp) {
    let (tx, rx) = oneshot::channel();
    let opened = this.update(cx, |f, cx| {
        f.wallet = Some(WalletKeys { proceed: Some(tx), export: None, qr: None, copied: None, copies: 0 });
        cx.notify();
    });
    if opened.is_err() || !rx.await.unwrap_or(false) {
        return;
    }
    let live = this.read_with(cx, |f, _| f.live).unwrap_or(false);
    let first: Result<Export, String> = if live {
        backend::run(backend::oldwallet::export(None)).await.unwrap_or_else(|_| Err("cancelled".into()))
    } else {
        Ok(backend::oldwallet::fixture(&fixture.unwrap_or_default()))
    };
    let result = match first {
        Err(e) if e == REQUIRED => {
            let kind = kind(this, cx);
            with_current(
                this,
                cx,
                &t::oldwallet_enter(),
                by(&kind, t::oldwallet_lead_pin, t::oldwallet_lead_password).into(),
                |cred| backend::run(backend::oldwallet::export(Some(cred))),
            )
            .await
        }
        other => other.map(Some),
    };
    match result {
        Ok(Some(export)) => {
            this.update(cx, |f, cx| {
                if let Some(w) = f.wallet.as_mut() {
                    w.export = Some(export);
                }
                cx.notify();
            })
            .ok();
        }
        Ok(None) => {
            this.update(cx, |f, cx| f.close_wallet(cx)).ok();
        }
        Err(e) if e == CANCELLED => {
            this.update(cx, |f, cx| f.close_wallet(cx)).ok();
        }
        Err(e) => {
            this.update(cx, |f, cx| f.close_wallet(cx)).ok();
            notice(this, cx, &t::oldwallet_failed(), e).await;
        }
    }
}
