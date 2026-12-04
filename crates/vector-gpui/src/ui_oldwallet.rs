//! The retired wallet: past payments as chat history, the once-only notice, and the way to
//! its key export (`security::SecurityFlow::show_wallet_keys`).

use gpui::Context;
use serde_json::Value;

use super::{VectorApp, backend};
use crate::t;

impl VectorApp {
    /// The key export, over whatever is on screen.
    pub(crate) fn show_old_wallet(&mut self, cx: &mut Context<Self>) {
        let fixture = (!self.live).then(|| self.store.borrow().fixture_wallet.clone()).flatten();
        self.security.update(cx, |f, cx| f.show_wallet_keys(fixture, cx));
    }

    /// Whether the account had a wallet, read once per sign-in; the notice for one that did.
    pub(super) fn check_old_wallet(&mut self, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        let rx = backend::run(async { (backend::oldwallet::present(), backend::oldwallet::notice_due()) });
        cx.spawn(async move |this, cx| {
            let Ok((present, due)) = rx.await else { return };
            if !present {
                return;
            }
            this.update(cx, |this, cx| {
                this.store.borrow_mut().old_wallet = true;
                if due && this.popup.is_none() {
                    let mut p = crate::kit::Popup::notice(t::oldwallet_notice_title());
                    p.icon = Some("icons/pivx.svg");
                    p.text = Some(t::oldwallet_notice_text());
                    p.confirm = t::oldwallet_notice_export();
                    p.cancel = Some(t::oldwallet_notice_later());
                    this.popup = Some((p, super::PopupAct::OldWallet));
                    let _ = backend::run(async { backend::oldwallet::notice_seen() });
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A chat's past payments, as messages, once it opens.
    pub(super) fn payments_merge(&mut self, chat: String, cx: &mut Context<Self>) {
        if !self.live {
            let payments: Vec<Value> = self
                .store
                .borrow()
                .fixture_wallet
                .as_ref()
                .and_then(|w| w.get("payments"))
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or_default();
            let mut store = self.store.borrow_mut();
            for p in payments.iter().filter(|p| p.get("conversation_id").and_then(Value::as_str) == Some(chat.as_str())) {
                store.add_payment(&chat, p);
            }
            return;
        }
        if !self.store.borrow().old_wallet {
            return;
        }
        let c = chat.clone();
        let rx = backend::run(async move { backend::oldwallet::chat_payments(&c) });
        cx.spawn(async move |this, cx| {
            let Ok(payments) = rx.await else { return };
            if payments.is_empty() {
                return;
            }
            this.update(cx, |this, cx| {
                {
                    let mut store = this.store.borrow_mut();
                    for p in &payments {
                        store.add_payment(&chat, p);
                    }
                }
                if this.open.as_deref() == Some(chat.as_str()) {
                    this.refresh_rows(true);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A payment someone still sends from an older client: history in its chat.
    pub(super) fn payment_received(&mut self, payload: &Value, cx: &mut Context<Self>) {
        let Some(chat) = payload.get("conversation_id").and_then(Value::as_str).map(String::from) else { return };
        let chat = if chat.starts_with("npub1") || chat.len() != 64 {
            chat
        } else {
            nostr_sdk::prelude::PublicKey::from_hex(&chat)
                .ok()
                .and_then(|k| nostr_sdk::prelude::ToBech32::to_bech32(&k).ok())
                .unwrap_or(chat)
        };
        let added = {
            let mut store = self.store.borrow_mut();
            store.old_wallet = true;
            store.add_payment(&chat, payload)
        };
        if added && self.open.as_deref() == Some(chat.as_str()) {
            self.refresh_rows(true);
        }
        cx.notify();
    }
}
