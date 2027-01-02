use super::interaction::*;
use super::*;
use serde_json::json;

fn confirm() -> serde_json::Value {
    json!({"components":[{"type":1,"components":[
        {"type":2,"style":4,"label":"Delete","custom_id":"backup:delete"},
        {"type":2,"style":2,"label":"Cancel","custom_id":"backup:cancel"}]}]})
}

fn embed_buttons() -> serde_json::Value {
    json!({"embeds":[{"title":"Backup complete","description":"12 files, 48 MB, stored 2026-11-25.","color":5876403,
        "timestamp":"2026-11-25T10:30:00.000Z",
        "fields":[{"name":"Files","value":"12","inline":true},{"name":"Size","value":"48 MB","inline":true}],
        "footer":{"text":"Jade Vault"}}],
     "components":[{"type":1,"components":[
        {"type":2,"style":1,"label":"View files","custom_id":"backup:view"},
        {"type":2,"style":5,"label":"Docs","url":"https://example.com/docs"}]}]})
}

fn picker() -> serde_json::Value {
    let games = ["Minecraft", "Valorant", "Fortnite", "Rust", "Terraria", "Factorio", "Overwatch", "Apex", "Dota", "League", "Chess", "Tetris"];
    let opts: Vec<_> = games
        .iter()
        .map(|n| json!({"label":n,"value":n.to_lowercase(),"description":format!("Get pinged for {n}"),"emoji":{"name":"🎮"}}))
        .collect();
    json!({"components":[
        {"type":1,"components":[{"type":3,"custom_id":"roles:games","placeholder":"Pick your games","min_values":0,"max_values":12,"options":opts}]},
        {"type":1,"components":[{"type":2,"style":2,"label":"Clear all","custom_id":"roles:clear"}]}]})
}

fn leaderboard() -> serde_json::Value {
    let mut inner = vec![
        json!({"type":10,"content":"## Weekly leaderboard\nTop chatters this week"}),
        json!({"type":14,"divider":true,"spacing":1}),
    ];
    for i in 1..=5 {
        inner.push(json!({"type":9,"components":[{"type":10,"content":format!("**#{i}** user{i} — {} msgs", 1000 - i * 37)}],
            "accessory":{"type":2,"style":2,"label":"Profile","custom_id":format!("lb:profile:{i}")}}));
    }
    inner.push(json!({"type":1,"components":[
        {"type":2,"style":2,"label":"◀","custom_id":"lb:page:0"},{"type":2,"style":2,"label":"▶","custom_id":"lb:page:2"}]}));
    json!({"flags":32768,"components":[{"type":17,"accent_color":5876403,"components":inner}]})
}

/// Every component Discord added after Components V2, in one layout.
fn newer() -> serde_json::Value {
    json!({"flags":32768,"components":[
        {"type":9,"components":[{"type":10,"content":"Anthony broke a rule"}],
         "accessory":{"type":11,"size":4,"media":{"url":"https://example.com/a.png"}}},
        {"type":1,"components":[
            {"type":2,"style":1,"label":"Mute","custom_id":"mute"},
            {"type":25,"groups":[
                {"label":"More","components":[
                    {"type":26,"custom_id":"kick","label":"Kick"},
                    {"type":26,"custom_id":"ban","label":"Ban","style":2,"description":"For good","emoji":{"name":"🔨"}}]},
                {"components":[{"type":26,"label":"History","style":3,"url":"https://example.com/h"}]}]}]},
        {"type":17,"components":[
            {"type":24,"items":[
                {"label":"New","expanded":true,"components":[{"type":10,"content":"Two heroes"}]},
                {"label":"Fixes","description":"Small ones","components":[
                    {"type":10,"content":"Cows can't stack"},
                    {"type":1,"components":[{"type":2,"style":2,"label":"Details","custom_id":"details"}]}]}]}]}]})
}

fn samples() -> Vec<(&'static str, serde_json::Value)> {
    vec![("confirm", confirm()), ("embed", embed_buttons()), ("picker", picker()), ("leaderboard", leaderboard()), ("newer", newer())]
}

#[test]
fn every_sample_round_trips_through_the_wire_and_back_to_discord_json() {
    for (name, j) in samples() {
        let tree = Components::from_discord_json(&j).unwrap_or_else(|e| panic!("{name}: {e}"));
        let wire = Wire::encode(&tree).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(wire.tree(), tree, "{name}");
        let again = Components::from_discord_json(&tree.to_discord_json()).unwrap();
        assert_eq!(again, tree, "{name}");
        let tagged = Wire::from_tag_value(&wire.tag_value()).unwrap();
        assert_eq!(tagged, wire, "{name}");
    }
}

