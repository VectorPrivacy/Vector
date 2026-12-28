#![cfg(test)]

use super::*;
use crate::signer::{ActiveSigner, BunkerConnectionState, WatchedBunkerSigner};
use futures_util::SinkExt;
use std::sync::atomic::AtomicUsize;
use tokio::net::TcpListener;
use tokio::sync::broadcast;
use tokio_tungstenite::tungstenite::Message as Ws;

/// What the signer behind the relay does with one request.
enum Act {
    Say(Value),
    No(&'static str),
    Wait(u64),
    /// A raw response body, under the request's id.
    Raw(Value),
    /// Something else on the wire: `(as the signer?, the plaintext or None for junk)`.
    Noise(bool, Option<String>),
    /// Every socket closes.
    Cut,
}

type Script = dyn Fn(&str, &[String], usize) -> Vec<Act> + Send + Sync;

/// A loopback relay with a NIP-46 signer behind it.
struct Rig {
    port: u16,
    signer: Keys,
    user: Keys,
    out: broadcast::Sender<Event>,
    cut: broadcast::Sender<()>,
    up: AtomicBool,
    asked: Mutex<Vec<(String, Vec<String>)>>,
    busy: AtomicUsize,
    busiest: AtomicUsize,
    script: Box<Script>,
}

impl Rig {
    async fn new(script: impl Fn(&str, &[String], usize) -> Vec<Act> + Send + Sync + 'static) -> Arc<Self> {
        Self::with(Keys::generate(), Keys::generate(), script).await
    }

    async fn with(signer: Keys, user: Keys, script: impl Fn(&str, &[String], usize) -> Vec<Act> + Send + Sync + 'static) -> Arc<Self> {
        crate::transport::set_preference(Some(crate::transport::Kind::Clearnet));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let rig = Arc::new(Self {
            port: listener.local_addr().unwrap().port(),
            signer,
            user,
            out: broadcast::channel(1024).0,
            cut: broadcast::channel(4).0,
            up: AtomicBool::new(true),
            asked: Mutex::default(),
            busy: AtomicUsize::new(0),
            busiest: AtomicUsize::new(0),
            script: Box::new(script),
        });
        let accepting = rig.clone();
        tokio::spawn(async move {
            while let Ok((tcp, _)) = listener.accept().await {
                if accepting.up.load(Ordering::SeqCst) {
                    tokio::spawn(accepting.clone().serve(tcp));
                }
            }
        });
        rig
    }

    async fn serve(self: Arc<Self>, tcp: tokio::net::TcpStream) {
        let Ok(mut ws) = tokio_tungstenite::accept_async(tcp).await else { return };
        let (mut out, mut cut) = (self.out.subscribe(), self.cut.subscribe());
        let mut subs: Vec<SubscriptionId> = Vec::new();
        loop {
            let frame = tokio::select! {
                _ = cut.recv() => return,
                event = out.recv() => {
                    let Ok(event) = event else { continue };
                    for sub in &subs {
                        if ws.send(Ws::Text(RelayMessage::event(sub.clone(), event.clone()).as_json().into())).await.is_err() {
                            return;
                        }
                    }
                    continue;
                }
                frame = ws.next() => frame,
            };
            let text = match frame {
                Some(Ok(Ws::Text(t))) => t.to_string(),
                Some(Ok(Ws::Close(_)) | Err(_)) | None => return,
                _ => continue,
            };
            let reply = match ClientMessage::from_json(&text) {
                Ok(ClientMessage::Req { subscription_id, .. }) => {
                    let id = subscription_id.into_owned();
                    subs.push(id.clone());
                    RelayMessage::eose(id)
                }
                Ok(ClientMessage::Event(event)) => {
                    let event = event.into_owned();
                    let ok = RelayMessage::ok(event.id, true, "");
                    tokio::spawn(self.clone().answer(event));
                    ok
                }
                _ => continue,
            };
            if ws.send(Ws::Text(reply.as_json().into())).await.is_err() {
                return;
            }
        }
    }

