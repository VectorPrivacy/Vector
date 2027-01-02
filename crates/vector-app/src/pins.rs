//! `PinsDrawer.svelte` + `PinRow.svelte`: a Concord v2 channel's verified pins, sheeted under
//! the chat header. A row jumps to its message when this device holds it, else expands to read
//! it in full; the conversation behind dims while the drawer is open.

use crate::kit::Tipped as _;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{AnimationExt, AnyElement, App, FontWeight, SharedString, Window, div, px, svg};
use crate::pic::img;
use serde_json::Value;
use vector_core::types::{Attachment, Message};

use crate::data::Store;
use crate::inline::{Atom, Kind, Look, inline};
use crate::markdown::{self, Block, ParaKind};
use crate::theme::*;

#[derive(Clone, PartialEq)]
pub struct Pin {
    pub id: String,
    /// The proven edit's words, else the original's.
    pub content: String,
    pub ms: u64,
    /// Each NIP-92 attachment's name and extension.
    pub files: Vec<(String, String)>,
    /// `image` or `video`, when the first attachment can preview inline.
    pub media: Option<&'static str>,
    pub jumpable: bool,
    /// NIP-30 custom emoji the message carries.
    pub emoji: Vec<vector_core::types::EmojiTag>,
}

impl Pin {
    pub fn from_json(v: &Value) -> Option<Self> {
        let id = v["rumor_id"].as_str()?.to_string();
        let content = v["edited"]["content"].as_str().or(v["content"].as_str()).unwrap_or_default().to_string();
        let imeta: Vec<HashMap<&str, &str>> = v["tags"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_array)
            .filter(|t| t.first().and_then(Value::as_str) == Some("imeta"))
            .map(|t| t.iter().skip(1).filter_map(Value::as_str).filter_map(|s| s.split_once(' ')).collect())
            .collect();
        let files = imeta
            .iter()
            .map(|f| {
                let mime = f.get("m").copied().unwrap_or_default();
                let sub = mime.split('/').nth(1).unwrap_or_default();
                let name = f.get("name").copied().filter(|n| !n.is_empty()).unwrap_or(if sub.is_empty() { "file" } else { sub });
                let ext = match name.rsplit_once('.') {
                    Some((_, e)) => e,
                    None => sub,
                };
                (name.to_string(), ext.to_ascii_lowercase())
            })
            .collect();
        let media = imeta.iter().find_map(|f| f.get("m")).and_then(|m| media_kind(m));
        let mut seen = HashSet::new();
        let emoji = v["tags"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_array)
            .filter_map(|t| match t.as_slice() {
                [k, code, url, ..] if k.as_str() == Some("emoji") => Some((code.as_str()?, url.as_str()?)),
                _ => None,
            })
            .filter(|(code, _)| !code.is_empty() && code.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '~')))
            .filter(|(code, _)| seen.insert(*code))
            .map(|(code, url)| vector_core::types::EmojiTag { shortcode: code.to_string(), url: url.to_string() })
            .collect();
        Some(Self { id, content, ms: v["ms"].as_u64().unwrap_or(0), files, media, jumpable: false, emoji })
    }

    /// A DM pin of a message this device holds.
    pub fn from_message(m: &Message) -> Self {
        let files: Vec<(String, String)> = m
            .attachments
            .iter()
            .map(|a| {
                let name = if a.name.is_empty() { a.extension.clone() } else { a.name.clone() };
                (name, a.extension.to_ascii_lowercase())
            })
            .collect();
        let media = files.first().and_then(|(_, ext)| media_kind(vector_core::crypto::mime_from_extension(ext)));
        Self { id: m.id.clone(), content: m.content.clone(), ms: m.at, files, media, jumpable: true, emoji: m.emoji_tags.clone() }
    }

    /// A DM pin whose message hasn't reached this device.
    pub fn absent(id: String, pinned_ms: u64) -> Self {
        let content = crate::t::pins_absent().to_string();
        Self { id, content, ms: pinned_ms, files: Vec::new(), media: None, jumpable: false, emoji: Vec::new() }
    }

    /// Whether the file a preview shows was sent as a spoiler.
    fn spoiler(&self) -> bool {
        self.files.first().is_some_and(|(name, _)| crate::attachments::spoiler_name(name))
    }

    fn lines(&self) -> usize {
        self.content.lines().filter(|l| !l.trim().is_empty()).count()
    }
}