#[test]
fn the_wire_is_well_under_half_of_discord_json() {
    for (name, j) in samples() {
        let json_len = serde_json::to_vec(&j).unwrap().len();
        let tag_len = Wire::encode(&Components::from_discord_json(&j).unwrap()).unwrap().tag_value().len();
        assert!(tag_len * 2 < json_len, "{name}: tag {tag_len} vs json {json_len}");
    }
}

#[test]
fn hostile_bytes_never_panic() {
    let wire = Wire::encode(&Components::from_discord_json(&leaderboard()).unwrap()).unwrap();
    let raw = codec::encode_body(&wire.tree());
    let mut framed = vec![codec::VERSION];
    framed.extend_from_slice(&raw);
    for cut in 0..framed.len() {
        let _ = decode(&framed[..cut]);
    }
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    for _ in 0..20_000 {
        let mut b = framed.clone();
        for _ in 0..4 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let at = (seed as usize) % b.len();
            b[at] = (seed >> 32) as u8;
        }
        let _ = Wire::from_bytes(&b);
    }
}

#[test]
fn a_deflate_bomb_is_refused() {
    let zeros = vec![0u8; 4 * MAX_INFLATED];
    let mut bomb = vec![codec::VERSION | 0x80];
    bomb.extend(miniz_oxide::deflate::compress_to_vec(&zeros, 9));
    assert_eq!(decode(&bomb), Err(DecodeError::Inflate));
}

#[test]
fn deep_nesting_is_refused() {
    let mut body = Vec::new();
    codec::put_u(&mut body, 1);
    codec::put_u(&mut body, 1);
    let mut node: Vec<u8> = Vec::new();
    for _ in 0..12 {
        let mut inner = vec![0u8];
        codec::put_u(&mut inner, 1);
        inner.extend_from_slice(&node);
        let mut next = vec![kind::ACTION_ROW];
        codec::put_u(&mut next, inner.len() as u64);
        next.extend(inner);
        node = next;
    }
    body.extend(node);
    let mut framed = vec![codec::VERSION];
    framed.extend(body);
    assert_eq!(decode(&framed), Err(DecodeError::TooDeep));
}

#[test]
fn unknown_types_are_skipped_in_place() {
    let tree = Components::from_discord_json(&confirm()).unwrap();
    let mut body = Vec::new();
    codec::put_u(&mut body, 0);
    codec::put_u(&mut body, 2);
    body.extend([99u8, 3, 1, 2, 3]);
    codec::put_component(&mut body, &tree.components[0]);
    let mut framed = vec![codec::VERSION];
    framed.extend(body);
    let got = decode(&framed).unwrap();
    assert_eq!(got.components[0], Component::Unknown { kind: 99 });
    assert_eq!(got.components[1], tree.components[0]);
}

#[test]
fn discord_rules_are_enforced() {
    let bad = |j: serde_json::Value| Components::from_discord_json(&j).and_then(|t| Wire::encode(&t).map(|_| ())).unwrap_err();
    assert!(bad(json!({"components":[{"type":1,"components":[
        {"type":2,"style":1,"label":"a","custom_id":"x"},{"type":2,"style":1,"label":"b","custom_id":"x"}]}]})).contains("twice"));
    assert!(bad(json!({"components":[{"type":1,"components":[{"type":2,"style":5,"label":"go","url":"javascript:alert(1)"}]}]})).contains("url"));
    assert!(bad(json!({"components":[{"type":1,"components":[{"type":2,"style":1,"label":"go"}]}]})).contains("custom_id"));
    assert!(bad(json!({"components":[{"type":10,"content":"v2 only"}]})).contains("action rows"));
    assert!(bad(json!({"flags":32768,"embeds":[{"title":"x"}],"components":[{"type":10,"content":"hi"}]})).contains("no embeds"));
    let six: Vec<_> = (0..6).map(|i| json!({"type":2,"style":2,"label":"b","custom_id":format!("b{i}")})).collect();
    assert!(bad(json!({"components":[{"type":1,"components":six}]})).contains("action row"));
    assert!(bad(json!({"components":[{"type":1,"components":[{"type":4,"custom_id":"t","style":1}]}]})).contains("modal"));
    assert!(bad(json!({"embeds":[{"title":"x".repeat(257)}]})).contains("title"));
}

#[test]
fn a_click_reaches_inside_menus_and_collapsibles() {
    use super::bot::check_component;
    use interaction::FailReason;
    let tree = Components::from_discord_json(&newer()).unwrap();
    let click = |id: &str, kind: u8| {
        let mut ix = Interaction::new(InteractionKind::Component, id);
        ix.component_type = kind;
        ix
    };
    assert_eq!(check_component(&tree, &click("ban", 26)), Ok(()));
    assert_eq!(check_component(&tree, &click("details", 2)), Ok(()), "a button in a closed collapsible");
    assert_eq!(check_component(&tree, &click("ban", 2)), Err(FailReason::Invalid));
    let off = Components::new().push(Component::row([Component::overflow([MenuGroup::new([MenuItem::new("x", "X").disabled(true)])])]));
    assert_eq!(check_component(&off, &click("x", 26)), Err(FailReason::Gone));
}

