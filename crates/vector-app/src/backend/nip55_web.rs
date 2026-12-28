//! Accounts whose identity lives in a browser signer extension (NIP-07, `window.nostr`): nothing
//! secret is stored here, and every signature is the extension's. The web build's stand-in for
//! the phone's signer app, behind the same calls.

use js_sys::{Array, Function, Promise, Reflect};
use nostr_sdk::prelude::*;
use serde_json::Value;
use vector_core::signer::{BoxedFuture, SignerError, SignerFault};
use vector_core::{SignerKind, db};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use zeroize::Zeroizing;

const SIGNER_NAME: &str = "browser-extension"; // i18n-exempt: stored signer id, shared with v0.5.2

/// Long enough for a person to read and approve the extension's prompt.
const TIMEOUT_MS: i32 = 300_000;

/// Extensions add `window.nostr` in their own time, some after the page has run.
const INJECTION_WAIT: std::time::Duration = std::time::Duration::from_secs(3);

/// [`installed`], giving a slow extension its chance.
async fn arrived() -> bool {
    let until = web_time::Instant::now() + INJECTION_WAIT;
    while !installed() {
        if web_time::Instant::now() >= until {
            return false;
        }
        vector_core::rt::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    true
}

fn nostr() -> Option<JsValue> {
    Reflect::get(&js_sys::global(), &"nostr".into()).ok().filter(JsValue::is_object) // i18n-exempt: JS global
}

fn method(target: &JsValue, name: &str) -> Option<Function> {
    Reflect::get(target, &name.into()).ok()?.dyn_into().ok()
}

/// An extension that can sign in: gift-wrapped DMs need NIP-44.
pub fn installed() -> bool {
    nostr().is_some_and(|n| {
        method(&n, "signEvent").is_some()
            && Reflect::get(&n, &"nip44".into()).ok().filter(JsValue::is_object).is_some_and(|m| method(&m, "decrypt").is_some())
    })
}

/// The signer card's dot.
pub fn dot() -> &'static str {
    if installed() { "online" } else { "offline" }
}

pub fn status() -> Option<(String, bool)> {
    if db::get_signer_type().ok()?.as_str() != SignerKind::Nip07.as_setting_str() {
        return None;
    }
    let hex = db::get_nip55_user_pubkey().ok().flatten()?;
    let npub = PublicKey::from_hex(&hex).ok()?.to_bech32().ok()?;
    Some((npub, installed()))
}

fn missing() -> SignerError {
    SignerError::unavailable(crate::t::login_extension_missing())
}

async fn ask(name: &'static str, params: Value) -> Result<Value, SignerError> {
    if nostr().is_none() {
        arrived().await;
    }
    let n = nostr().ok_or_else(missing)?;
    let (target, f) = match name.split_once('.') {
        Some((ns, m)) => {
            let sub = Reflect::get(&n, &ns.into()).map_err(|_| missing())?;
            let f = method(&sub, m);
            (sub, f)
        }
        None => {
            let f = method(&n, name);
            (n, f)
        }
    };
    let f = f.ok_or_else(missing)?;
    let args: Array = js_sys::JSON::parse(&params.to_string()).map_err(describe)?.unchecked_into();
    let call = f.apply(&target, &args).map_err(describe)?;
    let timeout = Promise::new(&mut |_, reject| {
        if let Some(w) = web_sys::window() {
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&reject, TIMEOUT_MS);
        }
    });
    let raced = Promise::race(&Array::of2(&Promise::resolve(&call), &timeout));
    // Only the timeout rejects with nothing.
    let answer = JsFuture::from(raced)
        .await
        .map_err(|e| if e.is_undefined() { SignerError::unavailable(crate::t::login_extension_timeout()) } else { describe(e) })?;
    if answer.is_undefined() {
        return Err(SignerError::backend("the extension answered with nothing")); // i18n-exempt: developer error
    }
    let text = js_sys::JSON::stringify(&answer).map_err(describe)?.as_string().unwrap_or_default();
    serde_json::from_str(&text).map_err(SignerError::backend)
}

/// Extensions word a refusal their own way: say what happened and what to do.
fn describe(e: JsValue) -> SignerError {
    let raw = Reflect::get(&e, &"message".into()).ok().and_then(|m| m.as_string()).or_else(|| e.as_string()).unwrap_or_default();
    let lower = raw.to_ascii_lowercase();
    let refused = ["permission", "denied", "deny", "reject", "refus", "not allowed", "declin", "cancel", "unauthori", "blocked"]; // i18n-exempt: matched, not shown
    if raw.is_empty() || refused.iter().any(|w| lower.contains(w)) {
        SignerError::of(SignerFault::Refused, crate::t::login_extension_refused())
    } else {
        SignerError::backend(raw)
    }
}

