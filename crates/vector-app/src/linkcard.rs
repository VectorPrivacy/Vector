//! The OpenGraph card under a message with a link (`LinkPreview.svelte`): favicon and title,
//! the description with its line breaks, then the picture, or a video's frame that opens it.

use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, prelude::*, px, svg};
use crate::pic::img;
use vector_core::types::{Message, SiteMetadata};

use crate::inline::Target;
use crate::media::{FAVICON, Linked, Shown};
use crate::theme::*;
use crate::timeline::{Act, Ctx, TEXT_LH, TEXT_SIZE};
use crate::translation::Pv;

pub(crate) const MAX_W: f32 = 480.;
/// The most of a card picture\'s height that shows.
pub(crate) const PICTURE_H: f32 = 350.;
/// A description longer than this ends in "…" so a card never outgrows its message.
const DESC_MAX: usize = 200;

/// What a card's play button asks for: the player window, on `provider`'s `id`.
#[derive(Clone)]
pub struct Play {
    pub provider: &'static str,
    pub id: String,
    pub start: u32,
    pub title: String,
}

/// A link a card can play: a YouTube video or a SoundCloud track.
struct Playable {
    youtube: bool,
    id: String,
    href: Option<String>,
    /// Seconds into a YouTube video its link starts at.
    start: u32,
}

/// `90`, `90s` or `1h2m3s` in seconds; anything else, or past six digits, is the start.
fn youtube_seconds(t: &str) -> u32 {
    let mut total: u64 = 0;
    let mut num = String::new();
    let mut seen = Vec::new();
    for ch in t.chars() {
        if ch.is_ascii_digit() {
            num.push(ch);
            continue;
        }
        let unit = match ch {
            'h' => 3600,
            'm' => 60,
            's' => 1,
            _ => return 0,
        };
        if num.is_empty() || seen.iter().any(|&u| u <= unit) {
            return 0;
        }
        seen.push(unit);
        total += num.parse::<u64>().unwrap_or(0) * unit;
        num.clear();
    }
    if !num.is_empty() {
        if seen.contains(&1) {
            return 0;
        }
        total += num.parse::<u64>().unwrap_or(0);
    }
    if total <= 999_999 { total as u32 } else { 0 }
}

fn host(u: &reqwest::Url) -> String {
    u.host_str().unwrap_or("").to_ascii_lowercase()
}

/// `youtubeVideo` / `soundcloudTrack`.
fn playable(href: &str) -> Option<Playable> {
    let u = reqwest::Url::parse(href).ok()?;
    let h = host(&u);
    let yt = h
        .trim_start_matches("www.")
        .trim_start_matches("m.")
        .trim_start_matches("music.");
    let id = if yt == "youtu.be" {
        u.path().split('/').nth(1).map(str::to_string)
    } else if yt == "youtube.com" || yt == "youtube-nocookie.com" {
        if u.path() == "/watch" {
            u.query_pairs()
                .find(|(k, _)| k == "v")
                .map(|(_, v)| v.into_owned())
        } else {
            let mut parts = u.path().split('/').skip(1);
            match (parts.next(), parts.next()) {
                (Some("shorts" | "embed" | "live" | "v"), Some(id)) => Some(id.to_string()),
                _ => None,
            }
        }
    } else {
        None
    };
    if let Some(id) = id.filter(|id| {
        id.len() == 11
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    }) {
        let start = u
            .query_pairs()
            .find(|(k, _)| k == "t")
            .or_else(|| u.query_pairs().find(|(k, _)| k == "start"))
            .map_or(0, |(_, v)| youtube_seconds(&v));
        return Some(Playable {
            youtube: true,
            id,
            href: None,
            start,
        });
    }
    const PAGES: [&str; 21] = [
        "discover",
        "stream",
        "you",
        "search",
        "upload",
        "charts",
        "tags",
        "stations",
        "pages",
        "settings",
        "messages",
        "notifications",
        "people",
        "popular",
        "terms-of-use",
        "pro",
        "mobile",
        "jobs",
        "imprint",
        "logout",
        "signin",
    ];
    if h.trim_start_matches("www.").trim_start_matches("m.") != "soundcloud.com" {
        return None;
    }
    let slug = |s: &str| {
        (1..=255).contains(&s.len())
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    };
    let mut parts: Vec<&str> = u.path().trim_end_matches('/').split('/').skip(1).collect();
    if parts
        .first()
        .is_none_or(|p| !slug(p) || PAGES.contains(&p.to_ascii_lowercase().as_str()))
    {
        return None;
    }
    let secret = (parts.len() > 2
        && parts.last().is_some_and(|s| {
            s.len() > 2 && s.starts_with("s-") && s[2..].bytes().all(|b| b.is_ascii_alphanumeric())
        }))
    .then(|| parts.pop())
    .flatten();
    let ok = (parts.len() == 2 && slug(parts[1]) && parts[1] != "sets")
        || (parts.len() == 3 && parts[1] == "sets" && slug(parts[2]));
    ok.then(|| Playable {
        youtube: false,
        id: parts
            .into_iter()
            .chain(secret)
            .collect::<Vec<_>>()
            .join("/"),
        href: None,
        start: 0,
    })
}