#[test]
fn newer_component_rules_are_enforced() {
    let bad = |c: Components| Wire::encode(&c).unwrap_err();
    let item = |i: usize| MenuItem::new(format!("i{i}"), "Item");
    let menu = |n: usize| Component::overflow([MenuGroup::new((0..n).map(item))]);
    assert!(Wire::encode(&Components::new().push(Component::row([menu(8)]))).is_ok());
    assert!(bad(Components::new().push(Component::row([menu(9)]))).contains("overflow"));
    assert!(bad(Components::new().row([menu(1)])).contains("V2"));
    assert!(bad(Components::new().push(menu(1))).contains("top-level"));
    let mixed = Component::row([menu(1), StringSelect::new("s").option("a", "a").into()]);
    assert!(bad(Components::new().push(mixed)).contains("action row"));
    let shut = |c: Component| Components::new().push(Component::collapsible([CollapsibleItem::new("L", [c])]));
    assert!(bad(shut(Component::collapsible([CollapsibleItem::new("L", [Component::text("x")])]))).contains("collapsible"));
    assert!(bad(shut(Component::container([Component::text("x")], None))).contains("collapsible"));
    assert!(bad(Components::new().push(Component::collapsible([CollapsibleItem::new("L", [])]))).contains("component"));
    assert!(bad(Components::new().push(Component::color_picker("c", None, true))).contains("top-level"));
    let forty = Components { v2: true, embeds: Vec::new(), components: (0..40).map(|i| Component::text(format!("{i}"))).collect() };
    assert!(Wire::encode(&forty).is_ok(), "bounded by the total alone");
}

#[test]
fn a_form_takes_a_colour() {
    use super::bot::check_modal;
    use interaction::{FailReason, Field, FieldValue};
    let modal = Modal::new("team", "Team")
        .input("Accent", Component::color_picker("accent", Some(0x5865F2), true))
        .input("Banner", Component::color_picker("banner", None, false));
    assert!(validate_modal(&modal).is_ok());
    assert_eq!(Modal::from_discord_json(&modal.to_discord_json()).unwrap(), modal);
    let resp = Response::Modal(modal.clone());
    assert_eq!(Response::decode(&resp.encode(&[1; 16])).unwrap().1, resp);
    let submit = |fields: &[(&str, u32)]| {
        let mut ix = Interaction::new(InteractionKind::ModalSubmit, "team");
        ix.fields = fields.iter().map(|(k, v)| Field { custom_id: (*k).into(), value: FieldValue::Color(*v) }).collect();
        ix
    };
    assert_eq!(check_modal(&modal, &submit(&[("accent", 0)])), Ok(()), "black is a colour, and the banner is optional");
    assert_eq!(check_modal(&modal, &submit(&[("banner", 1)])), Err(FailReason::Invalid), "a required colour is missing");
    assert_eq!(check_modal(&modal, &submit(&[("accent", 0x100_0000)])), Err(FailReason::Invalid));
    let mut ix = submit(&[("accent", 0x57F287)]);
    ix.request_id = rand::random();
    assert_eq!(Interaction::decode(&ix.encode()).unwrap(), ix);
}

#[test]
fn a_modal_round_trips_and_is_checked() {
    let m = Modal::from_discord_json(&json!({"custom_id":"report","title":"Report a bug","components":[
        {"type":18,"label":"What happened?","component":{"type":4,"custom_id":"what","style":2,"max_length":2000}},
        {"type":18,"label":"Severity","component":{"type":21,"custom_id":"sev","options":[{"value":"low","label":"Low"},{"value":"high","label":"High"}]}},
        {"type":18,"label":"Areas","component":{"type":22,"custom_id":"areas","options":[{"value":"ui","label":"UI"},{"value":"net","label":"Network"}]}},
        {"type":18,"label":"Send logs","component":{"type":23,"custom_id":"logs","default":true}}]}))
    .unwrap();
    validate_modal(&m).unwrap();
    let resp = Response::Modal(m.clone());
    let (request_id, back) = Response::decode(&resp.encode(&[7; 16])).unwrap();
    assert_eq!(request_id, [7; 16]);
    assert_eq!(back, resp);
    assert_eq!(Modal::from_discord_json(&m.to_discord_json()).unwrap(), m);
}

#[test]
fn iso8601_matches_known_instants() {
    assert_eq!(parse_iso8601("1970-01-01T00:00:00Z"), Some(0));
    assert_eq!(parse_iso8601("2026-11-25T10:30:00.123Z"), Some(1_795_602_600_123));
    assert_eq!(parse_iso8601("2026-11-25T12:30:00+02:00"), Some(1_795_602_600_000));
    assert_eq!(format_iso8601(1_795_602_600_123), "2026-11-25T10:30:00.123Z");
    assert_eq!(parse_iso8601("2000-02-29T23:59:59Z").map(format_iso8601).as_deref(), Some("2000-02-29T23:59:59.000Z"));
    assert_eq!(parse_iso8601("nope"), None);
}

