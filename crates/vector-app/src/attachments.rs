//! A message's attachments (`Attachments.svelte` and its leaves): pictures, the thumbhash blur
//! a picture waits behind, and file boxes. Transfer state lives in [`Media`]; the message only
//! says whether its bytes are here.

use crate::kit::Tipped as _;
use crate::t;
use std::f32::consts::TAU;
use std::sync::{Arc, LazyLock};
use web_time::Instant;

use gpui::{AnyElement, Bounds, FontWeight, Hsla, IntoElement, ParentElement, Pixels, RenderImage, SharedString, Styled, canvas, div, point, prelude::*, px, svg};
use crate::pic::img;
use vector_core::types::{Attachment, Message};

use crate::data;
use crate::media::Glide;
use crate::media::{self, Media, Slot, Source, Transfer};
use crate::theme::*;
use crate::timeline::{Act, Ctx, DANGER};


const BOX_BG: u32 = 0x161616;
const BOX_BG_HOVER: u32 = 0x1d1d1d;
const BOX_LINE: u32 = 0x262626;
const BOX_LINE_HOVER: u32 = 0x363636;

pub static EPOCH: LazyLock<Instant> = LazyLock::new(Instant::now);

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Ready,
    Downloading,
    Idle,
}

fn ext(att: &Attachment) -> String {
    att.extension.to_ascii_lowercase()
}

pub fn spoiler(att: &Attachment) -> bool {
    spoiler_name(&att.name)
}

pub fn spoiler_name(name: &str) -> bool {
    name.to_uppercase().starts_with("SPOILER_")
}

/// A spoiler nobody here has tapped open.
pub fn veiled(media: &Media, att: &Attachment) -> bool {
    spoiler(att) && !media.revealed.contains(&att.id)
}

/// Held in memory right now: memory lets go of an idle file, which is then fetched again
/// rather than drawn blank.
pub fn held(att: &Attachment) -> bool {
    att.resident && vector_core::simd::hex::hex_to_bytes_32_checked(&att.id).is_some_and(|h| vector_core::media::resident(&h))
}

/// Its bytes are on this device.
pub fn local(att: &Attachment) -> bool {
    held(att) || (att.downloaded && !att.path.is_empty())
}

/// Whether Copy and Save are offered: a clip that plays from its host is fetched when asked for.
pub fn offered(m: &Message, att: &Attachment) -> bool {
    local(att) || (streamable(att) && !att.url.is_empty() && !never_sent(m, att))
}

/// Video or sound sent with a streaming index (`vector_core::streamable`).
pub fn streamable(att: &Attachment) -> bool {
    let e = ext(att);
    att.stream.is_some() && (crate::video::EXTENSIONS.contains(&e.as_str()) || crate::audio::EXTENSIONS.contains(&e.as_str()))
}

/// The length a streamable clip's message gives.
pub fn stream_duration(att: &Attachment) -> Option<u64> {
    att.stream.as_deref().and_then(vector_core::streamable::parse_attachment_value).and_then(|(_, ms)| ms).filter(|ms| *ms > 0)
}

/// What a player reads: the bytes here, or the stream from the host.
fn input(ctx: &Ctx, att: &Attachment, live: Option<&std::sync::Arc<crate::backend::stream::Stream<crate::backend::stream::Web>>>) -> crate::audio::AudioInputSpec {
    if let Some(s) = live {
        return crate::audio::AudioInputSpec::Stream(s.clone());
    }
    match source(ctx, att) {
        Source::Held(h) => crate::audio::AudioInputSpec::Held(h),
        Source::File(p) => crate::audio::AudioInputSpec::File(p),
    }
}

/// Where a picture's bytes sit on this device, when they do.
pub fn local_source(att: &Attachment, media_root: &std::path::Path) -> Option<crate::media::Source> {
    if !att.downloaded && !held(att) {
        return None;
    }
    if att.resident || att.path.is_empty() {
        return vector_core::simd::hex::hex_to_bytes_32_checked(&att.id).map(crate::media::Source::Held);
    }
    let p = std::path::Path::new(&att.path);
    Some(crate::media::Source::File(if p.is_absolute() { p.to_path_buf() } else { media_root.join(p) }))
}

/// Our own file with nothing to fetch: still going up, or failed with no copy here.
fn never_sent(m: &Message, att: &Attachment) -> bool {
    m.mine && (att.url.is_empty() || (m.failed && !att.downloaded && !held(att)))
}

fn source(ctx: &Ctx, att: &Attachment) -> Source {
    source_in(&ctx.store.media_root, att)
}

fn source_in(root: &std::path::Path, att: &Attachment) -> Source {
    if att.resident || att.path.is_empty() {
        if let Some(h) = vector_core::simd::hex::hex_to_bytes_32_checked(&att.id) {
            return Source::Held(h);
        }
    }
    let p = std::path::Path::new(&att.path);
    Source::File(if p.is_absolute() {
        p.to_path_buf()
    } else {
        root.join(p)
    })
}

/// The size a picture is decoded at, in device pixels.
fn decoded_at(content_w: f32, scale: f32, att: &Attachment) -> (u32, u32) {
    let meta = att.img_meta.as_ref().filter(|i| i.width > 0 && i.height > 0);
    let (w, h) = meta.map_or((media::MAX_W, media::MAX_H), |i| within(content_w, media::fit(i.width, i.height)));
    (((w * scale).ceil() as u32).max(1), ((h * scale).ceil() as u32).max(1))
}

/// Has the pictures a chat opens on read before it does: those of its newest `messages` (newest
/// first) that fit a `tall` screen.
pub fn read_ahead(media: &mut Media, root: &std::path::Path, messages: &[Message], (content_w, tall): (f32, f32), scale: f32, live: bool) {
    /// The least a message takes.
    const ROW: f32 = 24.;
    let mut left = tall;
    for m in messages {
        for att in m.attachments.iter().filter(|a| crate::formats::picture(&ext(a)) && (a.downloaded || held(a)) && !spoiler(a)) {
            let max = decoded_at(content_w, scale, att);
            media.read_ahead(&att.id, source_in(root, att), &ext(att), max, live);
            left -= max.1 as f32 / scale;
        }
        left -= ROW;
        if left <= 0. {
            break;
        }
    }
}

