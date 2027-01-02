//! Sealed push between two clients on real relays. `phone` adopts a Web Push subscription and
//! writes to `friend`, which hands `friend` its ticket. `friend` replies; the push request it
//! publishes must reach the pusher's relays, open with the pusher's key, and decrypt on the
//! phone's subscription to a notice the phone attributes to `friend`. Build with
//! `VECTOR_PUSHER=956acc5542eddda6dd78820f8dd79321e838876f0044596cfe1bec79838ea6ee` (and
//! `VECTOR_PUSHER_RELAYS` to taste) so requests go to this lab's throwaway pusher, never a real one.

use crate::{bot, Checks, Lab};
use base64::Engine;
use nostr_sdk::prelude::*;
use std::time::Duration;
use vector_sdk::*;

pub const PUSHER_SECRET: &str = "4a3fa04c3dac7b92dd2f2d5cc86be1a84fbf761321b9c31ab618dc300a51500a";

pub fn b64(b: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b)
}

/// The relays this build's pusher listens on.
pub fn relays() -> Vec<String> {
    option_env!("VECTOR_PUSHER_RELAYS").map_or_else(
        || vector_push::DEFAULT_PUSHER_RELAYS.iter().map(|r| r.to_string()).collect(),
        |r| r.split(',').map(|s| s.trim().to_string()).collect(),
    )
}

/// A browser's side of a push subscription.
pub fn subscription() -> (p256::SecretKey, [u8; 16]) {
    let ua = loop {
        if let Ok(key) = p256::SecretKey::from_slice(&rand::random::<[u8; 32]>()) {
            break key;
        }
    };
    (ua, rand::random())
}

pub fn ua_of(b64: &str) -> p256::SecretKey {
    p256::SecretKey::from_slice(&vector_push::unb64url(b64).unwrap()).unwrap()
}

pub fn device(ua: &p256::SecretKey, auth: &[u8]) -> vector_core::push::Device {
    let id = b64(&rand::random::<[u8; 12]>());
    vector_core::push::Device {
        endpoint: format!("https://web.push.apple.com/vector-lab-not-a-device-{id}"),
        id,
        p256dh: b64(p256::elliptic_curve::sec1::ToSec1Point::to_sec1_point(&ua.public_key(), false).as_bytes()),
        auth: b64(auth),
        vapid: vector_push::vapid::generate().0,
        origin: "https://vectorapp.io".into(),
    }
}

pub async fn run(role: &str, lab: Lab) {
    match role {
        "phone" => phone(lab).await,
        _ => friend(lab).await,
    }
}

async fn phone(lab: Lab) {
    let mut checks = Checks::new(&lab, "phone");
    let ours = Keys::parse(PUSHER_SECRET).unwrap().public_key().to_hex();
    if option_env!("VECTOR_PUSHER") != Some(ours.as_str()) {
        checks.check("built for the lab's pusher", false, format!("rebuild with VECTOR_PUSHER={ours}"));
        lab.put("phone-done", "1");
        return;
    }
    let (bot, _seen) = bot(&lab, "phone").await;
    let _ = vector_core::inbox_relays::publish_inbox_relays(&vector_core::state::nostr_client().unwrap()).await;
    lab.put("npub-phone", bot.npub());
    let friend = lab.wait("npub-friend", 300).await.expect("friend's npub");

    let (ua, auth) = subscription();
    let device = device(&ua, &auth);
    let adopted = vector_core::push::adopt(device).await;
    checks.check("adopt", adopted.is_ok(), crate::outcome(&adopted));

    let pusher = Keys::parse(PUSHER_SECRET).unwrap();
    let relays = relays();
    let watch = vector_core::nostr_client_builder().build();
    for r in relays.iter() {
        let _ = watch.add_relay(r.as_str()).await;
    }
    watch.connect().and_wait(Duration::from_secs(10)).await;
    let _ = watch.subscribe(Filter::new().kind(Kind::Custom(vector_push::request::KIND)).pubkey(pusher.public_key()).since(Timestamp::now())).await;
    let mut notes = watch.notifications();

    let sent = bot.dm(friend.as_str()).send("push lab: hello from the phone").await;
    checks.check("DM friend", sent.is_ok(), crate::outcome(&sent));
    lab.put("phone-wrote", "1");

    let deadline = tokio::time::Instant::now() + Duration::from_secs(180);
    let mut got = None;
    while got.is_none() {
        let Ok(Some(n)) = tokio::time::timeout_at(deadline, futures_util::StreamExt::next(&mut notes)).await else { break };
        if let ClientNotification::Event { event, .. } = n {
            match vector_push::Incoming::open(&pusher, &event) {
                Ok(vector_push::Incoming::Push(req)) => got = Some(req),
                Ok(vector_push::Incoming::Control(_)) => checks.note("control", "a hold/release reached the pusher"),
                Ok(vector_push::Incoming::Bell(_)) => checks.note("bell", "a Community request reached the DM pusher"),
                Ok(vector_push::Incoming::Lease(_)) => checks.note("lease", "a computer held the phone"),
                Err(e) => checks.note("unreadable request", e.to_string()),
            }
        }
    }
    checks.check("request reached the pusher's relays", got.is_some(), "");
    if let Some(req) = got {
        let body = req.body().map_err(|e| e.to_string());
        let plain = body.and_then(|b| vector_push::webpush::decrypt(&ua, &auth, &b).map_err(|e| e.to_string()));
        checks.check("body decrypts on the subscription", plain.is_ok(), crate::outcome(&plain));
        if let Ok(plain) = plain {
            checks.note("payload", String::from_utf8_lossy(&plain).to_string());
            let who = vector_core::push::receive(&plain);
            checks.check("notice names the friend", who.as_ref().map(|(n, _)| n.as_str()) == Some(friend.as_str()), format!("{who:?}"));
        }
    }
    lab.put("phone-done", "1");
}

async fn friend(lab: Lab) {
    let mut checks = Checks::new(&lab, "friend");
    vector_core::requests::enable_shield();
    let (bot, seen) = bot(&lab, "friend").await;
    let _ = vector_core::inbox_relays::publish_inbox_relays(&vector_core::state::nostr_client().unwrap()).await;
    lab.put("npub-friend", bot.npub());
    let phone = lab.wait("npub-phone", 300).await.expect("phone's npub");
    let heard = seen
        .wait_for(120, |e| matches!(e, BotEvent::Message(m) if !m.is_group && m.author().as_deref() == Some(phone.as_str())).then_some(()))
        .await;
    checks.check("heard the phone", heard.is_some(), "");

    let mut held = None;
    for _ in 0..60 {
        let v = vector_core::db::settings::get_sql_setting("push_held".into()).ok().flatten().unwrap_or_default();
        if v.contains(&phone) {
            held = Some(v);
            break;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    checks.check("holds the phone's ticket", held.is_some(), held.clone().unwrap_or_default());

    let sent = bot.dm(phone.as_str()).send("push lab: reply from the friend").await;
    checks.check("DM phone", sent.is_ok(), crate::outcome(&sent));
    lab.wait("phone-done", 240).await;
}