fn sample_interaction() -> Interaction {
    let mut ix = Interaction::new(InteractionKind::ModalSubmit, "report");
    ix.message_id = Some([1; 32]);
    ix.version = Some([2; 32]);
    ix.channel = Some([3; 32]);
    ix.community = Some([4; 32]);
    ix.values = vec!["a".into(), "b".into()];
    ix.fields = vec![
        Field { custom_id: "what".into(), value: FieldValue::Text("it broke".into()) },
        Field { custom_id: "areas".into(), value: FieldValue::Values(vec!["ui".into()]) },
        Field { custom_id: "logs".into(), value: FieldValue::Checked(true) },
    ];
    ix.focused = Some(1);
    ix
}

#[test]
fn interactions_and_answers_round_trip() {
    let ix = sample_interaction();
    assert_eq!(Interaction::decode(&ix.encode()).unwrap(), ix);
    let bare = Interaction::new(InteractionKind::Component, "backup:delete");
    assert_eq!(Interaction::decode(&bare.encode()).unwrap(), bare);
    let wire = Wire::encode(&Components::from_discord_json(&confirm()).unwrap()).unwrap();
    for r in [
        Response::Ack { edit_id: Some([9; 32]) },
        Response::Ack { edit_id: None },
        Response::Defer { update: true },
        Response::Ephemeral { content: "Only you".into(), components: Some(wire), replace: true },
        Response::Autocomplete(vec![Choice { name: "Bitcoin".into(), value: "btc".into() }]),
        Response::Fail { reason: FailReason::Stale, text: Some("changed".into()) },
        Response::Launch,
    ] {
        let (n, back) = Response::decode(&r.encode(&ix.request_id)).unwrap();
        assert_eq!((n, &back), (ix.request_id, &r));
    }
    for cut in 0..ix.encode().len() {
        let _ = Interaction::decode(&ix.encode()[..cut]);
    }
}

#[test]
fn an_answer_opens_only_with_its_reply_key() {
    use nostr_sdk::prelude::*;
    let bot = Keys::generate();
    let ix = Interaction::new(InteractionKind::Component, "x");
    let reply = ix.reply_keys().unwrap();
    let rumor = interaction::rumor(KIND_RESPONSE, &Response::Defer { update: false }.encode(&ix.request_id), bot.public_key());
    let seal_content = nip44::encrypt(bot.secret_key(), &reply.public_key(), rumor.as_json(), nip44::Version::default()).unwrap();
    let seal = EventBuilder::new(Kind::Seal, seal_content).finalize(&bot).unwrap();
    let wrap = wrap_sealed(&seal, &reply.public_key(), Some(&reply)).unwrap();
    assert_eq!(wrap.pubkey, reply.public_key());
    assert_eq!(wrap.kind, Kind::Custom(KIND_WRAP));
    let answer = open_response(&wrap, &reply).unwrap();
    assert_eq!((answer.bot, answer.request_id, answer.response), (bot.public_key(), ix.request_id, Response::Defer { update: false }));
    assert_eq!(Some(answer.id), rumor.id, "the answer's id is its rumor's");
    let stranger = Keys::generate();
    assert!(open_response(&wrap, &stranger).is_err());
}

#[test]
fn a_dm_wrap_names_the_bot_and_a_community_wrap_hides_it() {
    use nostr_sdk::prelude::*;
    let user = Keys::generate();
    let bot = Keys::generate();
    let seal = EventBuilder::new(Kind::Seal, "x").finalize(&user).unwrap();
    let dm = wrap_sealed(&seal, &bot.public_key(), None).unwrap();
    assert_eq!(wrap_counterpart(&dm, &bot.public_key()), Some(dm.pubkey));
    let address = Keys::generate();
    let community = wrap_sealed(&seal, &bot.public_key(), Some(&address)).unwrap();
    assert_eq!(community.pubkey, address.public_key());
    assert!(!community.as_json().contains(&bot.public_key().to_hex()));
    let counterpart = wrap_counterpart(&community, &bot.public_key()).unwrap();
    let opened = nip44::decrypt(bot.secret_key(), &counterpart, &community.content).unwrap();
    assert_eq!(opened, seal.as_json());
}