fn media_kind(mime: &str) -> Option<&'static str> {
    ["image", "video"].into_iter().find(|k| mime.strip_prefix(k).is_some_and(|m| m.starts_with('/')))
}

/// What an expanded media pin draws.
pub enum Shot {
    Loading,
    Failed,
    /// The file on this device: held in memory by `hash`, else at `path`.
    Here { att: String, hash: Option<[u8; 32]>, path: Option<PathBuf>, ext: String },
    /// A video playing from its host, as the chat shows it.
    Streamed(String),
}

impl Shot {
    pub fn source(hash: Option<[u8; 32]>, path: Option<&PathBuf>) -> Option<crate::media::Source> {
        hash.map(crate::media::Source::Held).or_else(|| path.cloned().map(crate::media::Source::File))
    }

    /// `att`'s file, when nothing has to be fetched to draw it.
    pub fn of(att: &Attachment, root: &std::path::Path) -> Option<Shot> {
        let held = vector_core::simd::hex::hex_to_bytes_32_checked(&att.id).filter(|h| vector_core::media::resident(h));
        let path = (held.is_none() && att.downloaded && !att.resident && !att.path.is_empty()).then(|| root.join(&att.path));
        (held.is_some() || path.is_some()).then(|| Shot::Here { att: att.id.clone(), hash: held, path, ext: att.extension.to_ascii_lowercase() })
    }

    fn att(&self) -> Option<&str> {
        match self {
            Shot::Here { att, .. } | Shot::Streamed(att) => Some(att),
            Shot::Loading | Shot::Failed => None,
        }
    }

    /// The media cache's key for the picture of `pin`.
    pub fn key(pin: &str) -> String {
        format!("pin\0{pin}")
    }
}

/// The most a pin's picture takes, in the drawer.
const SHOT: (f32, f32) = (360., 240.);

#[derive(Default)]
pub struct Pins {
    /// Empty for a DM, whose `channel` is then the other person.
    pub community: String,
    /// The channel these pins are for; a different open chat shows none of it.
    pub channel: String,
    pub can_pin: bool,
    pub list: Vec<Pin>,
    pub sealed: bool,
    pub open: bool,
    pub expanded: HashSet<String>,
    /// Each channel's last known button state, so moving between channels doesn't flash it.
    pub shown: HashMap<String, bool>,
    /// The pictures of expanded media pins, by rumor id.
    pub previews: HashMap<String, Shot>,
    /// A DM pin's downloaded file, by rumor id.
    pub local: HashMap<String, Attachment>,
    /// Rows whose one-line preview is cut, as last laid out.
    pub clips: Rc<RefCell<HashMap<String, Rc<Cell<bool>>>>>,
}

impl Pins {
    /// The header button for `chat`: `Some(open)` while it shows.
    pub fn button(&self, chat: &str) -> Option<bool> {
        if self.channel != chat {
            return None;
        }
        self.shown.get(chat).copied().unwrap_or(false).then_some(self.open)
    }

    /// The Community whose names a pin's mentions resolve in.
    fn scope(&self) -> Option<&str> {
        Some(self.community.as_str()).filter(|c| !c.is_empty())
    }

    pub fn pinned(&self, id: &str) -> bool {
        self.list.iter().any(|p| p.id == id)
    }

    fn clip(&self, id: &str) -> Rc<Cell<bool>> {
        self.clips.borrow_mut().entry(id.to_string()).or_default().clone()
    }
}

#[derive(Clone)]
pub enum Act {
    Toggle,
    Close,
    Row(String),
    Expand(String),
    View(crate::viewer::Open),
    Open(String),
    Unpin(String),
    Text(String, crate::inline::Target),
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

fn click(on: &OnAct, act: Act) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let on = on.clone();
    move |_, w, cx| {
        cx.stop_propagation();
        on(act.clone(), w, cx)
    }
}