/// The page's `window.nostr` lives on the main thread, where the app runs: each request is
/// started there and its answer sent back over a channel, so the signer's future stays `Send`.
struct PageNip07;

impl vector_core::Nip07Backend for PageNip07 {
    fn request(&self, method: &'static str, params: Value) -> BoxedFuture<'static, Result<Value, SignerError>> {
        let (tx, rx) = tokio::sync::oneshot::channel();
        if web_sys::window().is_some() {
            wasm_bindgen_futures::spawn_local(async move {
                let _ = tx.send(ask(method, params).await);
            });
        } else {
            let _ = tx.send(Err(missing()));
        }
        Box::pin(async move { rx.await.unwrap_or_else(|_| Err(missing())) })
    }
}

fn install() {
    vector_core::set_nip07_backend(Box::new(PageNip07));
}

/// Pair with the extension, then stage the account for its security step, as a key import
/// would. An identity already on this device becomes the one to unlock instead.
pub async fn login() -> Result<super::account::Imported, String> {
    use super::account::{self, Imported};
    super::security::refuse_if_migrating()?;
    install();
    if !arrived().await {
        return Err(crate::t::login_extension_missing().into());
    }
    if vector_core::state::nostr_client().is_some() {
        return Err(crate::t::login_already_signed_in().into());
    }
    let pk = vector_core::nip07_get_public_key().await?;
    let npub = pk.to_bech32().map_err(|e| e.to_string())?;
    if account::is_committed(&npub) {
        db::write_active_account_file(&npub)?;
        return Ok(Imported::Existing(npub));
    }
    vector_core::set_pending_nip55_setup(pk.to_hex(), SIGNER_NAME.into());
    vector_core::set_signer_kind(SignerKind::Nip07);
    vector_core::state::set_my_public_key(pk);
    account::install_client();
    account::insert_own_profile(&npub).await;
    account::set_pending(npub.clone());
    Ok(Imported::Staged(npub))
}

/// The staged extension account's commit: a key, when it has one, opens only the local data,
/// proven later by the canary it seals.
pub(super) async fn commit(
    sealed: Option<(Zeroizing<[u8; 32]>, vector_core::crypto::Kdf)>,
    security_type: &str,
    wrap: Option<String>,
) -> Result<(), String> {
    let (hex, name) = vector_core::pending_nip55_setup().ok_or_else(|| crate::t::login_signer_setup_lost().to_string())?;
    super::account::open_pending().await?;
    let canary = sealed
        .as_ref()
        .map(|(key, _)| vector_core::crypto::encrypt_with_key(db::at_rest::NIP55_PIN_CANARY, key))
        .transpose()?;
    let kdf_row = sealed.as_ref().and_then(|(_, kdf)| kdf.descriptor());
    let encrypted = sealed.is_some();
    db::commit_external_signer_setup(
        SignerKind::Nip07,
        &hex,
        &name,
        encrypted,
        encrypted.then_some(security_type),
        wrap.as_deref(),
        canary.as_deref(),
        kdf_row.as_deref(),
    )?;
    vector_core::clear_pending_nip55_setup();
    if let Some((key, _)) = &sealed {
        vector_core::ENCRYPTION_KEY.set(**key, &[&vector_core::MY_SECRET_KEY]);
    }
    vector_core::state::set_encryption_enabled(encrypted);
    super::account::touch_last_active();
    vector_core::blossom_servers::refresh_cache();
    Ok(())
}

/// Opening an extension account: the signer is the page's extension from here on.
pub(super) fn adopt() {
    install();
    vector_core::set_signer_kind(SignerKind::Nip07);
}

/// Ask the extension again, as after it was re-enabled or its permission revoked. A different
/// identity is refused: this account's data must never mix with another's.
pub async fn reauthorize() -> Result<(), String> {
    if vector_core::signer_kind() != SignerKind::Nip07 {
        return Err(crate::t::settings_signer_not_offline().into());
    }
    install();
    if !arrived().await {
        return Err(crate::t::login_extension_missing().into());
    }
    let expected = db::get_nip55_user_pubkey()?
        .ok_or_else(|| crate::t::login_signer_setup_lost().to_string())?
        .to_ascii_lowercase();
    let pk = vector_core::nip07_get_public_key().await?;
    if pk.to_hex() != expected {
        return Err(crate::t::settings_signer_other_identity().into());
    }
    Ok(())
}