#[test]
fn a_bot_checks_what_a_click_names() {
    use super::bot::{check_component, check_modal};
    use interaction::{Field, FieldValue, FailReason};
    let tree = Components::new()
        .row([Button::primary("go", "Go").into(), Button::danger("off", "Off").disabled(true).into()])
        .row([StringSelect::new("pick").option("A", "a").option("B", "b").range(1, 2).into()]);
    let click = |id: &str, kind: u8, values: &[&str]| {
        let mut ix = Interaction::new(InteractionKind::Component, id);
        ix.component_type = kind;
        ix.values = values.iter().map(|v| (*v).into()).collect();
        ix
    };
    assert_eq!(check_component(&tree, &click("go", 2, &[])), Ok(()));
    assert_eq!(check_component(&tree, &click("go", 3, &[])), Err(FailReason::Invalid), "the type must match");
    assert_eq!(check_component(&tree, &click("go", 2, &["x"])), Err(FailReason::Invalid), "a button carries no values");
    assert_eq!(check_component(&tree, &click("off", 2, &[])), Err(FailReason::Gone));
    assert_eq!(check_component(&tree, &click("gone", 2, &[])), Err(FailReason::Gone));
    assert_eq!(check_component(&tree, &click("pick", 3, &["a", "b"])), Ok(()));
    assert_eq!(check_component(&tree, &click("pick", 3, &["a", "a"])), Err(FailReason::Invalid), "no value twice");
    assert_eq!(check_component(&tree, &click("pick", 3, &["c"])), Err(FailReason::Invalid));
    assert_eq!(check_component(&tree, &click("pick", 3, &[])), Err(FailReason::Invalid), "at least the minimum");

    let modal = Modal::new("fb", "Feedback").input("Name", TextInput::short("name").length(2, 10)).input("Notes", TextInput::paragraph("notes").optional());
    let submit = |fields: &[(&str, &str)]| {
        let mut ix = Interaction::new(InteractionKind::ModalSubmit, "fb");
        ix.fields = fields.iter().map(|(k, v)| Field { custom_id: (*k).into(), value: FieldValue::Text((*v).into()) }).collect();
        ix
    };
    assert_eq!(check_modal(&modal, &submit(&[("name", "Kitty")])), Ok(()));
    assert_eq!(check_modal(&modal, &submit(&[("notes", "hi")])), Err(FailReason::Invalid), "a required input is missing");
    assert_eq!(check_modal(&modal, &submit(&[("name", "K")])), Err(FailReason::Invalid), "shorter than its minimum");
    assert_eq!(check_modal(&modal, &submit(&[("name", "Kitty"), ("other", "x")])), Err(FailReason::Invalid), "an input the modal lacks");
    assert_eq!(check_modal(&modal, &submit(&[("name", "Kitty"), ("name", "Kat")])), Err(FailReason::Invalid), "one answer each");
    assert!(validate_modal(&modal).is_ok(), "the builder makes a valid modal");
}

#[test]
fn a_form_takes_files_of_its_types_within_its_counts() {
    use super::bot::check_modal;
    use interaction::{Field, FieldValue, FailReason, FileRef};
    let modal = Modal::new("cv", "Apply").input("Your CV", Component::file_upload("cv", 1, 2, &[".pdf", "image/*"]));
    assert!(validate_modal(&modal).is_ok());
    let file = |name: &str, mime: &str, url: &str, size: u64| FileRef {
        url: url.into(),
        key: rand::random(),
        nonce: rand::random(),
        size,
        name: name.into(),
        mime: mime.into(),
    };
    let blob = format!("https://blossom.example/{}", "ab".repeat(32));
    let submit = |files: Vec<FileRef>| {
        let mut ix = Interaction::new(InteractionKind::ModalSubmit, "cv");
        ix.fields = vec![Field { custom_id: "cv".into(), value: FieldValue::Files(files) }];
        ix
    };
    let pdf = file("cv.PDF", "application/pdf", &blob, 1000);
    let png = file("me.png", "image/png", &blob, 1000);
    assert_eq!(check_modal(&modal, &submit(vec![pdf.clone()])), Ok(()));
    assert_eq!(check_modal(&modal, &submit(vec![pdf.clone(), png.clone()])), Ok(()), "by extension and by family");
    assert_eq!(check_modal(&modal, &submit(vec![pdf.clone(), png.clone(), pdf.clone()])), Err(FailReason::Invalid), "over its maximum");
    assert_eq!(check_modal(&modal, &submit(vec![])), Err(FailReason::Invalid), "under its minimum");
    let mut no_files = submit(vec![]);
    no_files.fields.clear();
    assert_eq!(check_modal(&modal, &no_files), Err(FailReason::Invalid), "a required upload is missing");
    for (bad, why) in [
        (file("cv.docx", "application/msword", &blob, 1), "a type it doesn't take"),
        (file("cv.pdf", "application/pdf", &blob.replace("https", "http"), 1), "plain http"),
        (file("cv.pdf", "application/pdf", "https://blossom.example/cv.pdf", 1), "not a Blossom address"),
        (file("cv.pdf", "application/pdf", &blob, MAX_FORM_FILE_BYTES + 1), "over the size cap"),
        (file("../cv.pdf", "application/pdf", &blob, 1), "a path, not a name"),
    ] {
        assert_eq!(check_modal(&modal, &submit(vec![bad])), Err(FailReason::Invalid), "{why}");
    }
    let mut ix = submit(vec![pdf.clone(), png]);
    ix.request_id = rand::random();
    let back = Interaction::decode(&ix.encode()).unwrap();
    assert_eq!(back, ix, "files travel whole");
    assert!(!format!("{pdf:?}").contains(&format!("{:?}", pdf.key)), "a key never lands in a log");
    let a = pdf.attachment();
    assert_eq!((a.extension.as_str(), a.size, a.key.len(), a.nonce.len()), ("pdf", 1000, 64, 32));
    let params = crate::crypto::EncryptionParams { key: a.key.clone(), nonce: a.nonce.clone() };
    let sealed = crate::crypto::encrypt_data(b"curriculum vitae", &params).unwrap();
    assert_eq!(crate::crypto::decrypt_data(&sealed, &a.key, &a.nonce).unwrap(), b"curriculum vitae", "the bot opens what the member sealed");
}