/// `pinsFormatDate`: MM/DD/YYYY, local.
fn date(ms: u64) -> String {
    crate::dates::at_ms(ms as i64).map(|d| crate::dates::date(&d, crate::dates::DateStyle::Padded)).unwrap_or_default()
}

/// `pinsFirstDisplayLine`: rules, fences and blank lines never lead a preview.
fn first_line(source: &str) -> &str {
    source
        .split('\n')
        .map(str::trim)
        .find(|l| {
            !l.is_empty()
                && !l.starts_with("```")
                && !(l.len() >= 3 && ["-", "*", "_"].iter().any(|c| l.chars().all(|x| x.to_string() == *c)))
        })
        .unwrap_or(source)
}

fn look() -> Look {
    Look::new(INTER, 14., 24., c(TEXT))
}

/// The attachment kinds, bold-ish after the words (`pinsAppendAttachmentKinds`).
fn kinds(pin: &Pin) -> Vec<Atom> {
    let mut l = look();
    l.weight = FontWeight::MEDIUM;
    pin.files
        .iter()
        .map(|(_, ext)| Atom::Text {
            text: if ext.is_empty() { crate::t::file_type_attachment().into() } else { crate::data::file_type(ext).1.into() },
            look: l.clone(),
            kind: Kind::Plain,
        })
        .collect()
}

fn control(id: SharedString, path: &'static str, hover: u32, on: &OnAct, act: Act) -> impl IntoElement {
    let tip = match &act {
        Act::Open(_) => crate::t::pins_reveal(),
        _ if path == "icons/x.svg" => crate::t::pins_unpin(),
        _ => crate::t::pins_show_more(),
    };
    div()
        .id(id.clone())
        .tip(tip)
        .group(id.clone())
        .size(px(22.))
        .flex_shrink_0()
        .cursor_pointer()
        .child(svg().path(path).size_full().text_color(c(ICON_MUTED)).group_hover(id, move |s| s.text_color(c(hover))))
        .on_click(click(on, act))
}