    async fn answer(self: Arc<Self>, event: Event) {
        let Ok(plain) = nip44::decrypt(self.signer.secret_key(), &event.pubkey, &event.content) else { return };
        let message: Value = serde_json::from_str(&plain).unwrap();
        let method = message["method"].as_str().unwrap().to_string();
        let params: Vec<String> = serde_json::from_value(message["params"].clone()).unwrap();
        let nth = {
            let mut asked = self.asked.lock().unwrap();
            asked.push((method.clone(), params.clone()));
            asked.iter().filter(|(m, _)| *m == method).count()
        };
        self.busiest.fetch_max(self.busy.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
        for act in (self.script)(&method, &params, nth) {
            let body = match act {
                Act::Wait(ms) => {
                    tokio::time::sleep(Duration::from_millis(ms)).await;
                    continue;
                }
                Act::Cut => {
                    let _ = self.cut.send(());
                    continue;
                }
                Act::Noise(_, None) => {
                    self.send(&self.signer, event.pubkey, None);
                    continue;
                }
                Act::Noise(ours, Some(text)) => {
                    let text = text.replace("ID", message["id"].as_str().unwrap());
                    self.send(if ours { &self.signer } else { &self.user }, event.pubkey, Some(text));
                    continue;
                }
                Act::Say(result) => json!({ "result": result }),
                Act::No(why) => json!({ "result": "", "error": why }),
                Act::Raw(body) => body,
            };
            let mut body = body;
            body["id"] = message["id"].clone();
            self.send(&self.signer, event.pubkey, Some(body.to_string()));
        }
        self.busy.fetch_sub(1, Ordering::SeqCst);
    }

    fn send(&self, from: &Keys, to: PublicKey, text: Option<String>) {
        let content = match text {
            Some(text) => nip44::encrypt(from.secret_key(), &to, text, nip44::Version::V2).unwrap(),
            None => "junk".to_string(),
        };
        let _ = self.out.send(EventBuilder::new(Kind::NostrConnect, content).tag(Tag::public_key(to)).finalize(from).unwrap());
    }

    fn relay(&self) -> RelayUrl {
        RelayUrl::parse(&format!("ws://127.0.0.1:{}", self.port)).unwrap()
    }

    fn known(&self, patience: u64) -> RemoteSigner {
        RemoteSigner::known(self.signer.public_key(), vec![self.relay()], Keys::generate(), Some(self.user.public_key()), Duration::from_millis(patience))
    }

    fn times(&self, method: &str) -> usize {
        self.asked.lock().unwrap().iter().filter(|(m, _)| m == method).count()
    }
}

/// What a well-behaved signer says.
fn proper(user: &Keys, method: &str, params: &[String]) -> Value {
    match method {
        "connect" => json!("ack"),
        "ping" => json!("pong"),
        "get_public_key" => json!(user.public_key().to_hex()),
        "sign_event" => json!(UnsignedEvent::from_json(&params[0]).unwrap().finalize(user).unwrap().as_json()),
        "nip44_encrypt" | "nip44_decrypt" => json!(format!("{method}:{}", params[1])),
        _ => json!(null),
    }
}

fn note(user: &Keys, text: &str) -> UnsignedEvent {
    EventBuilder::new(Kind::TextNote, text).finalize_unsigned(user.public_key())
}

async fn settle(what: &str, f: impl Fn() -> bool) {
    let until = Instant::now() + Duration::from_secs(20);
    while !f() {
        assert!(Instant::now() < until, "timed out waiting for {what}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_bunker_link_pairs_introduces_itself_and_signs() {
    let user = Keys::generate();
    let own = user.clone();
    let rig = Rig::with(Keys::generate(), user.clone(), move |m, p, _| vec![Act::Say(proper(&own, m, p))]).await;
    let link = format!("bunker://{}?relay={}&secret=once", rig.signer.public_key(), rig.relay());
    let signer = crate::signer::build_bunker_signer(&link, Keys::generate(), Duration::from_secs(5)).unwrap();
    assert_eq!(signer.user().await.unwrap(), user.public_key());
    let connect = rig.asked.lock().unwrap()[0].clone();
    assert_eq!(connect.0, "connect");
    assert_eq!(connect.1[..2], [rig.signer.public_key().to_hex(), "once".to_string()]);
    assert!(connect.1[2].split(',').any(|p| p == "sign_event:20014"), "{}", connect.1[2]);
    assert!(serde_json::from_str::<Value>(&connect.1[3]).unwrap()["name"] == "Vector");
    assert!(!signer.known_uri().unwrap().to_string().contains("once"), "the secret isn't kept");

    let signed = signer.sign_event(note(&user, "hi")).await.unwrap();
    assert_eq!((signed.pubkey, signed.content.as_str()), (user.public_key(), "hi"));
    assert_eq!(signer.cipher("nip44_encrypt", &user.public_key(), "x").await.unwrap(), "nip44_encrypt:x");
    assert_eq!((rig.times("connect"), rig.times("get_public_key")), (1, 1));
}

#[tokio::test(flavor = "multi_thread")]
async fn many_at_once_share_one_introduction_and_are_not_dumped_on_the_signer() {
    let user = Keys::generate();
    let own = user.clone();
    let rig = Rig::with(Keys::generate(), user.clone(), move |m, p, _| vec![Act::Wait(30), Act::Say(proper(&own, m, p))]).await;
    let signer = rig.known(5_000);
    let all = (0..80).map(|i| {
        let (signer, user) = (signer.clone(), user.clone());
        async move { signer.sign_event(note(&user, &i.to_string())).await.map(|e| e.content) }
    });
    let got = futures_util::future::join_all(all).await;
    for (i, content) in got.into_iter().enumerate() {
        assert_eq!(content.unwrap(), i.to_string(), "each answer reaches the request that asked");
    }
    assert_eq!((rig.times("get_public_key"), rig.times("connect")), (1, 0));
    assert!(rig.busiest.load(Ordering::SeqCst) <= IN_FLIGHT);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_person_may_take_their_time() {
    let user = Keys::generate();
    let own = user.clone();
    let rig = Rig::with(Keys::generate(), user.clone(), move |m, p, _| {
        let wait = if m == "sign_event" { 2_500 } else { 0 };
        vec![Act::Wait(wait), Act::Say(proper(&own, m, p))]
    })
    .await;
    let signer = rig.known(800);
    let signed = signer.sign_event(note(&user, "approved late")).await;
    assert_eq!(signed.unwrap().content, "approved late");
    assert_eq!(rig.times("sign_event"), 1, "waiting doesn't prompt again");
    assert!(rig.times("ping") >= 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_signer_that_is_gone_is_given_up_on_and_then_sooner() {
    let user = Keys::generate();
    let own = user.clone();
    let rig = Rig::with(Keys::generate(), user.clone(), move |m, p, _| if m == "get_public_key" { vec![Act::Say(proper(&own, m, p))] } else { vec![] }).await;
    let signer = rig.known(1_500);
    signer.user().await.unwrap();
    for limit in [1_500u128, 600] {
        let at = Instant::now();
        let e = signer.sign_event(note(&user, "x")).await.unwrap_err();
        assert_eq!(e.fault(), SignerFault::Unavailable, "{e}");
        let took = at.elapsed().as_millis();
        assert!((limit..limit + 700).contains(&took), "{took} for {limit}");
    }
    assert!(locked(&signer.inner.pending).is_empty(), "nothing is left waiting");
}

#[tokio::test(flavor = "multi_thread")]
async fn waiting_callers_share_a_failed_introduction() {
    let rig = Rig::new(|_, _, _| vec![]).await;
    let signer = rig.known(700);
    let at = Instant::now();
    let all = (0..20).map(|_| signer.user());
    assert!(futures_util::future::join_all(all).await.iter().all(|r| r.as_ref().is_err_and(|e| e.fault() == SignerFault::Unavailable)));
    assert!(at.elapsed() < Duration::from_secs(4), "{:?}", at.elapsed());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_answer_lost_to_a_dropped_relay_is_asked_for_again() {
    let user = Keys::generate();
    let own = user.clone();
    let rig = Rig::with(Keys::generate(), user.clone(), move |m, p, nth| match (m, nth) {
        // It signs while nobody is connected to hear it.
        ("sign_event", 1) => vec![Act::Cut, Act::Wait(20), Act::Say(proper(&own, m, p))],
        // The same event again is one it has seen.
        ("sign_event", 2) => vec![],
        _ => vec![Act::Say(proper(&own, m, p))],
    })
    .await;
    let signer = rig.known(30_000);
    signer.user().await.unwrap();
    assert_eq!(signer.sign_event(note(&user, "survives")).await.unwrap().content, "survives");
    assert_eq!(rig.times("sign_event"), 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_request_the_signer_was_away_for_is_asked_again() {
    let user = Keys::generate();
    let own = user.clone();
    let rig = Rig::with(Keys::generate(), user.clone(), move |m, p, nth| match m {
        "sign_event" if nth == 1 => vec![],
        "ping" if nth == 1 => vec![],
        _ => vec![Act::Say(proper(&own, m, p))],
    })
    .await;
    let signer = rig.known(5_000);
    assert_eq!(signer.sign_event(note(&user, "missed")).await.unwrap().content, "missed");
    assert_eq!(rig.times("sign_event"), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_signer_that_is_there_is_not_asked_twice() {
    let user = Keys::generate();
    let own = user.clone();
    let rig = Rig::with(Keys::generate(), user.clone(), move |m, p, _| match m {
        "sign_event" => vec![Act::Wait(3_000), Act::Say(proper(&own, m, p))],
        _ => vec![Act::Say(proper(&own, m, p))],
    })
    .await;
    let signer = rig.known(1_500);
    assert!(signer.sign_event(note(&user, "thinking")).await.is_ok());
    assert_eq!(rig.times("sign_event"), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_caller_that_stops_polling_holds_up_nobody() {
    let user = Keys::generate();
    let own = user.clone();
    let rig = Rig::with(Keys::generate(), user, move |m, p, _| vec![Act::Wait(30), Act::Say(proper(&own, m, p))]).await;
    let signer = rig.known(5_000);
    let peer = Keys::generate().public_key();
    let mut idle: Vec<_> = (0..IN_FLIGHT).map(|_| Box::pin(signer.cipher("nip44_encrypt", &peer, "x"))).collect();
    for call in &mut idle {
        assert!(futures_util::poll!(call).is_pending());
    }
    let met = tokio::time::timeout(Duration::from_secs(5), signer.user()).await;
    met.expect("the introduction goes on").unwrap();
    for call in &mut idle {
        assert!(futures_util::poll!(call).is_pending());
    }
    let last = tokio::time::timeout(Duration::from_secs(5), signer.cipher("nip44_encrypt", &peer, "x")).await;
    last.expect("the slots are given back").unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn strangers_and_junk_disturb_nothing() {
    let user = Keys::generate();
    let own = user.clone();
    let rig = Rig::with(Keys::generate(), user.clone(), move |m, p, _| {
        vec![
            Act::Noise(true, None),
            Act::Noise(true, Some("not json".into())),
            Act::Noise(true, Some(r#"{"id":"another","result":"ack"}"#.into())),
            Act::Noise(true, Some(r#"{"id":"ID","method":"ping","params":[]}"#.into())),
            // Signed by another key, with the right id.
            Act::Noise(false, Some(r#"{"id":"ID","result":"forged"}"#.into())),
            Act::Noise(false, Some(r#"{"id":"ID","error":"forged"}"#.into())),
            Act::Wait(50),
            Act::Say(proper(&own, m, p)),
        ]
    })
    .await;
    let signer = rig.known(5_000);
    assert_eq!(signer.cipher("nip44_decrypt", &user.public_key(), "x").await.unwrap(), "nip44_decrypt:x");
}

#[tokio::test(flavor = "multi_thread")]
async fn what_it_signs_is_checked() {
    let user = Keys::generate();
    let own = user.clone();
    let rig = Rig::with(Keys::generate(), user.clone(), move |m, p, nth| match (m, nth) {
        ("sign_event", 1) => vec![Act::Say(json!(note(&own, "something else").finalize(&own).unwrap().as_json()))],
        ("sign_event", 2) => vec![Act::Say(json!("nonsense"))],
        // The event itself rather than its JSON.
        ("sign_event", _) => vec![Act::Say(serde_json::from_str(proper(&own, m, p).as_str().unwrap()).unwrap())],
        ("nip44_decrypt", _) => vec![Act::Say(json!("Could not decrypt the message"))],
        _ => vec![Act::Say(proper(&own, m, p))],
    })
    .await;
    let signer = rig.known(5_000);
    assert!(signer.sign_event(note(&user, "mine")).await.is_err());
    assert!(signer.sign_event(note(&user, "mine")).await.is_err());
    assert_eq!(signer.sign_event(note(&user, "mine")).await.unwrap().content, "mine");
    assert_eq!(signer.cipher("nip44_decrypt", &user.public_key(), "x").await.unwrap_err().fault(), SignerFault::Failed);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_no_is_told_from_a_pairing_that_is_gone() {
    let user = Keys::generate();
    let own = user.clone();
    let gone = Arc::new(AtomicBool::new(false));
    let is_gone = gone.clone();
    let rig = Rig::with(Keys::generate(), user.clone(), move |m, p, _| match m {
        _ if is_gone.load(Ordering::SeqCst) => vec![Act::No("no permission")],
        "sign_event" => vec![Act::No("not authorized to sign this kind")],
        "nip44_decrypt" => vec![Act::No("bad payload")],
        _ => vec![Act::Say(proper(&own, m, p))],
    })
    .await;
    let signer = rig.known(5_000);
    let e = signer.sign_event(note(&user, "x")).await.unwrap_err();
    assert!(e.fault() == SignerFault::Refused && !unpaired(&e), "{e}");
    let e = signer.cipher("nip44_decrypt", &user.public_key(), "x").await.unwrap_err();
    assert_eq!(e.fault(), SignerFault::Failed, "{e}");
    gone.store(true, Ordering::SeqCst);
    let e = signer.sign_event(note(&user, "x")).await.unwrap_err();
    assert!(unpaired(&e), "{e}");
    assert!(unpaired(&rig.known(5_000).user().await.unwrap_err()));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_signer_for_someone_else_is_asked_nothing() {
    let other = Keys::generate();
    let rig = Rig::new(move |m, p, _| vec![Act::Say(proper(&other, m, p))]).await;
    let signer = rig.known(5_000);
    let e = signer.sign_event(note(&rig.user, "x")).await.unwrap_err();
    assert!(unpaired(&e) && e.undecided(), "{e}");
    assert_eq!(rig.times("sign_event"), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_signer_that_forgets_its_clients_is_met_again() {
    let user = Keys::generate();
    let own = user.clone();
    let met = AtomicBool::new(false);
    let rig = Rig::with(Keys::generate(), user.clone(), move |m, p, _| {
        if m == "connect" {
            met.store(true, Ordering::SeqCst);
        }
        if met.load(Ordering::SeqCst) { vec![Act::Say(proper(&own, m, p))] } else { vec![] }
    })
    .await;
    assert_eq!(rig.known(1_000).user().await.unwrap(), user.public_key());
}

#[tokio::test(flavor = "multi_thread")]
async fn only_the_secret_pairs_a_nostrconnect_link() {
    let user = Keys::generate();
    let own = user.clone();
    let rig = Rig::with(Keys::generate(), user.clone(), move |m, p, _| vec![Act::Say(proper(&own, m, p))]).await;
    let keys = Keys::generate();
    let (signer, link) = crate::signer::build_nostrconnect_session(keys.clone(), vec![rig.relay()], Duration::from_secs(5)).unwrap();
    let NostrConnectUri::Client { secret, .. } = NostrConnectUri::parse(&link).unwrap() else { panic!() };
    let waiting = tokio::spawn({
        let signer = signer.clone();
        async move { signer.bunker_uri().await }
    });
    tokio::time::sleep(Duration::from_millis(600)).await;
    let stranger = Keys::generate();
    rig.send(&stranger, keys.public_key(), Some(json!({ "id": "1", "result": "ack" }).to_string()));
    rig.send(&stranger, keys.public_key(), Some(json!({ "id": "1", "result": "guess" }).to_string()));
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!waiting.is_finished());
    rig.send(&rig.signer, keys.public_key(), Some(json!({ "id": "2", "result": secret }).to_string()));
    let uri = waiting.await.unwrap().unwrap().to_string();
    assert!(uri.contains(&rig.signer.public_key().to_hex()) && !uri.contains(&secret), "{uri}");
    assert_eq!(signer.user().await.unwrap(), user.public_key());
    assert_eq!(rig.times("connect"), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn it_follows_the_signer_to_its_relays() {
    let user = Keys::generate();
    let (own, own2) = (user.clone(), user.clone());
    let keys = Keys::generate();
    let next = Rig::with(keys.clone(), user.clone(), move |m, p, _| vec![Act::Say(proper(&own, m, p))]).await;
    let to = next.relay().to_string();
    let first = Rig::with(keys, user.clone(), move |m, p, _| match m {
        "switch_relays" => vec![Act::Say(json!([to, "not a relay"]))],
        "sign_event" => vec![],
        _ => vec![Act::Say(proper(&own2, m, p))],
    })
    .await;
    let signer = first.known(3_000);
    let link = signer.follow_relays().await.expect("a new link").to_string();
    assert_eq!(crate::signer::parse_bunker_relays(&link), vec![next.relay().to_string()]);
    assert_eq!(signer.sign_event(note(&user, "over there")).await.unwrap().content, "over there");
    assert_eq!(next.times("sign_event"), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_approval_page_is_not_an_answer() {
    let user = Keys::generate();
    let own = user.clone();
    let rig = Rig::with(Keys::generate(), user.clone(), move |m, p, _| {
        let page = |url: &str| Act::Raw(json!({ "result": "auth_url", "error": url }));
        vec![page("https://signer.example/approve"), page("file:///etc/passwd"), page("https://signer.example/approve"), Act::Wait(100), Act::Say(proper(&own, m, p))]
    })
    .await;
    let signer = rig.known(5_000);
    assert_eq!(signer.sign_event(note(&user, "ok")).await.unwrap().content, "ok");
    assert_eq!(locked(&signer.inner.pages).keys().collect::<Vec<_>>(), ["https://signer.example/approve"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn closing_fails_what_waits_at_once() {
    let rig = Rig::new(|_, _, _| vec![]).await;
    let signer = rig.known(30_000);
    let waiting = tokio::spawn({
        let signer = signer.clone();
        async move { signer.user().await }
    });
    settle("the request", || rig.times("get_public_key") == 1).await;
    let at = Instant::now();
    signer.clone().shutdown().await;
    assert!(waiting.await.unwrap().is_err());
    assert!(at.elapsed() < Duration::from_secs(2), "{:?}", at.elapsed());
    assert!(signer.is_there().await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_account_opens_while_its_signer_is_away_and_finds_it_later() {
    let _guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
    let user = Keys::generate();
    let own = user.clone();
    let rig = Rig::with(Keys::generate(), user.clone(), move |m, p, nth| match (m, nth) {
        ("sign_event", 2) => vec![Act::No("User rejected")],
        _ => vec![Act::Say(proper(&own, m, p))],
    })
    .await;
    rig.up.store(false, Ordering::SeqCst);
    let link = format!("bunker://{}?relay={}&secret=spent", rig.signer.public_key(), rig.relay());
    crate::signer::install_paired(&link, Keys::generate(), user.public_key()).unwrap();
    crate::signer::set_signer_kind(crate::signer::SignerKind::Bunker);
    assert_eq!(crate::signer::bunker_state(), BunkerConnectionState::Connecting);
    crate::signer::look_for_signer();
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_ne!(crate::signer::bunker_state(), BunkerConnectionState::Online);
    rig.up.store(true, Ordering::SeqCst);
    settle("the signer found", || crate::signer::bunker_state() == BunkerConnectionState::Online).await;
    assert_eq!(rig.times("connect"), 0, "a spent secret isn't replayed");

    let signer = ActiveSigner::Bunker(WatchedBunkerSigner::new(crate::signer::bunker_signer().unwrap()));
    let seal = || EventBuilder::new(Kind::Seal, "x").finalize_unsigned(user.public_key());
    assert!(signer.sign_event_async(seal()).await.is_ok());
    assert_eq!(signer.sign_event_async(seal()).await.unwrap_err().fault(), SignerFault::Refused);
    assert_eq!(crate::signer::bunker_state(), BunkerConnectionState::Online, "a no is not an outage");
    if let Some(signer) = crate::signer::drain_bunker_state() {
        signer.shutdown().await;
    }
}

/// Against a signer somebody else wrote: `VECTOR_BUNKER` is its `bunker://` link.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a running signer"]
async fn a_real_bunker() {
    crate::transport::set_preference(Some(crate::transport::Kind::Clearnet));
    let link = std::env::var("VECTOR_BUNKER").unwrap();
    let keys = Keys::generate();
    let signer = crate::signer::build_bunker_signer(&link, keys.clone(), Duration::from_secs(20)).unwrap();
    let at = Instant::now();
    let user = signer.user().await.unwrap();
    println!("paired with {user} in {:?}", at.elapsed());
    let peer = Keys::generate();
    let run = async |signer: RemoteSigner| {
        let at = Instant::now();
        let all = (0..200).map(|i| {
            let (signer, peer) = (signer.clone(), peer.clone());
            async move {
                let signed = signer.sign_event(EventBuilder::new(Kind::Seal, i.to_string()).finalize_unsigned(user)).await.unwrap();
                assert_eq!(signed.content, i.to_string());
                let sealed = signer.cipher("nip44_encrypt", &peer.public_key(), &format!("héllo {i}")).await.unwrap();
                assert_eq!(nip44::decrypt(peer.secret_key(), &user, &sealed).unwrap(), format!("héllo {i}"));
                let to_us = nip44::encrypt(peer.secret_key(), &user, format!("back {i}"), nip44::Version::V2).unwrap();
                assert_eq!(signer.cipher("nip44_decrypt", &peer.public_key(), &to_us).await.unwrap(), format!("back {i}"));
            }
        });
        futures_util::future::join_all(all).await;
        println!("600 requests in {:?}", at.elapsed());
        let garbled = signer.cipher("nip44_decrypt", &user, "AgAA").await.unwrap_err();
        println!("garbled: {garbled} ({:?})", garbled.fault());
    };
    run(signer.clone()).await;
    println!("moved: {:?}", signer.follow_relays().await.map(|l| l.to_string()));
    println!("there: {:?}", signer.is_there().await);
    let kept = signer.known_uri().unwrap().to_string();
    signer.shutdown().await;
    // The next launch: the same client key, no secret.
    let NostrConnectUri::Bunker { remote_signer_public_key, relays, .. } = NostrConnectUri::parse(&kept).unwrap() else { panic!() };
    let again = RemoteSigner::known(remote_signer_public_key, relays, keys, Some(user), Duration::from_secs(20));
    let at = Instant::now();
    println!("known again: {:?} in {:?}", again.user().await, at.elapsed());
    run(again).await;
}

/// The QR way round: prints a link for a signer somebody else wrote to pick up, over
/// `VECTOR_BUNKER_RELAY`.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a running signer"]
async fn a_real_signer_scans_our_link() {
    crate::transport::set_preference(Some(crate::transport::Kind::Clearnet));
    let relay = RelayUrl::parse(&std::env::var("VECTOR_BUNKER_RELAY").unwrap()).unwrap();
    let (signer, link) = crate::signer::build_nostrconnect_session(Keys::generate(), vec![relay], Duration::from_secs(40)).unwrap();
    println!("LINK {}", crate::signer::nostrconnect_qr(&link));
    let user = signer.user().await.unwrap();
    let signed = signer.sign_event(EventBuilder::new(Kind::Seal, "scanned").finalize_unsigned(user)).await.unwrap();
    assert_eq!(signed.pubkey, user);
    println!("kept as {}", signer.known_uri().unwrap());
}

/// `VECTOR_BUNKER` restarted by hand under a steady stream of requests: none may fail.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a running signer"]
async fn a_real_bunker_restarted() {
    crate::transport::set_preference(Some(crate::transport::Kind::Clearnet));
    let signer = crate::signer::build_bunker_signer(&std::env::var("VECTOR_BUNKER").unwrap(), Keys::generate(), Duration::from_secs(20)).unwrap();
    let user = signer.user().await.unwrap();
    println!("PAIRED {}", signer.local_keys().public_key());
    let mut slowest = Duration::ZERO;
    for i in 0..150 {
        let at = Instant::now();
        signer.sign_event(EventBuilder::new(Kind::Seal, i.to_string()).finalize_unsigned(user)).await.unwrap();
        slowest = slowest.max(at.elapsed());
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    println!("150 signed, slowest {slowest:?}");
}