/// `.dmsg-attachments`: each attachment in the state it is in.
pub fn attachments(ctx: &Ctx, m: &Message) -> Option<AnyElement> {
    if m.attachments.is_empty() {
        return None;
    }
    let mut media = ctx.media.borrow_mut();
    let mut col = div().mt(px(4.)).flex().flex_col().items_start();
    let mut prev_bottom = 0.;
    for (i, att) in m.attachments.iter().enumerate() {
        let e = ext(att);
        let unsent = never_sent(m, att);
        let mut ready = att.downloaded || held(att);
        let failed = media.failed.get(&att.id).cloned();
        // Played from its host: opened on sight when files fetch on sight, else on a tap.
        let playing = matches!(media.clips.get(&att.id), Some(media::Streaming::Ready(_)));
        let streams = !ready && !unsent && (failed.is_none() || playing) && streamable(att) && !matches!(media.clips.get(&att.id), Some(media::Streaming::Failed));
        let live = streams.then(|| media.clips.get(&att.id).and_then(|s| s.ready()).cloned()).flatten();
        if streams && !ctx.held && media.auto_download.on && !media.clips.contains_key(&att.id) {
            media.clips.insert(att.id.clone(), media::Streaming::Opening);
            media.clip_queue.push((ctx.chat.id.clone(), m.id.clone(), att.id.clone(), false));
        }
        if ready {
            media.auto_arrived(&att.id);
        }
        ready |= live.is_some();
        let auto = media.auto_download.on
            && !streams
            && !ready
            && !ctx.held
            && !unsent
            && failed.is_none()
            && att.size > 0
            && att.size <= media.auto_download.limit
            && media.want_auto(&ctx.chat.id, &m.id, &att.id);
        let downloading =
            media.transfers.contains_key(&att.id) || media.started.contains(&att.id) || auto;
        let phase = if ready {
            Phase::Ready
        } else if downloading {
            Phase::Downloading
        } else {
            Phase::Idle
        };
        // Auto-download weighs a file by its size, so one sent without it asks its server.
        if matches!(phase, Phase::Idle)
            && att.size == 0
            && !unsent
            && !ctx.held
            && (att.url.starts_with("https://") || att.url.starts_with("http://"))
            && media.sized.insert(att.id.clone())
        {
            media.size_queue.push((m.id.clone(), att.id.clone()));
        }
        let (el, bottom) = match phase {
            _ if crate::video::EXTENSIONS.contains(&e.as_str()) && veiled(&media, att) => {
                let input = (phase == Phase::Ready && !unsent).then(|| input(ctx, att, live.as_ref()));
                (video_veil(ctx, &mut media, m, att, input), 6.)
            }
            Phase::Ready if crate::audio::EXTENSIONS.contains(&e.as_str()) && !unsent => {
                let input = input(ctx, att, live.as_ref());
                media.audio.want_probe(&att.id, &input);
                if !att.name.is_empty() {
                    media.audio.want_tags(&att.id, &input);
                }
                let transcribable = media
                    .audio
                    .tags_read(&att.id)
                    .map_or(att.name.is_empty(), |music| crate::transcript::supported(att, true, music));
                let transcribable = transcribable && crate::backend::transcribe::AVAILABLE;
                if transcribable && !m.mine && m.at + 60_000 > vector_core::clock::now_ms() {
                    media.audio.want_transcript(&att.id, &input);
                }
                let duration = media.audio.duration(&att.id);
                let tags = media.audio.tags(&att.id).cloned();
                let (on_act, msg, aid) = (ctx.on_act.clone(), m.id.clone(), att.id.clone());
                (
                    crate::audio::view(
                        att,
                        media.audio.player(&att.id),
                        duration,
                        tags.as_deref(),
                        media.audio.sheets.get(&att.id),
                        media.audio.all_tracks.contains(&att.id),
                        transcribable.then_some(&media.audio.transcripts),
                        ctx.translations.get(&crate::translation::voice_key(&att.id)),
                        &media.audio.narrow,
                        // After the message's text, in the order its attachments show.
                        Some(crate::select::Key { at: m.at, msg: crate::select::msg_hash(&m.id), path: [u16::MAX, i as u16 + 1, 0, 0] }),
                        crate::audio::MIN_W,
                        ctx.overlay,
                        std::rc::Rc::new(move |a, w, cx| on_act(&msg, Act::Audio(aid.clone(), a), w, cx)),
                    ),
                    6.,
                )
            }
            Phase::Ready
                if crate::video::EXTENSIONS.contains(&e.as_str()) && !media.videos.failed(&att.id) =>
            {
                let input = input(ctx, att, live.as_ref());
                let across = if ctx.content_w > 0. { crate::video::MAX_W.min(ctx.content_w) } else { crate::video::MAX_W };
                media.videos.want_probe(&att.id, &input, (across, crate::video::MAX_H));
                match media.videos.clip(&att.id) {
                    Some(clip) => {
                        let (on_act, msg, aid) = (ctx.on_act.clone(), m.id.clone(), att.id.clone());
                        let size = clip.info.as_ref().map(|i| within(ctx.content_w, crate::video::fit(i.w, i.h)));
                        let on: crate::video::OnAct = std::rc::Rc::new(move |a, w, cx| on_act(&msg, Act::Video(aid.clone(), a), w, cx));
                        // Drawn by its own window alone: its frames live in that window's atlas.
                        let view = if media.videos.popped(&att.id) {
                            crate::kit::lit(crate::video::popped_view(&att.id, clip, size, (8., 8.), on))
                        } else {
                            let bar = crate::video::Bar { pop: crate::mediawin::supported() && !m.pending, full: clip.big };
                            crate::kit::lit(crate::video::view_with(&att.id, clip, m.pending, size, (8., 8.), on, bar))
                        };
                        let view = if m.mine && m.pending {
                            let (w, h) = size.unwrap_or((crate::video::MAX_W, crate::video::MAX_H * 0.6));
                            div().relative().child(view).child(crate::kit::lit(upload_overlay(ctx, m, media.transfers.get(&m.id), w, h))).into_any_element()
                        } else {
                            view
                        };
                        (view, 6.)
                    }
                    None => (video_card(ctx, &mut media, m, att, phase, failed.as_deref()), 6.),
                }
            }
            Phase::Ready if crate::model3d::supports(&e) => (model(ctx, &mut media, m, att), 6.),
            Phase::Ready if crate::formats::picture(&e) => {
                match picture(ctx, &mut media, m, att) {
                    Some(el) => (el, 6.),
                    None => (file_box(ctx, &media, m, att, FileState::Local, None), 6.),
                }
            }
            Phase::Ready => {
                if e == "xdc" {
                    crate::miniapp::warm_soon();
                }
                if e == "xdc" && !media.xdc.contains_key(&att.id) {
                    media.xdc.insert(att.id.clone(), None);
                    let src = match source(ctx, att) {
                        Source::Held(h) => crate::media::Source::Held(h),
                        Source::File(p) => crate::media::Source::File(p),
                    };
                    media.xdc_queue.push((att.id.clone(), src));
                }
                if e == "xdc"
                    && let Some(topic) = &att.webxdc_topic
                {
                    let live = media.xdc_live.entry(topic.clone()).or_default();
                    if !live.card_read {
                        live.card_read = true;
                        media.xdc_card_queue.push(topic.clone());
                    }
                }
                (file_box(ctx, &media, m, att, FileState::Local, None), 6.)
            }
            _ if crate::video::EXTENSIONS.contains(&e.as_str()) && !media.videos.failed(&att.id) => {
                (video_card(ctx, &mut media, m, att, phase, failed.as_deref()), 6.)
            }
            _ if crate::formats::blurred(&e)
                && let Some(el) = blur(ctx, &mut media, m, att, phase, failed.as_deref()) =>
            {
                (el, 6.)
            }
            Phase::Downloading => (
                file_box(ctx, &media, m, att, FileState::Downloading, None),
                6.,
            ),
            Phase::Idle if unsent => {
                let label = if m.failed { t::file_not_sent() } else { t::file_sending() };
                (
                    file_box(ctx, &media, m, att, FileState::Remote, Some(&label)),
                    6.,
                )
            }
            Phase::Idle => {
                let state = if failed.is_some() {
                    FileState::Failed
                } else {
                    FileState::Remote
                };
                (file_box(ctx, &media, m, att, state, None), 6.)
            }
        };
        // A file ready here or streaming carries its own Copy and Save (or Reveal), and its own right-click menu.
        let own = (matches!(phase, Phase::Ready) || (streamable(att) && !ctx.held)) && !unsent && !(m.mine && m.pending) && !veiled(&media, att);
        // A message's only file takes its buttons in the message's own toolbar instead.
        let alone = m.attachments.len() == 1;
        let pictured = own
            && (crate::audio::EXTENSIONS.contains(&e.as_str())
                || crate::video::EXTENSIONS.contains(&e.as_str())
                || crate::model3d::supports(&e)
                || crate::formats::picture(&e));
        let video = crate::video::EXTENSIONS.contains(&e.as_str());
        // A clip still on its host has no toolbar buttons: they sit on it, where the ring will.
        let fetching = media.fetching.get(&att.id).copied();
        // A card not yet playing shows the download itself.
        let ringed = fetching.filter(|_| live.is_some());
        let corner = own && fetching.is_none() && pictured && (!alone || (!local(att) && !cfg!(target_os = "android")));
        let el = if own {
            let group = SharedString::from(format!("att-{}", att.id));
            let (on_act, msg, aid) = (ctx.on_act.clone(), m.id.clone(), att.id.clone());
            div()
                .id(SharedString::from(format!("attw-{}", att.id)))
                .relative()
                .group(group.clone())
                .on_mouse_down(gpui::MouseButton::Right, move |e, w, cx| {
                    cx.stop_propagation();
                    on_act(&msg, Act::AttachmentMenu(aid.clone(), e.position), w, cx)
                })
                .child(el)
                .when(corner, |d| d.child(pill(ctx, m, att, group, video)))
                .when_some(ringed, |d, open| d.child(fetch_pill(ctx, m, att, media.transfers.get(&att.id), open, video)))
                .into_any_element()
        } else {
            el
        };
        let top: f32 = if i == 0 { 0. } else { 4f32.max(prev_bottom) };
        let cell = div().mt(px(top)).max_w_full().child(el);
        // The same file twice builds the same element ids, and only one card would take clicks.
        col = if m.attachments[..i].iter().any(|a| a.id == att.id) { col.child(cell.id(("attachment", i))) } else { col.child(cell) };
        prev_bottom = bottom;
    }
    Some(col.child(div().h(px(prev_bottom))).into_any_element())
}

/// A message's only file, ready here and shown: its Copy and Save join the message's toolbar.
pub fn sole_ready<'a>(ctx: &Ctx, m: &'a Message) -> Option<&'a Attachment> {
    let [att] = m.attachments.as_slice() else { return None };
    (local(att) && !att.url.is_empty() && !(m.mine && m.pending) && !veiled(&ctx.media.borrow(), att)).then_some(att)
}

/// The toolbar buttons for a message's only file.
pub fn toolbar_buttons(att: &Attachment) -> Vec<(&'static str, SharedString, Act)> {
    file_buttons(att)
}

/// A file's type as its copy and save rows name it: a short extension in capitals.
fn kind(att: &Attachment) -> Option<String> {
    let e = ext(att);
    (!e.is_empty() && e.len() <= 4 && e.bytes().all(|b| b.is_ascii_alphanumeric())).then(|| e.to_ascii_uppercase())
}

pub fn copy_label(att: &Attachment) -> SharedString {
    kind(att).map_or_else(t::msg_copy_file, t::msg_copy_kind)
}