#[test]
fn a_form_takes_one_radio_pick_a_bounded_set_of_ticks_and_a_checkbox() {
    use super::bot::check_modal;
    use interaction::{Field, FieldValue, FailReason};
    let opts = |names: &[&str]| names.iter().map(|n| ChoiceOption::new(n.to_uppercase(), *n)).collect::<Vec<_>>();
    let modal = Modal::new("prefs", "Settings")
        .input("Theme", Component::radio("theme", opts(&["dark", "light"]), true))
        .input("Ping me for", Component::checkboxes("pings", opts(&["news", "polls", "events"]), 1, 2))
        .input("Show tips", Component::checkbox("tips", true));
    assert!(validate_modal(&modal).is_ok(), "the builders make a valid form");
    let one = Modal::new("x", "X").input("Pick", Component::radio("r", opts(&["only"]), true));
    assert!(validate_modal(&one).is_err(), "a radio group needs two options");
    let submit = |theme: &[&str], pings: &[&str], tips: bool| {
        let values = |v: &[&str]| FieldValue::Values(v.iter().map(|x| (*x).into()).collect());
        let mut ix = Interaction::new(InteractionKind::ModalSubmit, "prefs");
        ix.fields = vec![
            Field { custom_id: "theme".into(), value: values(theme) },
            Field { custom_id: "pings".into(), value: values(pings) },
            Field { custom_id: "tips".into(), value: FieldValue::Checked(tips) },
        ];
        ix
    };
    assert_eq!(check_modal(&modal, &submit(&["dark"], &["news", "events"], false)), Ok(()));
    for (ix, why) in [
        (submit(&["dark", "light"], &["news"], true), "one radio pick at most"),
        (submit(&[], &["news"], true), "a required radio pick is missing"),
        (submit(&["blue"], &["news"], true), "a radio value it doesn't offer"),
        (submit(&["dark"], &[], true), "under the tick minimum"),
        (submit(&["dark"], &["news", "polls", "events"], true), "over the tick maximum"),
        (submit(&["dark"], &["news", "news"], true), "a tick twice"),
    ] {
        assert_eq!(check_modal(&modal, &ix), Err(FailReason::Invalid), "{why}");
    }
    let back = Modal::from_discord_json(&modal.to_discord_json()).unwrap();
    assert_eq!(back, modal, "the form survives Discord's JSON");
}

#[test]
fn a_private_command_carries_only_named_text_arguments() {
    use super::bot::check_command;
    use interaction::{Field, FieldValue, FailReason};
    let run = |fields: &[(&str, FieldValue)]| {
        let mut ix = Interaction::new(InteractionKind::Command, "roll");
        ix.fields = fields.iter().map(|(k, v)| Field { custom_id: (*k).into(), value: v.clone() }).collect();
        ix
    };
    let text = |s: &str| FieldValue::Text(s.into());
    assert_eq!(check_command(&run(&[])), Ok(()));
    assert_eq!(check_command(&run(&[("sides", text("20")), ("note", text("hi there"))])), Ok(()));
    assert_eq!(check_command(&run(&[("sides", text("20")), ("sides", text("6"))])), Err(FailReason::Invalid), "one value each");
    assert_eq!(check_command(&run(&[("sides", FieldValue::Checked(true))])), Err(FailReason::Invalid), "arguments are text");
    assert_eq!(check_command(&run(&[("note", text(&"x".repeat(2_000)))])), Err(FailReason::Invalid), "within the argument limit");
    let mut on_message = run(&[]);
    on_message.message_id = Some([7; 32]);
    assert_eq!(check_command(&on_message), Err(FailReason::Invalid), "a typed command sits on no message");
    on_message.component_type = 3;
    assert_eq!(check_command(&on_message), Ok(()), "a message's menu command names it");
    let mut on_user = run(&[]);
    on_user.component_type = 2;
    assert_eq!(check_command(&on_user), Err(FailReason::Invalid), "a member's menu command names them");
    on_user.values = vec!["ab".repeat(32).into()];
    assert_eq!(check_command(&on_user), Ok(()));
    on_user.fields = vec![Field { custom_id: "x".into(), value: text("1") }];
    assert_eq!(check_command(&on_user), Err(FailReason::Invalid), "a menu command has no arguments");
}