fn row(pins: &Pins, pin: &Pin, store: &Store, revealed: &HashMap<String, HashSet<u32>>, scale: f32, on: &OnAct) -> AnyElement {
    let none = HashSet::new();
    let revealed = revealed.get(&pin.id).unwrap_or(&none);
    let expanded = pins.expanded.contains(&pin.id);
    let clipped = pins.clip(&pin.id);
    let expandable = clipped.get() || pin.media.is_some() || pin.lines() > 1;
    let can_open = !pin.files.is_empty() && pin.media.is_none() && (!pins.community.is_empty() || pins.local.contains_key(&pin.id));
    let hot = pin.jumpable || expandable;
    let icon = pin.files.first().map(|(_, ext)| crate::data::file_type(ext).0);

    let mut controls = div()
        .flex_shrink_0()
        .h(px(24.))
        .ml(px(10.))
        .flex()
        .items_center()
        .gap(px(10.))
        .child(div().text_size(px(13.)).opacity(0.55).child(date(pin.ms)));
    if expandable {
        let up = expanded;
        controls = controls.child(
            div()
                .id(SharedString::from(format!("pin-more-{}", pin.id)))
                .size(px(22.))
                .cursor_pointer()
                .on_click(click(on, Act::Expand(pin.id.clone())))
                .child(
                    svg()
                        .path("icons/chevron-down.svg")
                        .size_full()
                        .text_color(c(ICON_MUTED))
                        .with_transformation(crate::kit::turn(format!("pin-more-{}", pin.id), up, std::f32::consts::PI, 0.25, crate::kit::css_ease())),
                ),
        );
    }
    if can_open {
        controls = controls.child(control(
            SharedString::from(format!("pin-open-{}", pin.id)),
            "icons/file-search.svg",
            ACCENT,
            on,
            Act::Open(pin.id.clone()),
        ));
    }
    if pins.can_pin {
        controls = controls.child(control(
            SharedString::from(format!("pin-unpin-{}", pin.id)),
            "icons/x.svg",
            crate::timeline::DANGER,
            on,
            Act::Unpin(pin.id.clone()),
        ));
    }

    let media = crate::media::shared();
    let custom = crate::timeline::custom_emoji(store, &media, &pin.emoji);
    let custom = custom.as_ref().map(|f| f as &dyn Fn(&str, f32) -> Option<crate::media::Custom>);
    let body: AnyElement = if expanded {
        let mut col = div().flex().flex_col();
        let source = demote(&pin.content);
        let blocks = markdown::parse(
            source.trim(),
            &markdown::Ctx {
                base: look(),
                revealed,
                custom,
                now: store.now_ms() as f64 / 1000.,
                mention: Some(&|npub: &str| store.name_in(npub, pins.scope())),
                tags: &[],
                mask: Some(&|t: &str| store.stream_mask(t)),
                colors: &[],
                go: Some(&|url: &str, look: &crate::inline::Look| crate::golinks::pill(store, url, pins.scope(), look)),
            },
        );
        let on_text: crate::inline::OnClick = {
            let (on, id) = (on.clone(), pin.id.clone());
            Rc::new(move |t, w, cx| on(Act::Text(id.clone(), t), w, cx))
        };
        let mut blocks = blocks;
        let tail = kinds(pin);
        if !tail.is_empty() {
            blocks.push(Block::Para(markdown::Para { atoms: tail.into(), base: look(), kind: ParaKind::Text }));
        }
        let mut prev = None;
        for (i, b) in blocks.iter().enumerate() {
            let (top, bottom) = crate::timeline::margins(b, i == 0, i + 1 == blocks.len());
            let gap = prev.map_or(top, |p: f32| p.max(top));
            col = col.child(div().mt(px(gap)).child(crate::timeline::block(b, &format!("pin-{}-{i}", pin.id), &on_text)));
            prev = Some(bottom);
        }
        col = col.children(prev.filter(|&p| p > 0.).map(|p| div().h(px(p))));
        if let Some(shot) = pins.previews.get(&pin.id) {
            let veiled = shot.att().is_some_and(|att| pin.spoiler() && !media.borrow().revealed.contains(att));
            col = col.child(div().mt(px(8.)).child(if veiled { veil() } else { picture(pin, shot, &media, scale, on) }));
        }
        col.into_any_element()
    } else {
        let source = store.resolve_mentions(first_line(&pin.content), pins.scope());
        let mut atoms = crate::preview::atoms(&source, usize::MAX, &look());
        if let Some(custom) = custom {
            atoms = crate::preview::with_customs(atoms, custom);
        }
        atoms.extend(kinds(pin));
        inline(atoms, look()).single_line().report_clip(clipped).into_any_element()
    };

    let id = pin.id.clone();
    div()
        .id(SharedString::from(format!("pin-{}", pin.id)))
        .flex()
        .items_start()
        .gap(px(6.))
        .px(px(16.))
        .py(px(8.))
        .border_b_1()
        .border_color(white_a(0.06))
        .text_size(px(14.))
        .line_height(px(24.))
        .text_color(c(TEXT))
        .when(hot, |d| d.cursor_pointer().hover(|d| d.bg(white_a(0.04))))
        .on_click(click(on, Act::Row(id)))
        .child(
            svg()
                .path(match icon {
                    Some(name) => SharedString::from(format!("icons/{name}.svg")),
                    None => "ui/pin-row.svg".into(),
                })
                .size(px(20.))
                .mt(px(2.))
                .flex_shrink_0()
                .text_color(c(ACCENT)),
        )
        .child(div().flex_1().min_w_0().child(body))
        .child(controls)
        .into_any_element()
}

/// A spoiler not yet tapped open in the chat, where its message is a jump away.
fn veil() -> AnyElement {
    div()
        .w(px(SHOT.0 * 0.5))
        .max_w_full()
        .h(px(SHOT.1 * 0.5))
        .rounded(px(8.))
        .bg(white_a(0.06))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .child(svg().path("icons/eye-off.svg").size(px(18.)).text_color(c(0xffffff)))
        .child(div().text_size(px(13.)).child(crate::t::file_spoiler()))
        .into_any_element()
}