fn urls(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| c.is_whitespace())
        .filter(|t| t.starts_with("http://") || t.starts_with("https://"))
}

/// `_dmsgPreviewVideo`: what the card plays, with the link as it was sent.
/// What `m`'s card plays, as its play button asks for it.
#[cfg(feature = "test-build")]
pub fn play_of(m: &Message) -> Option<Play> {
    let meta = m.preview_metadata.as_ref()?;
    let v = video(m, meta)?;
    Some(Play { provider: if v.youtube { "youtube" } else { "soundcloud" }, id: v.id, start: v.start, title: meta.og_title.clone().unwrap_or_default() })
}

fn video(m: &Message, meta: &SiteMetadata) -> Option<Playable> {
    let sent: Vec<Playable> = urls(&m.content)
        .filter_map(|href| {
            playable(href).map(|p| Playable {
                href: Some(href.to_string()),
                ..p
            })
        })
        .collect();
    let mut card = match &meta.og_url {
        Some(u) => playable(u),
        None => sent.first().map(|p| Playable {
            youtube: p.youtube,
            id: p.id.clone(),
            href: p.href.clone(),
            start: p.start,
        }),
    };
    let youtube_host = reqwest::Url::parse(&meta.domain).is_ok_and(|u| {
        matches!(
            host(&u)
                .trim_start_matches("www.")
                .trim_start_matches("m.")
                .trim_start_matches("music."),
            "youtube.com" | "youtu.be"
        )
    });
    if card.is_none() && youtube_host {
        let thumb = meta.og_image.clone().unwrap_or_default();
        let thumb = percent_decode(&thumb);
        card = sent
            .iter()
            .find(|v| thumb.contains(&format!("/vi/{}/", v.id)))
            .or(sent.first())
            .map(|p| Playable {
                youtube: p.youtube,
                id: p.id.clone(),
                href: p.href.clone(),
                start: p.start,
            });
    }
    let card = card?;
    Some(match sent.into_iter().find(|v| v.id == card.id) {
        Some(v) => v,
        None => card,
    })
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16)
        {
            out.push(v);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A link a page's own metadata names: only http(s) reaches the opener.
fn safe_url(url: &str) -> Option<String> {
    let has_scheme = url.split_once(':').is_some_and(|(s, _)| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
    });
    let u = reqwest::Url::parse(&if has_scheme {
        url.to_string()
    } else {
        format!("https://{url}")
    })
    .ok()?;
    matches!(u.scheme(), "http" | "https").then(|| u.to_string())
}

fn is_media_text(text: &str) -> bool {
    urls(text).any(|u| crate::timeline::picture_link(u).is_some() || crate::timeline::is_video_url(u))
}

/// A card's title and description, as translation reads them: the description with its `<br>`s as blank lines.
pub fn texts(meta: &SiteMetadata) -> (String, String) {
    let title = [&meta.title, &meta.og_title]
        .into_iter()
        .flatten()
        .map(|t| crate::kit::one_line(t))
        .find(|t| !t.is_empty())
        .map(std::borrow::Cow::into_owned)
        .unwrap_or_default();
    let desc = meta.og_description.as_deref().or(meta.description.as_deref()).unwrap_or_default();
    (title, split_br(desc).join("\n\n"))
}

enum Resolved {
    Pending,
    Video(std::rc::Rc<crate::backend::linkvideo::Found>),
    Plain,
}