/// A browser's clipboard takes pictures and text, never a file.
pub fn can_copy(att: &Attachment) -> bool {
    !cfg!(target_family = "wasm") || matches!(ext(att).to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp" | "jxl" | "avif" | "heic" | "heif" | "bmp")
}

pub fn save_label(att: &Attachment) -> SharedString {
    kind(att).map_or_else(t::msg_save_file, t::msg_save_kind)
}

/// An attachment's own Copy and Save (or Reveal, for a file already on disk), as the message
/// toolbar draws its buttons.
fn file_buttons(att: &Attachment) -> Vec<(&'static str, SharedString, Act)> {
    let copy = can_copy(att).then(|| ("icons/copy.svg", copy_label(att), Act::CopyFile(att.id.clone())));
    copy.into_iter()
        .chain([if att.resident || !local(att) {
            ("icons/download.svg", save_label(att), Act::RevealFile(att.id.clone()))
        } else {
            ("icons/file-search.svg", t::msg_reveal(), Act::RevealFile(att.id.clone()))
        }])
        .collect()
}

fn file_button(ctx: &Ctx, m: &Message, att: &Attachment, i: usize, (icon, label, a): (&'static str, SharedString, Act)) -> impl IntoElement {
    div()
        .id(SharedString::from(format!("attb-{}-{i}", att.id)))
        .tip(label)
        .size(px(26.))
        .rounded(px(4.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(white_a(0.08)))
        .on_click(act(ctx, m, a))
        .child(svg().path(icon).size(px(20.)).text_color(white_a(0.7)))
}

/// The corner bar over an attachment. A video's is at the left: its captions buttons take the right.
fn corner_bar(att: &Attachment, left: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(SharedString::from(format!("attp-{}", att.id)))
        .absolute()
        .top(px(6.))
        .map(|d| if left { d.left(px(6.)) } else { d.right(px(6.)) })
        .flex()
        .gap(px(2.))
        .p(px(4.))
        .rounded(px(8.))
        .border_1()
        .border_color(white_a(0.08))
        .bg(c(0x1a1a1a))
        // The message's own toolbar stays as it is while the pointer is on these.
        .on_mouse_move(|_, _, cx| cx.stop_propagation())
}

/// The buttons over a picture, video, model or player, shown while the pointer is on it.
fn pill(ctx: &Ctx, m: &Message, att: &Attachment, group: SharedString, left: bool) -> AnyElement {
    let mut bar = corner_bar(att, left).opacity(0.).group_hover(group, |s| s.opacity(1.));
    for (i, b) in file_buttons(att).into_iter().enumerate() {
        bar = bar.child(file_button(ctx, m, att, i, b));
    }
    bar.into_any_element()
}

/// Where the buttons were while a Copy or Save fetches: the ring, and its progress on request.
fn fetch_pill(ctx: &Ctx, m: &Message, att: &Attachment, t: Option<&Transfer>, open: bool, left: bool) -> AnyElement {
    let pct = t.and_then(|t| t.pct);
    let label: SharedString = pct.map_or_else(t::settings_update_downloading, |p| format!("{}%", p.clamp(0., 100.) as u32).into()); // i18n-exempt: number
    let over = open.then(|| {
        let shut = {
            let (on_act, msg, aid) = (ctx.on_act.clone(), m.id.clone(), att.id.clone());
            move |_: &gpui::MouseDownEvent, w: &mut gpui::Window, cx: &mut gpui::App| on_act(&msg, Act::FetchInfo(aid.clone(), false), w, cx)
        };
        let tip = div()
            .id(SharedString::from(format!("fetch-tip-{}", att.id)))
            .occlude()
            .flex()
            .items_center()
            .gap(px(8.))
            .pl(px(10.))
            .pr(px(4.))
            .py(px(4.))
            .rounded(px(8.))
            .border_1()
            .border_color(white_a(0.08))
            .bg(c(0x1a1a1a))
            .whitespace_nowrap()
            .text_size(px(12.))
            .line_height(px(18.))
            .text_color(white_a(0.92))
            .on_mouse_down_out(shut)
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(div().min_w(px(32.)).font_features(crate::kit::tabular()).child(label.clone()))
            .child(
                div()
                    .id(SharedString::from(format!("fetch-cancel-{}", att.id)))
                    .px(px(8.))
                    .py(px(2.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .text_color(c(DANGER))
                    .hover(|s| s.bg(white_a(0.08)))
                    .on_click(act(ctx, m, Act::CancelDownload(att.id.clone())))
                    .child(t::dialog_cancel()),
            );
        // Above the ring, or wherever the window has room.
        div().absolute().top(px(-4.)).map(|d| if left { d.left_0() } else { d.right_0() }).child(gpui::deferred(
            gpui::anchored()
                .position_mode(gpui::AnchoredPositionMode::Local)
                .anchor(if left != gpui::layout_rtl() { gpui::Anchor::BottomLeft } else { gpui::Anchor::BottomRight })
                .snap_to_window_with_margin(px(8.))
                .child(tip),
        ))
    });
    corner_bar(att, left)
        .child(
            div()
                .id(SharedString::from(format!("fetch-{}", att.id)))
                .aria_label(label.clone())
                .size(px(26.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .cursor_pointer()
                .hover(|s| s.bg(white_a(0.08)))
                .on_click(act(ctx, m, Act::FetchInfo(att.id.clone(), true)))
                .child(ring(20., pct)),
        )
        .children(over)
        .into_any_element()
}

/// `ModelAttachment.svelte`: the stage, and the file's box only when the stage can't stand
/// in for it: while it uploads, or when the model won't open here.
fn model(ctx: &Ctx, media: &mut Media, m: &Message, att: &Attachment) -> AnyElement {
    let (on_act, msg, aid) = (ctx.on_act.clone(), m.id.clone(), att.id.clone());
    let on: crate::model3d::stage::OnAct = std::rc::Rc::new(move |a, w, cx| on_act(&msg, Act::Model(aid.clone(), a), w, cx));
    let src = source(ctx, att);
    let ext = ext(att);
    let facts = crate::model3d::stage::Facts { att: &att.id, size: att.size, ext: &ext, room: ctx.content_w };
    let stage = crate::model3d::stage::stage(
        &mut media.models,
        &facts,
        move || match src {
            Source::Held(h) => vector_core::media::open(&h).map(crate::model3d::Src::Held),
            Source::File(p) => Some(crate::model3d::Src::File(p)),
        },
        on,
    ).map(crate::kit::lit);
    let failed = media.models.get(&att.id).is_some_and(|v| matches!(v.phase, crate::model3d::view::Phase::Failed(_)));
    let show_file = stage.is_none() || (m.mine && m.pending) || failed;
    div()
        .w(px(320.))
        .max_w_full()
        .flex()
        .flex_col()
        .gap(px(6.))
        .children(stage)
        .when(show_file, |d| d.child(file_box(ctx, media, m, att, FileState::Local, None)))
        .into_any_element()
}

/// `.file-ext-badge` (`attachFileExtBadge`): the file type in a picture's corner, left off
/// one too small to carry it without covering more than a quarter of it.
pub fn ext_badge(ext: &str, w: f32, h: f32) -> Option<AnyElement> {
    let ext = ext.trim().to_uppercase();
    let (bw, bh) = (12. + 6.5 * ext.chars().count() as f32, 14.);
    (!ext.is_empty() && bw <= w * 0.25 && bh <= h * 0.25).then(|| {
        crate::kit::lit(div()
            .absolute()
            .bottom(px(8.))
            .right(px(1.))
            .px(px(6.))
            .rounded(px(14.))
            .bg(ca(0, 0, 0, 0.25))
            .text_color(c(0xffffff))
            .text_size(px(10.))
            .line_height(px(14.))
            .child(ext))
    
    })
}

/// A fitted size scaled down, aspect kept, to the row it sits in.
fn within(content_w: f32, (w, h): (f32, f32)) -> (f32, f32) {
    if content_w > 0. && w > content_w {
        (content_w, h * content_w / w)
    } else {
        (w, h)
    }
}

/// A video with no player yet, in the player's place and size: the sender's first frame
/// blurred when the message carries one, and what it is waiting on.
fn video_card(ctx: &Ctx, media: &mut Media, m: &Message, att: &Attachment, phase: Phase, failed: Option<&str>) -> AnyElement {
    let meta = att.img_meta.as_ref().filter(|i| i.width > 0 && i.height > 0);
    let (w, h) = within(ctx.content_w, meta.map_or((crate::video::MAX_W, (crate::video::MAX_W * 9. / 16.).round()), |i| crate::video::fit(i.width, i.height)));
    let blur = meta.and_then(|i| media.thumb(&i.thumbhash));
    let uploading = m.mine && m.pending;
    let unsent = never_sent(m, att);
    let opening = matches!(media.clips.get(&att.id), Some(media::Streaming::Opening | media::Streaming::Ready(_)));
    let plays = !att.downloaded && streamable(att) && failed.is_none() && !matches!(media.clips.get(&att.id), Some(media::Streaming::Failed));
    let downloading = phase == Phase::Downloading;
    // Waiting on a tap: the whole card takes it.
    let idle = phase == Phase::Idle && !unsent && !opening && !ctx.held;

    let disc = |d: f32| div().size(px(d)).flex_shrink_0().rounded(px(d / 2.)).bg(gpui::black().opacity(0.45)).flex().items_center().justify_center();
    let center = if uploading {
        None
    } else if phase == Phase::Ready || (opening && !downloading) {
        Some(disc(52.).child(spinner(36., 3., 1., 0.25, white_a(0.2), gpui::white())).into_any_element())
    } else if downloading {
        let pct = media.transfers.get(&att.id).and_then(|t| t.pct);
        Some(
            disc(52.)
                .id(SharedString::from(format!("vcancel-{}", att.id)))
                .relative()
                .cursor_pointer()
                .aria_label(t::settings_voice_cancel_download())
                .on_click(act(ctx, m, Act::CancelDownload(att.id.clone())))
                .child(ring(40., pct))
                .child(div().absolute().inset_0().flex().items_center().justify_center().child(svg().path("icons/x.svg").size(px(16.)).text_color(gpui::white())))
                .into_any_element(),
        )
    } else if ctx.held {
        Some(held_box(w, h))
    } else if unsent {
        None
    } else if plays {
        Some(disc(52.).child(svg().path("icons/play.svg").size(px(22.)).text_color(gpui::white())).into_any_element())
    } else {
        Some(download_box(ctx, m, att, w, h, failed, media.resume_progress(&att.id, att.size)))
    };

    // The download box already says the size, and the upload ring has its own note.
    let note = if uploading {
        None
    } else if unsent {
        Some(if m.failed { t::file_not_sent() } else { t::file_sending() }.to_string())
    } else {
        let size = (att.size > 0 && !(idle && !plays)).then(|| media::format_bytes(att.size));
        let progress = downloading.then(|| media.transfers.get(&att.id).map(|t| t.note()).unwrap_or_default()).filter(|n| !n.is_empty());
        let parts: Vec<String> = [stream_duration(att).map(crate::audio::format_time), size, progress].into_iter().flatten().collect();
        (!parts.is_empty()).then(|| parts.join(" · ")) // i18n-exempt: separator
    };

    let card = div()
        .id(SharedString::from(format!("vcard-{}", att.id)))
        .relative()
        .w(px(w))
        .h(px(h))
        .rounded(px(8.))
        .overflow_hidden()
        .bg(gpui::black())
        .when(idle && plays, |d| d.cursor_pointer().aria_label(t::audio_play()).on_click(act(ctx, m, Act::Download(att.id.clone()))))
        .children(blur.map(|b| img(b).absolute().inset_0().size_full().object_fit(gpui::ObjectFit::Fill).rounded(px(8.)).opacity(0.75)))
        .child(div().absolute().inset_0().flex().items_center().justify_center().children(center))
        .when_some(note.filter(|_| w >= 120. && h >= 90.), |d, note| {
            d.child(
                div()
                    .absolute()
                    .left(px(8.))
                    .bottom(px(8.))
                    .max_w(px(w - 16.))
                    .px(px(7.))
                    .py(px(2.))
                    .rounded(px(9.))
                    .bg(gpui::black().opacity(0.55))
                    .text_size(px(12.))
                    .line_height(px(15.))
                    .text_color(white_a(0.92))
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .font_features(crate::kit::tabular())
                    .child(note),
            )
        })
        .when(uploading, |d| d.child(crate::kit::lit(upload_overlay(ctx, m, media.transfers.get(&m.id), w, h))));
    crate::kit::lit(card)
}

fn act(
    ctx: &Ctx,
    m: &Message,
    a: Act,
) -> impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static {
    let (on_act, id) = (ctx.on_act.clone(), m.id.clone());
    move |_, w, cx| {
        cx.stop_propagation();
        on_act(&id, a.clone(), w, cx)
    }
}

/// How strong a picture's blur shows while the picture is on its way.
const LOADING_BLUR: f32 = 0.7;

/// `ImageAttachment`: the picture at its fitted size, or its blur under a Spoiler veil.
fn picture(ctx: &Ctx, media: &mut Media, m: &Message, att: &Attachment) -> Option<AnyElement> {
    let meta = att
        .img_meta
        .as_ref()
        .filter(|i| i.width > 0 && i.height > 0);
    if veiled(media, att) {
        let (w, h) = within(ctx.content_w, meta.map_or((crate::video::MAX_W, (crate::video::MAX_W * 9. / 16.).round()), blur_size));
        let thumb = meta.and_then(|i| media.thumb(&i.thumbhash));
        return Some(veil(ctx, media, m, att, thumb, w, h));
    }
    let want = decoded_at(ctx.content_w, ctx.scale, att);
    let pending = m.mine && m.pending;
    match media.image(&att.id, source(ctx, att), &ext(att), want) {
        Slot::Ready { image, w, h } => {
            let (fw, fh) = within(ctx.content_w, media::fit(w, h));
            let (hash, path) = match source(ctx, att) {
                Source::Held(h) => (Some(h), None),
                Source::File(p) => (None, Some(p)),
            };
            let open = crate::viewer::Open {
                image: image.clone(),
                w,
                h,
                full: Some(crate::viewer::Full {
                    hash,
                    path,
                    ext: ext(att),
                    url: None,
                }),
            };
            Some(
                crate::nativemenu::picture(div(), &image)
                    .id(SharedString::from(format!("pic-{}", att.id)))
                    .relative()
                    .when(!pending && !ctx.overlay, |d| {
                        d.cursor_pointer().on_click(act(ctx, m, Act::View(open)))
                    })
                    .child(match media.live_of(&att.id) {
                        // A stream's frames swap in the presented frame, without redrawing the row.
                        Some(live) => gpui::canvas(
                            |_, _, _| {},
                            move |b, _, window, _| {
                                let _ = window.paint_live_image(b, gpui::Corners::all(px(8.)), live);
                            },
                        )
                        .w(px(fw))
                        .h(px(fh))
                        .into_any_element(),
                        None => img(image)
                            .w(px(fw))
                            .h(px(fh))
                            .rounded(px(8.))
                            .when(pending, |i| i.opacity(0.25))
                            .into_any_element(),
                    })
                    .when(pending, |d| d.child(crate::kit::lit(upload_overlay(ctx, m, media.transfers.get(&m.id), fw, fh))))
                    .when(!pending && media.image_types, |d| d.children(ext_badge(&ext(att), fw, fh)))
                    .into_any_element(),
            )
        }
        // Holds the size it will draw, so the row doesn't grow under the reader, and keeps the
        // blur its download showed.
        Slot::Loading => Some(match meta {
            Some(i) => {
                let (w, h) = within(ctx.content_w, media::fit(i.width, i.height));
                let blur = media.thumb(&i.thumbhash).map(|t| img(t).size_full().object_fit(gpui::ObjectFit::Fill).rounded(px(8.)).opacity(LOADING_BLUR));
                div().w(px(w)).h(px(h)).children(blur).into_any_element()
            }
            None => div().into_any_element(),
        }),
        Slot::Failed => None,
    }
}

/// A spoiler until it is tapped: its blur, where there is one, under the label.
fn veil(ctx: &Ctx, media: &Media, m: &Message, att: &Attachment, thumb: Option<Arc<RenderImage>>, w: f32, h: f32) -> AnyElement {
    let uploading = m.mine && m.pending;
    let label = div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(4.))
        .child(svg().path("icons/eye-off.svg").size(px(22.)).text_color(c(0xffffff)))
        .child(div().text_size(px(13.)).line_height(px(18.2)).font_weight(FontWeight::MEDIUM).text_color(c(0xffffff)).child(t::file_spoiler()));
    div()
        .id(SharedString::from(format!("veil-{}", att.id)))
        .relative()
        .w(px(w))
        .h(px(h))
        .rounded(px(8.))
        .when(thumb.is_none(), |d| d.bg(c(BOX_BG)))
        .cursor_pointer()
        .on_click(act(ctx, m, Act::RevealMedia(att.id.clone())))
        .children(thumb.map(|t| crate::kit::lit(img(t).size_full().object_fit(gpui::ObjectFit::Fill).rounded(px(8.)))))
        // The upload ring takes the label's place until the send is done.
        .map(|d| if uploading { d.child(crate::kit::lit(upload_overlay(ctx, m, media.transfers.get(&m.id), w, h))) } else { d.child(label) })
        .into_any_element()
}

/// A spoiler video's veil, in the player's place and size. The blur is the sender's, else one
/// made from the first frame once the file can be read (`input`).
fn video_veil(ctx: &Ctx, media: &mut Media, m: &Message, att: &Attachment, input: Option<crate::audio::AudioInputSpec>) -> AnyElement {
    let sent = att.img_meta.as_ref().filter(|i| i.width > 0 && i.height > 0);
    let mut first = sent.filter(|i| !i.thumbhash.is_empty()).or_else(|| media.first_frames.get(&att.id)).cloned();
    if first.is_none()
        && let Some(input) = input
    {
        media.videos.want_probe(&att.id, &input, (crate::video::MAX_W, crate::video::MAX_H));
        first = media.videos.clip(&att.id).and_then(|c| c.info.as_ref()).and_then(crate::video::preview_of);
        if let Some(found) = &first {
            media.first_frames.insert(att.id.clone(), found.clone());
        }
    }
    let size = first.as_ref().or(sent).map(|i| (i.width, i.height));
    let (w, h) = within(ctx.content_w, size.map_or((crate::video::MAX_W, (crate::video::MAX_W * 9. / 16.).round()), |(w, h)| crate::video::fit(w, h)));
    let thumb = first.and_then(|i| media.thumb(&i.thumbhash));
    veil(ctx, media, m, att, thumb, w, h)
}

/// A blur's box: the fitted width, rounded as the `width` attribute rounds it.
fn blur_size(meta: &vector_core::types::ImageMetadata) -> (f32, f32) {
    let (w, _) = media::fit(meta.width, meta.height);
    let w = w.round();
    (
        w,
        (w * meta.height as f32 / meta.width as f32).min(media::MAX_H),
    )
}

/// `ThumbhashAttachment`: the blur at the size the picture will take, under its download
/// ring or a Download box. None when there is no blur, so the caller shows a file box.
fn blur(
    ctx: &Ctx,
    media: &mut Media,
    m: &Message,
    att: &Attachment,
    phase: Phase,
    failed: Option<&str>,
) -> Option<AnyElement> {
    let meta = att
        .img_meta
        .as_ref()
        .filter(|i| i.width > 0 && i.height > 0)?;
    let (w, h) = within(ctx.content_w, blur_size(meta));
    let thumb = media.thumb(&meta.thumbhash)?;
    let downloading = phase == Phase::Downloading;
    let running = media.transfers.contains_key(&att.id);
    let opacity = if downloading {
        if running { LOADING_BLUR } else { 0.8 }
    } else {
        0.6
    };
    let overlay = if downloading {
        let t = media.transfers.get(&att.id).cloned().unwrap_or_default();
        let size = 48f32.min(w.min(h) * 0.7);
        let note = t.note();
        let mut o = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .child(ring(size, t.pct));
        if h >= 118. && w >= 120. && !note.is_empty() {
            o = o.child(
                div()
                    .absolute()
                    .top(px(size + 7.))
                    .w(px(200.))
                    .flex()
                    .justify_center()
                    .text_size(px(11.))
                    .line_height(px(11.))
                    .text_color(white_a(0.82))
                    .whitespace_nowrap()
                    .font_features(crate::kit::tabular())
                    .child(note),
            );
        }
        o.into_any_element()
    } else if ctx.held {
        held_box(w, h)
    } else if never_sent(m, att) {
        let label = if m.failed { t::file_not_sent() } else { t::file_sending() };
        div().px(px(9.)).py(px(3.)).rounded(px(10.)).bg(gpui::black().opacity(0.55)).text_size(px(12.)).line_height(px(15.)).text_color(white_a(0.92)).child(label).into_any_element()
    } else {
        download_box(ctx, m, att, w, h, failed, media.resume_progress(&att.id, att.size))
    };
    Some(
        div()
            .relative()
            .w(px(w))
            .h(px(h))
            .child(img(thumb).size_full().object_fit(gpui::ObjectFit::Fill).rounded(px(8.)).opacity(opacity))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(crate::kit::lit(overlay)),
            )
            .into_any_element(),
    )
}

/// `.thumb-held`: a request's media waits for the chat to be accepted.
fn held_box(w: f32, h: f32) -> AnyElement {
    let compact = w < 150. || h < 40.;
    div()
        .id("thumb-held")
        .max_w(px(w * 0.94))
        .flex()
        .items_center()
        .gap(px(8.))
        .when(compact, |d| d.p(px(7.)).tip(t::file_accept_to_view()))
        .when(!compact, |d| d.pl(px(10.)).pr(px(14.)).py(px(7.)))
        .border_1()
        .border_color(c(0x363636))
        .rounded(px(10.))
        .bg(ca(12, 12, 12, 0.82))
        .text_size(px(13.))
        .line_height(px(18.))
        .text_color(white_a(0.92))
        .whitespace_nowrap()
        .child(svg().path("icons/shield-alert.svg").size(px(18.)).flex_shrink_0().text_color(c(PRIMARY)))
        .when(!compact, |d| d.child(div().min_w_0().truncate().child(t::file_accept_to_view())))
        .into_any_element()
}

/// `.thumb-download`: the icon tile and two lines, or the tile alone on a small blur.
fn download_box(
    ctx: &Ctx,
    m: &Message,
    att: &Attachment,
    w: f32,
    h: f32,
    failed: Option<&str>,
    paused: Option<String>,
) -> AnyElement {
    // Every server the message names says the file is gone: nothing on this side is at fault.
    let gone = failed == Some(crate::backend::attachments::GONE_EVERYWHERE);
    // A failure says why even where the row won't fit: the words go under the icon.
    let stacked = failed.is_some() && (w < 205. || h < 76.) && w >= 120. && h >= 140.;
    let compact = (w < 205. || h < 76.) && !stacked;
    let color = if failed.is_some() {
        c(DANGER)
    } else {
        c(PRIMARY)
    };
    let icon = if gone {
        "icons/file-minus.svg"
    } else if failed.is_some() {
        "icons/refresh.svg"
    } else {
        "icons/download.svg"
    };
    let tile_size = if compact { 40. } else { 44. };
    let tile = div()
        .size(px(tile_size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(if failed.is_some() {
            c(DANGER).opacity(0.45)
        } else {
            c(BOX_LINE_HOVER)
        })
        .rounded(px(10.))
        .child(
            svg()
                .path(icon)
                .size(px(tile_size * 0.64))
                .text_color(color),
        );
    let title = match failed {
        Some(_) if gone => t::file_unavailable().to_string(),
        Some(_) => t::file_download_failed().to_string(),
        None if paused.is_some() => t::file_resume_download().to_string(),
        None if att.extension.trim().is_empty() => t::file_download().to_string(),
        None => t::file_download_type(att.extension.trim().to_uppercase()).to_string(),
    };
    let sub = match failed {
        Some(_) if gone => t::file_gone().to_string(),
        Some(e) if !e.is_empty() => failure(e),
        Some(_) => t::file_tap_retry().to_string(),
        None if paused.is_some() => t::file_resume_done(paused.unwrap_or_default()).to_string(),
        None if att.size > 0 => media::format_bytes(att.size),
        None => t::file_unknown_size().to_string(),
    };
    let base = div()
        .id(SharedString::from(format!("dl-{}", att.id)))
        .cursor_pointer()
        .on_click(act(ctx, m, Act::Download(att.id.clone())));
    if compact {
        return base
            .tip(format!("{title} · {sub}")) // i18n-exempt: separator
            .child(
                tile.bg(ca(12, 12, 12, 0.82))
                    .hover(|s| s.bg(ca(24, 24, 24, 0.88)).border_color(c(0x4a4a4a))),
            )
            .into_any_element();
    }
    base.max_w(px(w * 0.94))
        .flex()
        .items_center()
        .gap(px(12.))
        .p(px(10.))
        .border_1()
        .border_color(c(BOX_LINE_HOVER))
        .rounded(px(12.))
        .bg(ca(12, 12, 12, 0.82))
        .hover(|s| s.bg(ca(24, 24, 24, 0.88)).border_color(c(0x4a4a4a)))
        .when(stacked, |d| d.flex_col().gap(px(8.)))
        .child(tile)
        .child(
            div()
                .min_w_0()
                .when(!stacked, |d| d.pr(px(4.)))
                .when(stacked, |d| d.items_center().text_center())
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(14.))
                        .line_height(px(17.5))
                        .text_color(white_a(0.92))
                        .when(!stacked, |d| d.whitespace_nowrap().overflow_hidden().text_ellipsis())
                        .child(title),
                )
                .child(
                    div()
                        .mt(px(2.))
                        .text_size(px(12.))
                        .line_height(px(15.))
                        .text_color(white_a(0.34))
                        .when(!stacked, |d| d.whitespace_nowrap().overflow_hidden().text_ellipsis())
                        .child(sub),
                ),
        )
        .into_any_element()
}

/// `UploadOverlay`: over a picture or video still uploading, the ring, a line under it whenever
/// the ring can't speak for itself (on media with room for one), and the cancel, shown on hover
/// until the last byte has left.
fn upload_overlay(ctx: &Ctx, m: &Message, t: Option<&Transfer>, w: f32, h: f32) -> AnyElement {
    const RING: f32 = 48.;
    let note = t.map(Transfer::upload_note).filter(|n| !n.is_empty() && w >= 120. && h >= 118.);
    let stats = t.filter(|t| !t.publishing()).and_then(|t| t.rate.stats(web_time::Instant::now()));
    let stats = stats.filter(|_| note.is_none() && w >= 120. && h >= 118.);
    let shown = stats_shown(&m.id, stats.is_some());
    let group = SharedString::from(format!("upload-{}", m.id));
    div()
        .absolute()
        .top_0()
        .left_0()
        .w(px(w))
        .h(px(h))
        .group(group.clone())
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .relative()
                .size(px(RING))
                .child(upload_ring(RING, t.map(Transfer::drawn)))
                // `.media-progress-note`: hung under the ring, so the ring never moves for it.
                .children(note.map(|n| {
                    div()
                        .absolute()
                        .top(px(RING + 7.))
                        .left(px(RING / 2. - 120.))
                        .w(px(240.))
                        .flex()
                        .justify_center()
                        .whitespace_nowrap()
                        .text_size(px(11.))
                        .line_height(px(13.))
                        .text_color(white_a(0.82))
                        .child(n)
                }))
                .children(stats.map(|s| upload_pill(&s, w >= 200. && h >= 150., RING, shown))),
        )
        .when(!t.is_some_and(Transfer::publishing), |d| {
            // `.upload-cancel-btn`: fills the ring's hole.
            d.child(
                div().absolute().inset_0().flex().items_center().justify_center().child(
                    div()
                        .id(SharedString::from(format!("upload-cancel-{}", m.id)))
                        .size(px(40.))
                        .rounded_full()
                        .bg(gpui::black().opacity(0.6))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(16.))
                        .text_color(c(0xffffff))
                        .cursor_pointer()
                        .opacity(0.)
                        .group_hover(group, |s| s.opacity(1.))
                        .on_click(act(ctx, m, Act::CancelUpload(m.id.clone())))
                        .child("\u{2715}"),
                ),
            )
        })
        .into_any_element()
}

/// How far an upload's speed and time left have faded in.
fn stats_shown(id: &str, on: bool) -> f32 {
    crate::kit::ease(format!("upload-stats-{id}").into(), f32::from(u8::from(on)), 0.35, crate::kit::css_ease())
}

/// What a slow upload says under its ring: the time left, and with room the speed and how far.
fn upload_pill(s: &crate::uprate::Stats, roomy: bool, ring: f32, shown: f32) -> gpui::Div {
    let detail = roomy.then(|| [s.speed(), Some(s.amount())].into_iter().flatten().collect::<Vec<_>>().join("  ·  ")); // i18n-exempt: separator
    div()
        .absolute()
        .top(px(ring + 10. - 4. * (1. - shown)))
        .left(px(ring / 2. - 120.))
        .w(px(240.))
        .flex()
        .justify_center()
        .opacity(shown)
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .px(px(11.))
                .py(px(if roomy { 5. } else { 3. }))
                .rounded(px(10.))
                .bg(gpui::black().opacity(0.62))
                .whitespace_nowrap()
                .font_features(crate::kit::tabular())
                .child(div().text_size(px(12.)).line_height(px(15.)).text_color(white_a(0.94)).child(s.time_left()))
                .children(detail.map(|d| div().text_size(px(11.)).line_height(px(14.)).text_color(white_a(0.7)).child(d))),
        )
}

/// `.miniapp-downloading-spinner`: a 4px ring filled to `pct` from the top, turning once
/// every two seconds.
pub fn ring(size: f32, pct: Option<f32>) -> AnyElement {
    spinner(
        size,
        3.5,
        2.,
        pct.unwrap_or(5.).clamp(0., 100.) / 100.,
        white_a(0.2),
        c(PRIMARY),
    )
}

/// [`ring`] at rest: it moves only when `pct` does.
pub fn still_ring(size: f32, pct: u8) -> AnyElement {
    let fill = f32::from(pct).clamp(0., 100.) / 100. * TAU;
    gpui::canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            for (to, color) in [(TAU, white_a(0.2)), (fill, c(PRIMARY))] {
                if to > 0. && let Some(path) = ring_arc(b, 2., 0., to) {
                    window.paint_path(path, color);
                }
            }
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

/// The ring of an upload: it follows the glide, and keeps a short arc to turn before any byte.
fn upload_ring(size: f32, glide: Option<Glide>) -> AnyElement {
    let fill = move || glide.map_or(0., |g| g.at(web_time::Instant::now())).clamp(5., 100.) / 100.;
    spinner_with(size, 3.5, 2., fill, white_a(0.2), c(PRIMARY))
}

/// A turning ring: `fill` of it in the accent over a `track`, one turn every `period` seconds.
pub fn spinner(
    size: f32,
    thickness: f32,
    period: f32,
    fill: f32,
    track: gpui::Hsla,
    color: gpui::Hsla,
) -> AnyElement {
    spinner_with(size, thickness, period, move || fill, track, color)
}

/// The part of a ring filling `bounds` between two angles, clockwise from the top. Its triangles
/// reach past every edge by `REACH`, for [`gpui::Path::feathered`] to fade them.
fn ring_arc(bounds: Bounds<Pixels>, thickness: f32, from: f32, to: f32) -> Option<gpui::Path<Pixels>> {
    const REACH: f32 = 0.6;
    /// How far a straight step may cut inside the curve, in points.
    const FLAT: f32 = 0.05;
    let center = bounds.center();
    let half = thickness / 2.;
    let r = f32::from(bounds.size.width.min(bounds.size.height)) / 2. - half;
    let sweep = (to - from).min(TAU);
    if sweep <= 0. || r <= half {
        return None;
    }
    let at = |angle: f32, off: f32| {
        let r = r + off;
        point(center.x + px(r * angle.sin()), center.y - px(r * angle.cos()))
    };
    // How far outside: across the band, `s² - 1` of the offset in half bands; towards an end, the
    // distance itself, with a trace of `s` as the shader takes a level one for a solid inside.
    let across = |off: f32| point(off / half, 1.);
    let along = |d: f32| point(d * 0.01, -d);
    let mut path = gpui::Path::new(at(from, half)).feathered();
    let edge = half + REACH;
    let (outer, inner) = (across(edge), across(-edge));

    // Each end is mitred: up to its bisectors the ring's sides are nearer than the end is.
    let whole = sweep >= TAU - 1e-3;
    let inset = if whole { 0. } else { half.min(sweep * r / 2.) };
    let tip = half - inset;
    for (end, out) in [(from, -1.), (to, 1.)].into_iter().filter(|_| !whole) {
        let (past, inside) = (end + out * REACH / r, end - out * inset / r);
        let (a, b) = ((past, edge), (past, -edge));
        let (c, d) = ((inside, tip), (inside, -tip));
        let p = |(angle, off): (f32, f32)| at(angle, off);
        path.push_triangle((p(a), p(b), p(c)), (along(REACH), along(REACH), along(-inset)));
        if tip > 0. {
            path.push_triangle((p(b), p(c), p(d)), (along(REACH), along(-inset), along(-inset)));
        }
        path.push_triangle((p(a), at(inside, edge), p(c)), (outer, outer, across(tip)));
        path.push_triangle((p(b), at(inside, -edge), p(d)), (inner, inner, across(-tip)));
    }

    let (start, span) = (from + inset / r, sweep - 2. * inset / r);
    if span > 1e-4 {
        let step = 2. * (1. - FLAT / (r + half)).acos();
        let steps = (span / step).ceil().max(1.) as usize;
        let angle = |k: usize| start + span * k as f32 / steps as f32;
        for k in 0..steps {
            let (a, b) = (angle(k), angle(k + 1));
            path.push_triangle((at(a, edge), at(b, edge), at(a, -edge)), (outer, outer, inner));
            path.push_triangle((at(b, edge), at(b, -edge), at(a, -edge)), (outer, inner, inner));
        }
    }
    Some(path)
}

/// [`spinner`] with its fill read at each frame.
pub(crate) fn spinner_with(
    size: f32,
    thickness: f32,
    period: f32,
    fill: impl Fn() -> f32 + 'static,
    track: gpui::Hsla,
    color: gpui::Hsla,
) -> AnyElement {
    let fill = std::rc::Rc::new(fill);
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, _, window, _| {
            let turn = move || (EPOCH.elapsed().as_secs_f32() / period).fract() * TAU;
            let read = fill.clone();
            window.paint_live_path(bounds, track, move |bounds| {
                let (turn, fill) = (turn(), read());
                (fill < 1.).then(|| ring_arc(bounds, thickness, turn + fill * TAU, turn + TAU)).flatten()
            });
            window.paint_live_path(bounds, color, move |bounds| {
                let (turn, fill) = (turn(), fill());
                (fill > 0.).then(|| ring_arc(bounds, thickness, turn, turn + fill * TAU)).flatten()
            });
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

#[derive(Clone, Copy, PartialEq)]
enum FileState {
    Local,
    Downloading,
    Remote,
    Failed,
}

/// `FileBox`: icon, name and what the file is doing; the box is the action.
/// A Mini App shared as a link: nothing fetched until asked, then the attachment's own card.
#[derive(Clone)]
pub enum XdcUrl {
    Probing,
    Absent,
    Fetching,
    Failed(String),
    Ready(crate::backend::xdcurl::Resolved),
}

pub fn xdc_url_key(msg: &str, url: &str) -> String {
    format!("{msg}|{url}")
}

/// The card for a message's `.xdc` link, in the shape of an uploaded Mini App's.
pub fn xdc_url_card(ctx: &Ctx, m: &Message) -> Option<AnyElement> {
    if m.pending || m.failed || ctx.held || !m.attachments.is_empty() {
        return None;
    }
    let url = crate::backend::xdcurl::find(&m.content)?.to_string();
    crate::miniapp::warm_soon();
    let key = xdc_url_key(&m.id, &url);
    let mut media = ctx.media.borrow_mut();
    let state = match media.xdc_urls.get(&key) {
        Some(s) => s.clone(),
        None => {
            media.xdc_urls.insert(key.clone(), XdcUrl::Probing);
            media.xdc_url_queue.push((m.id.clone(), url.clone()));
            XdcUrl::Probing
        }
    };
    let mut att = Attachment { extension: "xdc".into(), name: crate::backend::xdcurl::file_name(&url), id: url.clone(), ..Default::default() };
    let tap = |a: Act| Some(a);
    let host = crate::backend::xdcurl::host(&url);
    let el = match state {
        XdcUrl::Ready(r) => {
            att.id = format!("xdcurl:{key}");
            att.name = r.name.clone();
            att.webxdc_topic = Some(r.topic.clone());
            att.downloaded = true;
            if !media.xdc.contains_key(&att.id) {
                media.xdc.insert(att.id.clone(), None);
                media.xdc_queue.push((att.id.clone(), crate::media::Source::File(r.path.clone())));
            }
            file_box_on(ctx, &media, m, &att, FileState::Local, None, tap(Act::OpenXdcUrl(url)))
        }
        XdcUrl::Fetching => file_box_on(ctx, &media, m, &att, FileState::Downloading, None, None),
        XdcUrl::Failed(e) => {
            let label = t::file_failed_retry(failure(&e)).to_string();
            file_box_on(ctx, &media, m, &att, FileState::Failed, Some(&label), tap(Act::XdcUrl(url)))
        }
        XdcUrl::Probing | XdcUrl::Absent => {
            let label = t::file_tap_to_load(&*host).to_string();
            file_box_on(ctx, &media, m, &att, FileState::Remote, Some(&label), tap(Act::XdcUrl(url)))
        }
    };
    // The trailing whitespace after Tauri's card wrapper lays a 6px line under it.
    Some(div().pb(px(6.)).flex().flex_col().items_start().child(el).into_any_element())
}

fn file_box(
    ctx: &Ctx,
    media: &Media,
    m: &Message,
    att: &Attachment,
    state: FileState,
    label: Option<&str>,
) -> AnyElement {
    file_box_on(ctx, media, m, att, state, label, None)
}

/// `tap` takes over the box's click and its button: for a card no attachment backs.
fn file_box_on(
    ctx: &Ctx,
    media: &Media,
    m: &Message,
    att: &Attachment,
    state: FileState,
    label: Option<&str>,
    tap: Option<Act>,
) -> AnyElement {
    let synthetic = tap.is_some() || m.attachments.iter().all(|a| a.id != att.id);
    let (icon, description) = data::attachment_type(att);
    let mini = icon == "gift";
    let icon = if mini { "gamepad" } else { icon };
    let package = mini
        .then(|| media.xdc.get(&att.id).cloned().flatten())
        .flatten()
        .filter(|_| state == FileState::Local);
    let title: SharedString = match &package {
        Some(p) => if p.name.is_empty() { crate::t::file_type_mini_app() } else { crate::kit::one_line(&p.name).into_owned().into() },
        None if att.name.is_empty() => description.clone(),
        None => crate::kit::one_line(&att.name).into_owned().into(),
    };
    let live = mini.then(|| {
        let key = att.webxdc_topic.clone().unwrap_or_else(|| format!("att:{}", att.id));
        media.xdc_live.get(&key).cloned().unwrap_or_default()
    });
    let title: SharedString = match live.as_ref().and_then(|l| l.document.as_deref()).filter(|d| !d.is_empty()) {
        Some(doc) => format!("{title} – {}", crate::kit::one_line(doc)).into(), // i18n-exempt: separator
        None => title,
    };
    let e = ext(att);
    let kind = if e.is_empty() {
        description.to_string()
    } else {
        format!(".{e}")
    };
    // A streamable clip says how long it is before a byte of it is fetched.
    let kind = match stream_duration(att) {
        Some(ms) => format!("{kind} · {}", crate::audio::format_time(ms)), // i18n-exempt: separator
        None => kind,
    };
    let size = (att.size > 0).then(|| media::format_bytes(att.size));
    let glyph_color = if state == FileState::Failed {
        c(DANGER)
    } else {
        white_a(0.7)
    };
    let title_color = if state == FileState::Local {
        c(PRIMARY)
    } else {
        white_a(0.92)
    };

    let uploading = m.mine && m.pending && state == FileState::Local;
    let state = if uploading {
        FileState::Downloading
    } else {
        state
    };
    let text = div().flex_1().min_w_0().flex().flex_col();
    let text = if state == FileState::Downloading {
        let t: Transfer = media
            .transfers
            .get(if uploading { &m.id } else { &att.id })
            .cloned()
            .unwrap_or_default();
        let note = t.note();
        let stats = t.rate.stats(web_time::Instant::now()).filter(|_| uploading && !t.publishing());
        let shown = if uploading { stats_shown(&m.id, stats.is_some()) } else { 0. };
        let line = stats.map(|s| {
            [Some(s.time_left()), s.speed(), Some(s.amount())].into_iter().flatten().collect::<Vec<_>>().join("  ·  ") // i18n-exempt: separator
        });
        text.child(
            // The name gives way first, down to a few letters; then the speed, then the size.
            div()
                .flex()
                .items_baseline()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_size(px(15.))
                .line_height(px(18.75))
                .child(
                    div()
                        .flex_shrink(1000.)
                        .min_w(px(36.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .text_color(title_color)
                        .child(title),
                )
                .child(
                    div()
                        .flex_shrink(1.)
                        .min_w_0()
                        .overflow_hidden()
                        .flex()
                        .text_size(px(12.75))
                        .text_color(white_a(0.34))
                        .font_features(crate::kit::tabular())
                        .child(div().flex_shrink_0().child(size.map(|s| format!(" — {s}")).unwrap_or_default()))
                        .child(
                            div()
                                .ml(px(4.5))
                                .w(px(112.))
                                .flex_shrink(1.)
                                .min_w_0()
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(if note.is_empty() {
                                    String::new()
                                } else {
                                    format!("· {note}") // i18n-exempt: separator
                                }),
                        ),
                ),
        )
        .child(bar(t.drawn()))
        // It opens its own room, so the card doesn't jump.
        .children(line.map(|line| {
            div()
                .h(px(18. * shown))
                .overflow_hidden()
                .opacity(shown)
                .pt(px(3.))
                .text_size(px(12.))
                .line_height(px(15.))
                .text_color(white_a(0.55))
                .font_features(crate::kit::tabular())
                .whitespace_nowrap()
                .text_ellipsis()
                .child(line)
        }))
    } else {
        let sub = match (label, state) {
            (Some(l), _) => l.to_string(),
            (None, FileState::Failed) if media.failed.get(&att.id).is_some_and(|r| r == crate::backend::attachments::GONE_EVERYWHERE) => {
                t::file_unavailable_gone().into()
            }
            (None, FileState::Failed) => {
                let reason = media.failed.get(&att.id).map(|r| failure(r)).unwrap_or_default();
                match (reason.is_empty(), synthetic) {
                    (true, _) => t::file_download_failed_retry().into(),
                    // Its retry button says the rest.
                    (false, true) => t::file_failed(reason).into(),
                    (false, false) => t::file_failed_retry(reason).into(),
                }
            }
            _ => match (media.resume_note(&att.id, att.size), &size) {
                (Some(r), _) => r,
                (None, Some(s)) => t::file_kind_size(&*kind, &**s).into(),
                (None, None) => kind,
            },
        };
        let text = text.child(
            div()
                .text_size(px(15.))
                .line_height(px(18.75))
                .text_color(title_color)
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis()
                .child(title),
        );
        match live.as_ref().filter(|_| state == FileState::Local && label.is_none()) {
            Some(live) => text.child(session_line(ctx, live)),
            None => text.child(
                div()
                    .mt(px(3.))
                    .text_size(px(12.))
                    .line_height(px(15.))
                    .text_color(white_a(0.55))
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .child(sub),
            ),
        }
    };

    let button = |icon: &'static str, color: Hsla, border: Hsla, a: Act| {
        div()
            .id(SharedString::from(format!("fb-act-{}", att.id)))
            .size(px(34.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .border_1()
            .border_color(border)
            .rounded(px(8.))
            .cursor_pointer()
            .hover(|s| s.bg(white_a(0.07)))
            .on_click(act(ctx, m, a))
            .child(svg().path(icon).size(px(17.)).text_color(color))
            .into_any_element()
    };
    let action = match (state, label) {
        (FileState::Remote, _) if synthetic => tap.clone().map(|a| button("icons/download.svg", c(PRIMARY), c(BOX_LINE_HOVER), a)),
        (FileState::Failed, _) if synthetic => tap.clone().map(|a| button("icons/refresh.svg", c(DANGER), c(DANGER).opacity(0.45), a)),
        _ if synthetic => None,
        (_, Some(_)) => None,
        (FileState::Downloading, _) if uploading => {
            let done = media
                .transfers
                .get(&m.id)
                .and_then(|t| t.pct)
                .is_some_and(|p| p >= 100.);
            (!done).then(|| {
                button(
                    "icons/x.svg",
                    white_a(0.7),
                    c(BOX_LINE_HOVER),
                    Act::CancelUpload(m.id.clone()),
                )
            })
        }
        (FileState::Downloading, _) => Some(button(
            "icons/x.svg",
            white_a(0.7),
            c(BOX_LINE_HOVER),
            Act::CancelDownload(att.id.clone()),
        )),
        (FileState::Failed, _) => Some(button(
            "icons/refresh.svg",
            c(DANGER),
            c(DANGER).opacity(0.45),
            Act::Download(att.id.clone()),
        )),
        (FileState::Remote, _) => Some(button(
            "icons/download.svg",
            c(PRIMARY),
            c(BOX_LINE_HOVER),
            Act::Download(att.id.clone()),
        )),
        (FileState::Local, _) if !uploading && label.is_none() && m.attachments.len() > 1 => {
            let group = SharedString::from(format!("fbg-{}", att.id));
            let mut row = div().flex().gap(px(2.)).flex_shrink_0().opacity(0.).group_hover(group, |s| s.opacity(1.));
            for (i, b) in file_buttons(att).into_iter().enumerate() {
                row = row.child(file_button(ctx, m, att, i, b));
            }
            Some(row.into_any_element())
        }
        (FileState::Local, _) => None,
    };
    let click = match state {
        _ if synthetic => tap,
        FileState::Local => Some(Act::OpenFile(att.id.clone())),
        FileState::Remote | FileState::Failed if label.is_none() => {
            Some(Act::Download(att.id.clone()))
        }
        _ => None,
    };

    div()
        .id(SharedString::from(format!("fb-{}", att.id)))
        .group(SharedString::from(format!("fbg-{}", att.id)))
        .flex()
        .items_center()
        .when(ctx.vw > 480., |d| d.gap(px(12.)).px(px(12.)).py(px(10.)))
        .when(ctx.vw <= 480., |d| d.gap(px(10.)).p(px(10.)))
        .min_w(px(240.))
        .max_w(px(500f32.min(ctx.vw - 100.)))
        .border_1()
        .border_color(c(BOX_LINE))
        .rounded(px(12.))
        .bg(c(BOX_BG))
        .when(state != FileState::Downloading, |d| {
            d.hover(|s| s.bg(c(BOX_BG_HOVER)).border_color(c(BOX_LINE_HOVER)))
                .cursor_pointer()
        })
        .when_some(click, |d, a| d.on_click(act(ctx, m, a)))
        .child(
            div()
                .size(px(40.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(match package.as_ref().and_then(|p| p.icon.clone()) {
                    Some(path) => img(path)
                        .size(px(40.))
                        .rounded(px(8.))
                        .object_fit(gpui::ObjectFit::Cover)
                        .into_any_element(),
                    None => svg()
                        .path(format!("icons/{icon}.svg"))
                        .size(px(32.))
                        .text_color(glyph_color)
                        .into_any_element(),
                }),
        )
        .child(text)
        .children(action)
        .into_any_element()
}

/// `.file-box-session`: what the Mini App is doing, and who else is in it.
fn session_line(ctx: &Ctx, live: &crate::media::XdcLive) -> AnyElement {
    let players = if live.peers.is_empty() { live.count } else { live.peers.len() };
    let label = if live.active {
        t::file_app_playing()
    } else if players > 0 {
        t::file_app_join()
    } else {
        t::file_app_play()
    };
    let mut peers: Vec<&String> = live.peers.iter().collect();
    peers.sort();
    peers.truncate(5);
    let n = peers.len();
    div()
        .mt(px(3.))
        .flex()
        .items_center()
        .gap(px(10.))
        .text_size(px(12.))
        .line_height(px(15.))
        .whitespace_nowrap()
        .child(
            div()
                .text_color(if live.active { c(PRIMARY) } else { white_a(0.55) })
                .child(label),
        )
        .when(players > 0, |d| {
            d.child(
                div()
                    .px(px(8.))
                    .py(px(2.))
                    .rounded(px(10.))
                    .bg(c(PRIMARY).opacity(0.15))
                    .border(px(0.5))
                    .border_color(c(PRIMARY).opacity(0.3))
                    .text_color(c(PRIMARY))
                    .text_size(px(10.2))
                    .font_weight(FontWeight::MEDIUM)
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .mr(px(4.))
                            .children(peers.iter().enumerate().map(|(i, npub)| {
                                let named = ctx.store.profiles.get(*npub).is_some_and(|p| {
                                    !(p.nickname.is_empty() && p.name.is_empty() && p.display_name.is_empty())
                                });
                                div()
                                    .id(SharedString::from(format!("xdc-peer-{npub}"))) // i18n-exempt: element id
                                    .when(named, |d| d.tip(ctx.store.name(npub)))
                                    .when(i > 0, |d| d.ml(px(-5.)))
                                    .size(px(14.))
                                    .rounded_full()
                                    .border_1()
                                    .border_color(c(0x1a1a2e))
                                    .overflow_hidden()
                                    .child(crate::ui::avatar(ctx.store, npub, 12.))
                                    .into_any_element()
                            }))
                            .when(n == 0, |d| {
                                d.child(svg().path("icons/group-placeholder.svg").size(px(14.)))
                            }),
                    )
                    .child(t::file_app_online(players)),
            )
        })
        .into_any_element()
}

/// `.file-box-bar`: 4px, the theme colour up to the progress.
fn bar(glide: Glide) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, _, window, _| {
            let now = web_time::Instant::now();
            let done = glide.at(now).clamp(0., 100.) / 100.;
            let round = bounds.size.height / 2.;
            window.paint_quad(gpui::fill(bounds, white_a(0.12)).corner_radii(round));
            if done > 0. {
                let mut part = bounds;
                part.size.width = bounds.size.width * done;
                if window.mirrored() {
                    part.origin.x += bounds.size.width - part.size.width;
                }
                window.paint_quad(gpui::fill(part, c(PRIMARY)).corner_radii(round));
            }
            if glide.moving(now) {
                window.request_animation_frame();
            }
        },
    )
    .mt(px(7.))
    .h(px(4.))
    .w_full()
}

/// Why a download failed, in the card's few words: the server's answer by kind, else the
/// error's first line without the "failed" its card already says.
fn failure(raw: &str) -> String {
    let mut text = raw.trim();
    loop {
        let lower = text.to_ascii_lowercase();
        // i18n-exempt: prefixes of core's English errors
        let Some(rest) = ["download failed:", "failed to download:", "failed:", "error:"]
            .iter()
            .find_map(|p| lower.starts_with(p).then(|| text[p.len()..].trim_start()))
        else {
            break;
        };
        text = rest;
    }
    let lower = text.to_ascii_lowercase();
    if lower.starts_with("decrypt:") || lower.starts_with("decryption failed") { // i18n-exempt: core's English errors
        return t::file_why_unreadable().into();
    }
    let code = lower
        .strip_prefix("http ")
        .and_then(|r| r.get(..3))
        .and_then(|c| c.parse::<u16>().ok());
    match code {
        Some(404 | 410) => return t::file_why_missing(code.unwrap_or_default()).into(),
        Some(401 | 403) => return t::file_why_refused(code.unwrap_or_default()).into(),
        Some(429) => return t::file_why_busy().into(),
        Some(c @ 500..=599) => return t::file_why_down(c).into(),
        _ => {}
    }
    if lower.contains("timed out") || lower.contains("timeout") { // i18n-exempt: core's English errors
        return t::file_why_timeout().into();
    }
    if lower.contains("dns") || lower.contains("connect") {
        return t::file_why_unreachable().into();
    }
    text.lines().next().unwrap_or_default().chars().take(80).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_failure_reads_as_its_kind_without_the_failed_its_card_says() {
        // i18n-exempt: core's English errors and the shown English
        assert_eq!(super::failure("download failed: HTTP 502 Bad Gateway"), "The server is down (502)");
        assert_eq!(super::failure("Failed: download failed: HTTP 404 Not Found"), "Not on the server (404)");
        assert_eq!(super::failure("operation timed out"), "The server took too long");
        assert_eq!(super::failure("decrypt: aead::Error"), "Damaged, or sent with the wrong key");
        assert_eq!(super::failure("download failed: checksum mismatch\nmore"), "checksum mismatch");
    }
}

#[cfg(test)]
mod ring_tests {
    use super::*;

    /// What the path shader gives the pixel at `(x, y)`, and in how many of the triangles it lies.
    fn drawn(path: &gpui::Path<Pixels>, scale: f32, x: f32, y: f32) -> (f32, usize) {
        let (mut alpha, mut hits) = (0f32, 0);
        for t in path.vertices.chunks_exact(3) {
            let p = |i: usize| (f32::from(t[i].xy_position.x) * scale, f32::from(t[i].xy_position.y) * scale);
            let (a, b, c) = (p(0), p(1), p(2));
            let area = (b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1);
            if area.abs() < 1e-6 {
                continue;
            }
            let u = ((b.0 - x) * (c.1 - y) - (c.0 - x) * (b.1 - y)) / area;
            let v = ((c.0 - x) * (a.1 - y) - (a.0 - x) * (c.1 - y)) / area;
            let w = 1. - u - v;
            if u.min(v).min(w) <= 0. {
                continue;
            }
            hits += 1;
            // Each corner's weight and its slope across and down.
            let slopes = [((b.1 - c.1) / area, (c.0 - b.0) / area), ((c.1 - a.1) / area, (a.0 - c.0) / area), ((a.1 - b.1) / area, (b.0 - a.0) / area)];
            let mix = |f: fn(gpui::Point<f32>) -> f32| {
                let at = [0, 1, 2].map(|i| f(t[i].st_position));
                let value = at[0] * u + at[1] * v + at[2] * w;
                let slope = (0..3).fold((0., 0.), |s, i| (s.0 + at[i] * slopes[i].0, s.1 + at[i] * slopes[i].1));
                (value, slope)
            };
            let ((s, ds), (t, dt)) = (mix(|p| p.x), mix(|p| p.y));
            alpha += if ds.0.hypot(ds.1) < 0.001 {
                1.
            } else {
                let g = (2. * s * ds.0 - dt.0, 2. * s * ds.1 - dt.1);
                (0.5 - (s * s - t) / g.0.hypot(g.1)).clamp(0., 1.)
            };
        }
        (alpha, hits)
    }

    #[test]
    fn a_ring_draws_as_its_exact_shape() {
        for (size, thick) in [(12., 2.), (18., 2.), (20., 2.5), (39., 3.3), (48., 3.5)] {
            for (from, sweep) in [(0., TAU), (0.3, 0.05 * TAU), (2., 0.25 * TAU), (5.5, 0.28 * TAU), (1., 0.95 * TAU)] {
                for scale in [1f32, 2., 2.625] {
                    let bounds = Bounds::new(point(px(3.), px(5.)), gpui::size(px(size), px(size)));
                    let path = ring_arc(bounds, thick, from, from + sweep).unwrap();
                    let (cx, cy) = ((3. + size / 2.) * scale, (5. + size / 2.) * scale);
                    let (r, half) = ((size - thick) / 2. * scale, thick / 2. * scale);
                    let (mut sum, mut worst, mut n) = (0., 0f32, 0);
                    for py in 0..((size + 10.) * scale) as i32 {
                        for qx in 0..((size + 10.) * scale) as i32 {
                            let (x, y) = (qx as f32 + 0.503, py as f32 + 0.507);
                            let (dx, dy) = (x - cx, y - cy);
                            let angle = dx.atan2(-dy);
                            // From the arc's middle, how far along past the nearer end.
                            let off = (angle - from - sweep / 2.).rem_euclid(TAU);
                            let past = off.min(TAU - off) - sweep / 2.;
                            let end = if sweep >= TAU { f32::MIN } else { past * dx.hypot(dy) };
                            let exact = (0.5 - ((dx.hypot(dy) - r).abs() - half).max(end)).clamp(0., 1.);
                            let (got, hits) = drawn(&path, scale, x, y);
                            assert!(hits <= 1, "drawn twice at {x},{y}: size {size} sweep {sweep}");
                            if exact > 0. || got > 0. {
                                let off = (got - exact).abs();
                                (sum, worst, n) = (sum + off, worst.max(off), n + 1);
                            }
                        }
                    }
                    let mean = sum / n.max(1) as f32;
                    println!("size {size} thick {thick} sweep {sweep:.2} x{scale}: mean {mean:.3} worst {worst:.2} of {n}, {} vertices", path.vertices.len());
                    assert!(mean < 0.08 && worst < 0.3, "size {size} thick {thick} from {from} sweep {sweep} x{scale}: off by {mean} on average, {worst} at worst");
                }
            }
        }
    }
}