#[test]
fn a_manifest_carries_forms_that_open_without_a_round_trip() {
    use crate::bot_interface::{BotManifest, StaticModal};
    let form = Modal::new("survey", "Survey").input("Name", TextInput::short("name"));
    let text = modal_to_text(&form).unwrap();
    assert_eq!(modal_from_text(&text), Some(form.clone()));
    let with = |forms: &[(&str, &str)]| BotManifest {
        v: 1,
        commands: vec![],
        modals: forms.iter().map(|(on, modal)| StaticModal { on: (*on).into(), modal: (*modal).into() }).collect(),
        menus: vec![],
        activity: None,
    };
    let ok = with(&[("survey:open", &text)]);
    assert!(ok.validate().is_ok());
    assert_eq!(ok.modal_on("survey:open"), Some(form));
    assert_eq!(ok.modal_on("other"), None);
    let back: BotManifest = serde_json::from_str(&serde_json::to_string(&ok).unwrap()).unwrap();
    assert!(back.modal_on("survey:open").is_some(), "the form survives the manifest's JSON");
    assert!(with(&[("", &text)]).validate().is_err(), "a button id is required");
    assert!(with(&[("a", &text), ("a", &text)]).validate().is_err(), "one form per button");
    assert!(with(&[("a", "AAAA")]).validate().is_err(), "a form that doesn't decode is refused");
    assert!(modal_to_text(&Modal::new("x", "")).is_err(), "only a valid form is written");
}

#[test]
fn a_manifest_names_its_activity_by_an_https_xdc_link() {
    use crate::bot_interface::{activity_link_ok, BotManifest};
    for ok in ["https://example.org/poker.xdc", "HTTPS://example.org/a/b.XDC?v=2#top"] {
        assert!(activity_link_ok(ok), "{ok}");
    }
    for bad in ["http://example.org/poker.xdc", "https://example.org/poker.zip", "https://.xdc", "https://e.org/a b.xdc", "ftp://e.org/a.xdc", ""] {
        assert!(!activity_link_ok(bad), "{bad}");
    }
    assert!(!activity_link_ok(&format!("https://e.org/{}.xdc", "a".repeat(1024))), "a link has a length cap");
    let m = |a: &str| BotManifest { v: 1, commands: vec![], modals: vec![], menus: vec![], activity: Some(a.into()) };
    assert!(m("https://example.org/poker.xdc").validate().is_ok());
    assert!(m("http://example.org/poker.xdc").validate().is_err());
    let json = serde_json::to_string(&m("https://example.org/poker.xdc")).unwrap();
    assert!(json.contains("\"activity\""));
    let none = BotManifest { activity: None, ..m("https://x.org/a.xdc") };
    assert!(!serde_json::to_string(&none).unwrap().contains("activity"), "absent when unset");
}

/// Every decoder that reads a stranger's bytes (a member's interaction on the bot, a bot's answer
/// and form on the member) refuses mangled input without panicking.
#[test]
fn hostile_interactions_answers_and_forms_never_panic() {
    let iters: usize = std::env::var("VECTOR_FUZZ_ITERS").ok().and_then(|v| v.parse().ok()).unwrap_or(20_000);
    let mut ix = sample_interaction();
    ix.fields.push(Field {
        custom_id: "cv".into(),
        value: FieldValue::Files(vec![FileRef {
            url: format!("https://blossom.example/{}", "ab".repeat(32)).into(),
            key: rand::random(),
            nonce: rand::random(),
            size: 9,
            name: "cv.pdf".into(),
            mime: "application/pdf".into(),
        }]),
    });
    let form = Modal::new("prefs", "Settings")
        .input("Theme", Component::radio("theme", [ChoiceOption::new("Dark", "dark"), ChoiceOption::new("Light", "light")], true))
        .input("Notes", TextInput::paragraph("notes").optional())
        .input("File", Component::file_upload("f", 0, 2, &["image/*"]));
    let wire = Wire::encode(&Components::from_discord_json(&leaderboard()).unwrap()).unwrap();
    let seeds: Vec<Vec<u8>> = vec![
        ix.encode(),
        Response::Modal(form.clone()).encode(&[3; 16]),
        Response::Ephemeral { content: "Only you".into(), components: Some(wire), replace: true }.encode(&[4; 16]),
        Response::Autocomplete(vec![Choice { name: "A".into(), value: "a".into() }; 5]).encode(&[5; 16]),
        codec::encode_modal(&form),
    ];
    let probe = |b: &[u8]| {
        let _ = Interaction::decode(b);
        let _ = Response::decode(b);
        let _ = codec::decode_modal(b);
    };
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for s in &seeds {
        for cut in 0..s.len() {
            probe(&s[..cut]);
        }
        for _ in 0..iters / seeds.len() {
            let mut b = s.clone();
            for _ in 0..1 + next() % 6 {
                let at = (next() as usize) % b.len();
                match next() % 4 {
                    0 => b[at] = next() as u8,
                    1 => b[at] = 0xff,
                    2 => b.insert(at, next() as u8),
                    _ => {
                        b.remove(at);
                        if b.is_empty() {
                            b.push(0);
                        }
                    }
                }
            }
            probe(&b);
        }
    }
}