/// The video behind a link, asked for the first time it is seen.
fn resolved_linkvideo(ctx: &Ctx, p: crate::backend::linkvideo::Provider) -> Resolved {
    let mut media = ctx.media.borrow_mut();
    let key = p.key();
    match media.linkvideos.get(&key) {
        Some(Some(Some(f))) => Resolved::Video(f.clone()),
        Some(Some(None)) => Resolved::Plain,
        Some(None) => Resolved::Pending,
        None => {
            media.linkvideos.insert(key, None);
            media.linkvideo_queue.push(p);
            Resolved::Pending
        }
    }
}

/// The card for `m`, or `None`; a message with a link and no metadata yet asks for it once.
pub fn card(ctx: &Ctx, m: &Message) -> Option<AnyElement> {
    if m.pending || m.failed || m.content.is_empty() {
        return None;
    }
    let lower = m.content.to_ascii_lowercase();
    // A video or GIF link shows by itself instead.
    let plays_bare = |t: &str| crate::timeline::is_video_url(t) || crate::backend::sitevideo::giphy_gif(t).is_some();
    if lower.contains("vectorapp.io/profile/npub1") || m.content.split(char::is_whitespace).any(plays_bare) {
        return None;
    }
    let shared = |u: &str| {
        let u = u.to_ascii_lowercase();
        let u = u
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .trim_start_matches("www.");
        u.starts_with("vectorapp.io/emojis/pack/") || u.starts_with("vectorapp.io/invite")
    };
    if ctx.held || ctx.media.borrow().web_previews_off {
        return None;
    }
    let post = match urls(&m.content).find_map(|u| crate::backend::linkvideo::detect(u).map(|p| (u, p))) {
        Some((u, p)) => match resolved_linkvideo(ctx, p) {
            Resolved::Pending => return None,
            Resolved::Video(f) => Some((u.to_string(), f)),
            Resolved::Plain => None,
        },
        None => None,
    };
    let synth;
    let meta = if let Some((u, f)) = &post {
        synth = SiteMetadata {
            domain: f.domain.clone(),
            og_title: None,
            og_description: f.description.clone(),
            og_image: None,
            og_url: Some(u.clone()),
            og_type: None,
            title: f.title.clone(),
            description: None,
            favicon: f.favicon.clone(),
        };
        &synth
    } else {
        let Some(meta) = &m.preview_metadata else {
        // Links a Nostr card covers, invites and pack shares are not pages to preview.
        let previewable = urls(&m.content).any(|u| {
            u.starts_with("https://")
                && !shared(u)
                && vector_core::nostr_embed::EmbedRef::from_url(u).is_none()
                && !u.starts_with('<')
                && crate::backend::streamable::id(u).is_none()
        });
        if previewable && !is_media_text(&m.content) {
            let mut media = ctx.media.borrow_mut();
            if media.meta_asked.insert(m.id.clone()) {
                media.meta_queue.push((ctx.chat.id.clone(), m.id.clone()));
            }
        }
        return None;
        };
        meta
    };
    if meta.og_url.as_deref().is_some_and(shared) {
        return None;
    }
    if urls(&m.content).any(|u| crate::backend::streamable::id(u).is_some()) {
        return None;
    }
    // A card for a hidden person's profile page would show their name and picture.
    if urls(&m.content).any(|u| u.starts_with("http") && ctx.store.stream_mask(u).is_some()) {
        return None;
    }
    if !urls(&m.content).any(|u| {
        u.starts_with("https://") && vector_core::nostr_embed::EmbedRef::from_url(u).is_none()
    }) {
        return None;
    }
    let (title_src, desc_src) = texts(meta);
    let (title_key, desc_key) = (Pv::Title.key(&m.id), Pv::Desc.key(&m.id));
    let title_tr = ctx.translations.get(&title_key);
    let desc_tr = ctx.translations.get(&desc_key);
    let title = match title_tr.and_then(|t| t.text(&title_src)) {
        Some(t) => Some(t.to_string()),
        None => (!title_src.is_empty()).then(|| title_src.clone()),
    };
    if crate::backend::translate::translator().is_some() && !m.mine && crate::backend::translate::has_lid() {
        let key = format!("{}|{}", m.id, crate::backend::translate::target());
        let mut media = ctx.media.borrow_mut();
        if !ctx.translations.preview_read(&m.id, &title_src, &desc_src, &crate::backend::translate::target()) && media.preview_asked.insert(key) {
            media.preview_queue.push((m.id.clone(), title_src.clone(), desc_src.clone()));
        }
    }
    let description = desc_tr.and_then(|t| t.text(&desc_src)).map_or(desc_src.clone(), str::to_string);
    let description = match description.char_indices().nth(DESC_MAX) {
        Some((cut, _)) => format!("{}…", description[..cut].trim_end()),
        None => description,
    };
    if post.is_none() && meta.og_image.is_none() && title.is_none() && description.is_empty() {
        return None;
    }
    let video = video(m, meta);
    let url = video
        .as_ref()
        .and_then(|v| v.href.clone())
        .or(meta.og_url.clone())
        .unwrap_or(meta.domain.clone());
    let image = meta.og_image.clone();
    let audio = video.as_ref().is_some_and(|v| !v.youtube);

    let open = {
        let (act, id, url) = (ctx.on_act.clone(), m.id.clone(), url.clone());
        move |_: &gpui::ClickEvent, w: &mut gpui::Window, cx: &mut gpui::App| {
            if let Some(u) = safe_url(&url) {
                act(&id, Act::Text(Target::Link(u.into())), w, cx);
            }
        }
    };

    // The favicon sits in the title's first line, which wraps under it like Tauri's float.
    let favicon_url = meta.favicon.as_deref();
    let (favicon, indent): (Option<AnyElement>, f32) = match favicon_url.map(|f| ctx.media.borrow_mut().linked(f, FAVICON)) {
        Some(Linked::Ready { image, w, h }) => {
            let wide = 15. * w as f32 / h.max(1) as f32;
            let el = match favicon_url.and_then(|f| ctx.media.borrow().live_of(f)) {
                Some(live) => crate::media::live_picture(live, px(0.), gpui::ObjectFit::Fill)
                    .absolute()
                    .top(px(1.))
                    .left_0()
                    .h(px(15.))
                    .w(px(wide))
                    .into_any_element(),
                None => img(image).absolute().top(px(1.)).left_0().h(px(15.)).w(px(wide)).into_any_element(),
            };
            (Some(el), wide + 8.)
        }
        // An image with no picture yet is only its margin; one that failed is gone.
        Some(Linked::Loading(_)) => (None, 8.),
        _ => (None, 0.),
    };
    let lines: Vec<&str> = description.split('\n').collect();
    let image_url = image.as_deref();
    let outer = if ctx.content_w > 0. { (MAX_W + 22.).min(ctx.content_w) } else { MAX_W + 22. };
    let inner = outer - 22.;
    let frame_h = if audio { 166. } else { (inner * 9. / 16.).max(200.) };
    let shown = if video.is_some() { Shown::filling(inner, frame_h) } else { Shown::across(inner, PICTURE_H) };
    let picture = image_url.map(|u| ctx.media.borrow_mut().linked_card(u, &m.id, shown));

    // The pill sits after the description, or after the title when there is none.
    let pill = |t: Option<&crate::translation::Translation>| t.and_then(|t| crate::translation::tag_as(t, crate::translation::PREVIEW_ACTION));
    let (desc_pill, title_pill) = match (desc_tr.and_then(|_| pill(desc_tr)), description.is_empty()) {
        (Some(p), _) => (Some(p), None),
        (None, true) => (None, pill(title_tr)),
        (None, false) => (None, None),
    };
    let tr_click: crate::inline::OnClick = {
        let (act, id) = (ctx.on_act.clone(), m.id.clone());
        std::rc::Rc::new(move |t, w, cx| {
            if let Target::Action(a) = t
                && let Some(a) = crate::translation::parse_preview(&a)
            {
                cx.stop_propagation();
                act(&id, Act::PreviewTranslate(a), w, cx);
            }
        })
    };
    let mut card = div()
        .id(gpui::SharedString::from(format!("card-{}", m.id)))
        .relative()
        .mt(px(8.))
        .max_w(px(outer))
        .px(px(10.))
        .pt(px(8.))
        .pb(px(
            if !description.is_empty() && image.is_some() && !audio {
                0.
            } else {
                8.
            },
        ))
        .rounded(px(8.))
        .border_1()
        .border_color(white_a(0.08))
        .bg(ca(0, 0, 0, 0.3))
        .cursor_pointer()
        .on_click(open.clone())
        // The left edge in the accent, uniform with the rest.
        .child(
            div()
                .absolute()
                .left(px(-1.))
                .top(px(7.))
                .bottom(px(7.))
                .w(px(1.))
                .bg(c(PRIMARY)),
        )
        .child({
            use crate::inline::{Atom, Kind, Look};
            let look = Look::chat(crate::theme::RUBIK, TEXT_SIZE, TEXT_LH, white_a(0.85));
            let text: gpui::SharedString = title.clone().unwrap_or_else(|| crate::t::embed_link_preview().into()).into();
            let mut atoms = Vec::with_capacity(2);
            if indent > 0. {
                atoms.push(Atom::Gap(indent));
            }
            atoms.push(Atom::Text { text, look: look.clone(), kind: Kind::Plain });
            if let Some(p) = title_pill {
                atoms.extend([Atom::Gap(6.), p]);
            }
            div()
                .relative()
                .min_w_0()
                .children(favicon)
                .child(crate::inline::inline(atoms, look).clamp(2).id(gpui::SharedString::from(format!("card-title-{}", m.id))).on_click(tr_click.clone()))
        });
    if !description.is_empty() {
        use crate::inline::{Atom, Kind, Look};
        let look = Look::chat(crate::theme::RUBIK, 13., 18.2, white_a(0.7));
        let mut atoms = Vec::with_capacity(lines.len() * 2);
        for (i, l) in lines.into_iter().enumerate() {
            if i > 0 {
                atoms.push(Atom::Break);
            }
            if !l.is_empty() {
                atoms.push(Atom::Text { text: l.to_string().into(), look: look.clone(), kind: Kind::Plain });
            }
        }
        if let Some(p) = desc_pill {
            atoms.extend([Atom::Gap(6.), p]);
        }
        card = card.child(
            div()
                .mt(px(4.))
                .child(crate::inline::inline(atoms, look).clamp(3).id(gpui::SharedString::from(format!("card-desc-{}", m.id))).on_click(tr_click)),
        );
    }
    let sc = video.as_ref().filter(|v| !v.youtube).map(|v| crate::soundcloud::att_id(&v.id));
    let sc_player = sc.as_ref().and_then(|att| {
        let media = ctx.media.borrow();
        media.audio.player(att)?;
        let name = title.clone().unwrap_or_else(|| "SoundCloud".into()); // i18n-exempt: brand name
        let att = vector_core::Attachment { id: att.clone(), name, ..Default::default() };
        let tags = media.audio.tags(&att.id).cloned();
        let (on_act, msg, aid) = (ctx.on_act.clone(), m.id.clone(), att.id.clone());
        Some(
            div()
                .id("sc-player")
                .mt(px(6.))
                .w(px(inner))
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(crate::audio::view(
                    &att,
                    media.audio.player(&att.id),
                    media.audio.duration(&att.id),
                    tags.as_deref(),
                    None,
                    false,
                    None,
                    None,
                    &media.audio.narrow,
                    None,
                    crate::audio::MIN_W.min(inner),
                    ctx.overlay,
                    std::rc::Rc::new(move |a, w, cx| on_act(&msg, Act::Audio(aid.clone(), a), w, cx)),
                ))
                .into_any_element(),
        )
    });
    let inline = video.as_ref().is_some_and(|v| v.youtube)
        && ctx.media.borrow().inline.as_ref().is_some_and(|i| i.msg == m.id && !i.floating);
    if let Some(player) = sc_player {
        card = card.child(player);
    } else if inline {
        // Its own player shows through: presses there are the page's.
        card = card.child(
            div()
                .mt(px(6.))
                .w(px(inner))
                .h(px((inner * 9. / 16.).max(200.)))
                .rounded(px(4.))
                .overflow_hidden()
                .bg(c(0x000000))
                .child(crate::miniapp::inline_hole()),
        );
    } else if let Some((u, f)) = post.as_ref().filter(|_| video.is_none()) {
        let v = crate::embeds::Media {
            url: f.video_url.clone(),
            is_video: true,
            width: f.width,
            height: f.height,
            poster: f.poster.clone(),
            size: None,
            duration: f.duration,
            sha256: None,
            fallbacks: Vec::new(),
        };
        card = card.child(div().mt(px(6.)).w_full().child(crate::embeds::card_video(ctx, m, u, v, inner)));
    } else if let Some(v) = &video {
        let mut frame = div()
            .relative()
            .mt(px(6.))
            .w(px(inner))
            .rounded(px(4.))
            .overflow_hidden()
            .bg(c(0x000000));
        // Sized in pixels: a ratio left to layout grows past a card narrower than the picture.
        frame = frame.h(px(frame_h));
        if let Some(Linked::Ready { image, .. }) = &picture {
            let live = image_url.and_then(|u| ctx.media.borrow().live_of(u));
            frame = frame.child(match live {
                Some(live) => crate::media::live_picture(live, px(0.), gpui::ObjectFit::Cover)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .into_any_element(),
                None => img(image.clone())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(gpui::ObjectFit::Cover)
                    .into_any_element(),
            });
        }
        let refused = ctx.store.player_refused.get(&m.id).cloned();
        let playable = refused.is_none() && ctx.store.players_available();
        let service = if audio { "SoundCloud" } else { "YouTube" };
        let label = refused.unwrap_or_else(|| if playable { crate::t::embed_plays_from(&*service).into() } else { crate::t::embed_opens_browser().into() });
        let play = {
            let (act, id, req) = (
                ctx.on_act.clone(),
                m.id.clone(),
                Play { provider: if v.youtube { "youtube" } else { "soundcloud" }, id: v.id.clone(), start: v.start, title: title.clone().unwrap_or_default().to_string() },
            );
            let open = open.clone();
            move |e: &gpui::ClickEvent, w: &mut gpui::Window, cx: &mut gpui::App| {
                cx.stop_propagation();
                if playable {
                    act(&id, Act::Play(req.clone()), w, cx);
                } else {
                    open(e, w, cx);
                }
            }
        };
        frame = frame.child(
            div()
                .id("play")
                .on_click(play)
                .group("play")
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .bg(ca(0, 0, 0, 0.25))
                .hover(|s| s.bg(ca(0, 0, 0, 0.4)))
                .child(
                    div()
                        .size(px(58.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(ca(0, 0, 0, 0.6))
                        .border_1()
                        .border_color(white_a(0.15))
                        .child(
                            svg()
                                .path(if playable { "icons/play.svg" } else { "icons/external.svg" })
                                .size(px(if playable { 26. } else { 22. }))
                                .text_color(c(0xffffff)),
                        ),
                )
                .child(
                    div()
                        .px(px(8.))
                        .py(px(3.))
                        .rounded(px(10.))
                        .bg(ca(0, 0, 0, 0.6))
                        .text_size(px(12.))
                        .line_height(px(16.8))
                        .text_color(c(0xffffff))
                        .child(label),
                ),
        );
        card = card.child(crate::kit::lit(frame));
    } else if let Some(Linked::Ready { image, w, h }) = picture {
        // A height in pixels: left to the ratio, a picture smaller than the card is measured
        // at its own height and painted taller, over the rows below.
        let view = crate::viewer::Open { image: image.clone(), w, h, full: image_url.map(crate::viewer::Full::linked) };
        let h = (inner * h.max(1) as f32 / w.max(1) as f32).min(PICTURE_H);
        let live = image_url.and_then(|u| ctx.media.borrow().live_of(u));
        let (act, id) = (ctx.on_act.clone(), m.id.clone());
        card = card.child(
            div()
                .id(gpui::SharedString::from(format!("card-img-{}", m.id)))
                .mt(px(6.))
                .w_full()
                .h(px(h))
                .cursor_pointer()
                .on_click(move |_, w, cx| {
                    cx.stop_propagation();
                    act(&id, Act::View(view.clone()), w, cx)
                })
                .child(match live {
                    Some(live) => div()
                        .size_full()
                        .child(crate::media::live_picture(live, px(4.), gpui::ObjectFit::Cover).size_full())
                        .into_any_element(),
                    None => img(image)
                        .size_full()
                        .object_fit(gpui::ObjectFit::Cover)
                        .rounded(px(4.))
                        .into_any_element(),
                }),
        );
    }
    Some(card.into_any_element())
}

/// The description split at `<br>`, `<br/>` and `<br />`, any case.
fn split_br(s: &str) -> Vec<&str> {
    let lower = s.to_ascii_lowercase();
    let mut out = Vec::new();
    let mut at = 0;
    let mut from = 0;
    while let Some(i) = lower[from..].find("<br") {
        let start = from + i;
        let rest = &lower[start + 3..];
        let tail = rest.trim_start_matches(char::is_whitespace);
        let tail = tail.strip_prefix('/').unwrap_or(tail);
        if let Some(after) = tail.strip_prefix('>') {
            let end = lower.len() - after.len();
            out.push(&s[at..start]);
            at = end;
            from = end;
        } else {
            from = start + 3;
        }
    }
    out.push(&s[at..]);
    out
}