/// An image, or a video's first frame, from the file on this device.
fn picture(pin: &Pin, shot: &Shot, media: &Rc<RefCell<crate::media::Media>>, scale: f32, on: &OnAct) -> AnyElement {
    use crate::media::Slot;
    let waiting = || div().w(px(SHOT.0 * 0.5)).max_w_full().h(px(SHOT.1 * 0.5)).rounded(px(8.)).bg(white_a(0.06)).into_any_element();
    let failed = || div().text_size(px(13.)).opacity(0.6).child(crate::t::file_download_failed()).into_any_element();
    let clip = |att: &str| match media.borrow().clips.get(att) {
        Some(crate::media::Streaming::Ready(s)) => Some(crate::audio::AudioInputSpec::Stream(s.clone())),
        _ => None,
    };
    let (att, input) = match shot {
        Shot::Loading => return waiting(),
        Shot::Failed => return failed(),
        Shot::Streamed(att) => match clip(att) {
            Some(input) => (att, input),
            None if matches!(media.borrow().clips.get(att), Some(crate::media::Streaming::Opening)) => return waiting(),
            None => return div().into_any_element(),
        },
        Shot::Here { att, hash, path, .. } => match Shot::source(*hash, path.as_ref()) {
            Some(crate::media::Source::Held(h)) => (att, crate::audio::AudioInputSpec::Held(h)),
            Some(crate::media::Source::File(p)) => (att, crate::audio::AudioInputSpec::File(p)),
            None => return failed(),
        },
    };
    let fit = |w: u32, h: u32| {
        let (w, h) = (w.max(1) as f32 / scale, h.max(1) as f32 / scale);
        let k = (SHOT.0 / w).min(SHOT.1 / h).min(1.);
        (w * k, h * k)
    };
    let id = SharedString::from(format!("pin-shot-{}", pin.id));
    if pin.media == Some("video") {
        let mut media = media.borrow_mut();
        media.videos.want_probe(att, &input, (crate::video::MAX_W, crate::video::MAX_H));
        if media.videos.failed(att) {
            return div().into_any_element();
        }
        let frame = media.videos.clip(att).and_then(|c| {
            let info = c.info.as_ref()?;
            Some((info.poster.clone().or_else(|| c.picture())?, info.w, info.h))
        });
        let Some((image, w, h)) = frame else { return waiting() };
        let (w, h) = fit(w, h);
        return div()
            .relative()
            .w(px(w))
            .max_w_full()
            .aspect_ratio(w / h)
            .child(crate::kit::lit(img(image).absolute().size_full().object_fit(gpui::ObjectFit::Cover).rounded(px(8.))))
            .child(
                div().absolute().inset_0().flex().items_center().justify_center().child(
                    div()
                        .size(px(40.))
                        .rounded_full()
                        .bg(gpui::black().opacity(0.55))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(svg().path("icons/play.svg").size(px(18.)).text_color(c(0xffffff))),
                ),
            )
            .into_any_element();
    }
    let Shot::Here { hash, path, ext, .. } = shot else { return failed() };
    let Some(source) = Shot::source(*hash, path.as_ref()) else { return failed() };
    let max = (((SHOT.0 * scale).ceil() as u32).max(1), ((SHOT.1 * scale).ceil() as u32).max(1));
    let slot = media.borrow_mut().still(&Shot::key(&pin.id), source, ext, max);
    match slot {
        Slot::Loading => waiting(),
        Slot::Failed => failed(),
        Slot::Ready { image, w, h } => {
            let (dw, dh) = fit(w, h);
            let full = crate::viewer::Full { hash: *hash, path: path.clone(), ext: ext.clone(), url: None };
            let open = crate::viewer::Open { image: image.clone(), w, h, full: Some(full) };
            let on = on.clone();
            div()
                .id(id)
                .w(px(dw))
                .max_w_full()
                .h(px(dh))
                .cursor_pointer()
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    on(Act::View(open.clone()), window, cx)
                })
                .child(img(image).size_full().object_fit(gpui::ObjectFit::Contain).rounded(px(8.)))
                .into_any_element()
        }
    }
}