struct Fuzz(u64);

impl Fuzz {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

fn mutate_bytes(b: &mut Vec<u8>, r: &mut Fuzz) {
    for _ in 0..1 + r.below(4) {
        match r.below(5) {
            0 if !b.is_empty() => {
                let i = r.below(b.len());
                b[i] ^= 1 << r.below(8);
            }
            1 if !b.is_empty() => {
                let i = r.below(b.len());
                b[i] = [0, 0xff, 0x7f, 0x80, 1][r.below(5)];
            }
            2 => b.truncate(r.below(b.len() + 1)),
            3 => {
                let i = r.below(b.len() + 1);
                b.insert(i, r.next() as u8);
            }
            _ if !b.is_empty() => {
                let (i, j) = (r.below(b.len()), r.below(b.len()));
                let v = b[i];
                b.splice(j..j, [v, v, v]);
            }
            _ => {}
        }
    }
}

fn mutate_json(v: &mut serde_json::Value, r: &mut Fuzz) {
    use serde_json::Value;
    match v {
        Value::Object(m) => {
            let keys: Vec<String> = m.keys().cloned().collect();
            for k in keys {
                match r.below(14) {
                    0 => {
                        m.remove(&k);
                    }
                    1 => {
                        m.insert(k, Value::Null);
                    }
                    2 => {
                        m.insert(k, json!(["x", 1, {"type": 99}]));
                    }
                    3 => {
                        m.insert(k, json!(u64::MAX));
                    }
                    4 => {
                        m.insert(k, json!(-1));
                    }
                    5 => {
                        m.insert(k, json!("é".repeat(r.below(400))));
                    }
                    _ => mutate_json(m.get_mut(&k).unwrap(), r),
                }
            }
        }
        Value::Array(a) => {
            if r.below(10) == 0 {
                a.clear();
            } else if r.below(10) == 0 && !a.is_empty() {
                let c = a[r.below(a.len())].clone();
                a.extend(std::iter::repeat_n(c, r.below(40)));
            }
            a.iter_mut().for_each(|x| mutate_json(x, r));
        }
        Value::Number(_) if r.below(4) == 0 => *v = json!([0i64, 1, 2, 5, 17, 99, 1 << 40, -3][r.below(8)]),
        Value::String(s) if r.below(5) == 0 => *s = ["", "https://x.test", "javascript:alert(1)", "\u{0}", "a\u{202e}b", "##"][r.below(6)].repeat(1 + r.below(3)),
        _ => {}
    }
}

/// Bytes and JSON a bot or a stranger sends that render as a message's components.
#[test]
fn damaged_components_never_panic() {
    let iters: usize = std::env::var("COMPFUZZ_ITERS").ok().and_then(|v| v.parse().ok()).unwrap_or(2000);
    let mut r = Fuzz(std::env::var("COMPFUZZ_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(0x9e37_79b9_7f4a_7c15));
    for (name, j) in samples() {
        let tree = Components::from_discord_json(&j).unwrap();
        let wire = codec::encode(&tree);
        let body = codec::encode_body(&tree);
        for _ in 0..iters {
            let mut b = wire.clone();
            mutate_bytes(&mut b, &mut r);
            let _ = decode(&b);
            let mut b = body.clone();
            mutate_bytes(&mut b, &mut r);
            let _ = codec::decode_body(&b);
            let _ = codec::decode_modal(&b);
            let mut j = j.clone();
            mutate_json(&mut j, &mut r);
            if let Ok(t) = Components::from_discord_json(&j) {
                let _ = t.to_discord_json();
                if let Ok(w) = Wire::encode(&t) {
                    let _ = w.tree();
                }
                let _ = decode(&codec::encode(&t));
            }
            let _ = component_from_json(&j);
            let _ = embed_from_json(&j);
        }
        let _ = name;
    }
}
