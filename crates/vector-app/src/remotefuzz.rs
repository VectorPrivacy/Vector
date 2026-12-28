//! What strangers' messages and files bring to the chat besides text: polls, bot manifests and
//! Mini App packages. None may panic.

use std::io::Write;

use crate::textfuzz::{Rng, TOKENS};

fn iters(var: &str, default: usize) -> usize {
    std::env::var(var).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn rng() -> Rng {
    Rng(std::env::var("TEXTFUZZ_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(0x3c6e_f372_fe94_f82b))
}

fn tag(r: &mut Rng) -> Vec<String> {
    let head = ["poll", "poll_option", "poll_multi", "poll_ends", "option", "response", "e", "p", "x"][r.below(9)];
    let mut t = vec![head.to_string()];
    for _ in 0..r.below(4) {
        t.push([r.text(), "0".into(), "1".into(), "99999999999999999999".into(), "-1".into(), String::new(), "4294967295".into()][r.below(7)].clone());
    }
    t
}

#[test]
fn no_tag_set_panics_a_poll() {
    let mut r = rng();
    for _ in 0..iters("REMOTEFUZZ_ITERS", 20_000) {
        let tags: Vec<Vec<String>> = (0..r.below(12)).map(|_| tag(&mut r)).collect();
        if let Some(mut poll) = vector_core::polls::Poll::from_tags(&tags) {
            let _ = poll.describe();
            let t = poll.tally(None);
            let _ = t.percent(r.below(40));
            let _ = poll.ended(r.next());
            let picks = poll.picks_from_tags(&tags);
            let _ = poll.response_tags(picks);
            let _ = poll.tally(Some("npub1x"));
            let _ = &mut poll;
        }
    }
}

#[test]
fn no_manifest_panics_the_reader() {
    let mut r = rng();
    let base = serde_json::json!({"v": 1, "activity": "https://x.test/a.xdc", "commands": [{"name": "go", "description": "d", "type": 1,
        "options": [{"name": "o", "type": 3, "description": "d", "required": true, "choices": [{"name": "a", "value": "b"}]}]}],
        "modals": [{"custom_id": "m", "title": "t", "components": []}], "menus": [{"name": "m", "type": 2}]})
    .to_string();
    for _ in 0..iters("REMOTEFUZZ_ITERS", 20_000) {
        let mut b = base.clone().into_bytes();
        for _ in 0..1 + r.below(6) {
            let i = r.below(b.len() + 1);
            match r.below(4) {
                0 if i < b.len() => b[i] = [b'"', b'{', b'}', b'[', b']', b',', b':', b'0', b'9', b'-'][r.below(10)],
                1 if i < b.len() => {
                    b.remove(i);
                }
                2 => b.splice(i..i, TOKENS[r.below(TOKENS.len())].bytes()).for_each(drop),
                _ => b.truncate(i),
            }
        }
        let Ok(text) = String::from_utf8(b) else { continue };
        if let Ok(m) = serde_json::from_str::<vector_core::bot_interface::BotManifest>(&text) {
            let _ = m.validate();
            let _ = m.command("go");
            let _ = m.modal_on("m");
            for c in &m.commands {
                let content = format!("/{} {}", c.name, r.text());
                if let Some(p) = vector_core::bot_interface::parse_command_text(&m, &content) {
                    let _ = vector_core::bot_interface::typed_args(c, &p);
                }
            }
            let _ = vector_core::bot_interface::activity_link_ok(m.activity.as_deref().unwrap_or(""));
        }
    }
}

fn zip_of(r: &mut Rng) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    {
        let mut z = vector_core::zip::ZipWriter::new(&mut out);
        let opts = vector_core::zip::Options::deflated();
        for name in ["index.html", "manifest.toml", "icon.png", "Index.HTML", "../x", "a/b.js", "icon.webp"] {
            if r.below(3) == 0 {
                continue;
            }
            let _ = z.start_file(name, opts);
            let body = match name {
                // i18n-exempt: fixture
                "manifest.toml" => format!("name = \"{}\"\nsource_code_url = \"{}\"\n[x]\n{}", r.text(), r.text(), r.text()),
                _ => r.text(),
            };
            let _ = z.write_all(body.as_bytes());
        }
        let _ = z.finish();
    }
    out.into_inner()
}

#[test]
fn no_mini_app_package_panics_the_loader() {
    use vector_media::miniapps::state::MiniAppPackage;
    let mut r = rng();
    for _ in 0..iters("REMOTEFUZZ_ITERS", 3_000) {
        let mut b = zip_of(&mut r);
        for _ in 0..r.below(4) {
            if !b.is_empty() {
                let i = r.below(b.len());
                match r.below(3) {
                    0 => b[i] ^= 1 << r.below(8),
                    1 => b.truncate(i),
                    _ => b[i] = 0xff,
                }
            }
        }
        let _ = MiniAppPackage::validate_bytes_openable(&b);
        let _ = MiniAppPackage::load_info_from_bytes(&b, &r.text());
    }
}