/// Headers demote to bold body text inside the drawer.
fn demote(source: &str) -> String {
    source
        .split('\n')
        .map(|l| {
            let h = l.chars().take_while(|&c| c == '#').count();
            if (1..=6).contains(&h) && l[h..].starts_with(char::is_whitespace) && !l[h..].trim().is_empty() {
                format!("**{}**", l[h..].trim())
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The drawer and the dimmed conversation behind it, laid over the message list.
/// `shown` falls from 1 as the drawer shuts (`pins-drawer-shut`).
pub fn drawer(pins: &Pins, store: &Store, revealed: &HashMap<String, HashSet<u32>>, max_h: f32, shown: f32, scale: f32, on: &OnAct) -> AnyElement {
    let notice = |text: SharedString| {
        div().p(px(16.)).text_size(px(13.)).opacity(0.6).text_center().child(text).into_any_element()
    };
    let list: Vec<AnyElement> = if pins.sealed {
        vec![notice(crate::t::pins_locked())]
    } else if pins.list.is_empty() {
        vec![notice(crate::t::pins_none())]
    } else {
        pins.list.iter().map(|p| row(pins, p, store, revealed, scale, on)).collect()
    };
    let el = div()
        .absolute()
        .size_full()
        .top_0()
        .left_0()
        .opacity(shown)
        .child(
            div()
                .id("pins-scrim")
                .absolute()
                .size_full()
                // `blur(6px) brightness(.45)` without a blur: darker, so the words drop back as far.
                .bg(ca(0, 0, 0, 0.72))
                .occlude()
                .on_click(click(on, Act::Close)),
        )
        .child(
            div()
                .id("pins-drawer")
                .occlude()
                .absolute()
                .top(px(-1.))
                .left_0()
                .right_0()
                .bg(c(0x0d0d0d))
                .border_1()
                .border_t_0()
                .border_color(white_a(0.12))
                .rounded_b(px(12.))
                .text_color(c(TEXT))
                .child(div().id("pins-list").max_h(px(max_h)).overflow_y_scroll().children(list))
                .child(
                    div()
                        .id("pins-close")
                        .h(px(41.))
                        .border_t_1()
                        .border_color(white_a(0.12))
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(4.))
                        .cursor_pointer()
                        .text_size(px(14.))
                        .on_click(click(on, Act::Close))
                        .child(crate::t::pins_click_close())
                        .child(svg().path("ui/pins-close.svg").size(px(20.)).text_color(c(ACCENT))),
                )
                // `pins-drawer-open`: down 10px and in over 0.18 s.
                .with_animation(
                    "pins-drawer-in",
                    gpui::Animation::new(std::time::Duration::from_millis(180)).with_easing(crate::kit::bezier(0., 0., 0.58, 1.)),
                    move |d, t| d.top(px(-1. - 10. * (1. - t * shown))).opacity(t),
                ),
        )
        .into_any_element();
    gpui::pass_through(el, shown < 1.).into_any_element()
}

/// `.pins-header-btn`: the 40px toggle left of the ⋯. The header's own colour rule outranks
/// `.pins-open`, so it stays grey either way.
pub fn button(on: OnAct) -> impl IntoElement {
    div()
        .id("pins-btn")
        .tip(crate::t::pins_title())
        .size(px(40.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_click(click(&on, Act::Toggle))
        .child(svg().path("ui/pin.svg").size(px(20.5)).text_color(c(ICON_MUTED)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dm_pin_knows_its_picture_or_video() {
        let media = |ext: &str| {
            let att = Attachment { extension: ext.into(), ..Default::default() };
            Pin::from_message(&Message { attachments: vec![att], ..Default::default() }).media
        };
        assert_eq!(["jxl", "GIF", "mp4", "webm"].map(media), [Some("image"), Some("image"), Some("video"), Some("video")]);
        assert_eq!(["mp3", "pdf", ""].map(media), [None; 3]);
    }
}
