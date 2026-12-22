//! The bulk emoji import: every picked picture in one grid, squared and named, to check over
//! before one upload. Only small still thumbnails are held; the selected one plays.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use gpui::{AnyElement, Context, Entity, EventEmitter, ExternalPaths, FocusHandle, FontWeight, IntoElement, KeyDownEvent, ParentElement, Render, RenderImage, SharedString, Styled, Window, div, prelude::*, px, svg};
use vector_core::image_crop::CropRect;

use crate::backend::packs::{MAX_EMOJI_BYTES, MAX_EMOJI_SOURCE};
use crate::composer::{InputChanged, Look, TextInput};
use crate::emojifit::{self, Analysis, Mode, Refused, Source};
use crate::kit::{dialog_button, modal_card};
use crate::picker::CropFor;
use crate::pic::img;
use crate::t;
use crate::theme::*;

/// Thumbnails prepared at once: each holds a whole decode while it works.
const WORKERS: usize = 2;
const THUMB: u32 = 128;
const TILE: f32 = 84.;

pub enum Done {
    Upload { name: String, emojis: Vec<(String, Arc<Vec<u8>>)> },
    Cancel,
}

impl EventEmitter<Done> for Import {}
impl EventEmitter<CropFor> for Import {}

#[derive(Clone)]
struct Fitted {
    bytes: Arc<Vec<u8>>,
    thumb: Option<Arc<RenderImage>>,
}

#[derive(Clone)]
enum Slot {
    Empty,
    Working,
    Done(Fitted),
    Refused(Refused),
}

struct Item {
    id: u64,
    source: Source,
    code: String,
    renamed: bool,
    analysis: Option<Arc<Analysis>>,
    fitted: [Slot; 2],
    /// A crop drawn by hand stands for both modes.
    manual: Option<Fitted>,
}

impl Item {
    fn slot(&self, mode: Mode) -> Slot {
        match &self.manual {
            Some(f) => Slot::Done(f.clone()),
            None => self.fitted[mode.index()].clone(),
        }
    }
}

pub struct Import {
    focus: FocusHandle,
    items: Vec<Item>,
    next: u64,
    mode: Mode,
    selected: Option<u64>,
    /// The selected emoji's frames, and whose they are.
    playing: Option<(Arc<Vec<u8>>, Arc<RenderImage>)>,
    /// Shortcodes already in the pack.
    taken: HashSet<String>,
    /// How many more the pack holds.
    room: usize,
    code_max: usize,
    name: Entity<TextInput>,
    code: Entity<TextInput>,
    working: usize,
    gathering: usize,
    skipped: usize,
    cut: bool,
    bad_zips: usize,
    paths: Vec<PathBuf>,
    /// Images no longer shown, for the window to let go of.
    retired: Vec<Arc<RenderImage>>,
}

fn prepare(source: &Source, known: Option<Arc<Analysis>>, mode: Mode) -> (Option<Arc<Analysis>>, Result<Fitted, Refused>) {
    let _trim = crate::trim::OnDrop;
    let bytes = match source.read(MAX_EMOJI_SOURCE).and_then(|b| crate::backend::packs::web_safe(b).map_err(|_| Refused::Unreadable)) {
        Ok(b) => b,
        Err(e) => return (known, Err(e)),
    };
    let analysis = match known.map_or_else(|| emojifit::analyse(&bytes).map(Arc::new), Ok) {
        Ok(a) => a,
        Err(e) => return (None, Err(e)),
    };
    let out = emojifit::fit(bytes, &analysis, mode, MAX_EMOJI_BYTES).map(fitted);
    (Some(analysis), out)
}

fn fitted(bytes: Vec<u8>) -> Fitted {
    let thumb = decode(&bytes, true);
    Fitted { bytes: Arc::new(bytes), thumb }
}

fn decode(bytes: &[u8], still: bool) -> Option<Arc<RenderImage>> {
    let ext = vector_core::crypto::extension_from_mime(vector_core::crypto::mime_from_magic_bytes(bytes));
    crate::media::decode_as(bytes, &ext, (THUMB, THUMB), still).map(|(i, _, _)| Arc::new(i))
}

fn refusal(r: Refused) -> SharedString {
    match r {
        Refused::Unreadable => t::packs_import_unreadable(),
        Refused::TooLarge => t::packs_import_too_large(),
        Refused::TooLong => t::packs_import_too_long(),
        Refused::TooBig => t::packs_import_too_big(),
    }
}

fn sanitize(s: &str, max: usize) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').take(max).collect()
}

/// What the pack being imported into already has.
pub struct Target {
    pub name: String,
    pub name_max: usize,
    pub taken: HashSet<String>,
    pub room: usize,
    pub code_max: usize,
}

impl Import {
    pub fn new(target: Target, paths: Vec<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let look = Look {
            family: crate::theme::INTER,
            weight: FontWeight::SEMIBOLD,
            size: px(14.),
            line_height: px(18.),
            color: c(0xffffff),
            placeholder: white_a(0.4),
            ..Default::default()
        };
        // A new pack takes its folder's or zip's name until told otherwise.
        let suggested = match paths.as_slice() {
            [p] if target.name.is_empty() => p.file_stem().and_then(|s| s.to_str()).unwrap_or_default().chars().take(target.name_max).collect(),
            _ => target.name,
        };
        let name = cx.new(|cx| {
            let mut t = TextInput::localised(t::packs_name_placeholder, cx).with_look(look.clone()).max_chars(target.name_max).keep_on_submit();
            t.set_text(&suggested, cx);
            t
        });
        cx.subscribe(&name, |_, _, _: &InputChanged, cx| cx.notify()).detach();
        let code = cx.new(|cx| TextInput::new("shortcode", cx).with_look(look).max_chars(target.code_max).keep_on_submit());
        cx.subscribe(&code, |this, code, _: &InputChanged, cx| {
            let text = sanitize(code.read(cx).text(), this.code_max);
            if let Some(item) = this.selected.and_then(|id| this.items.iter_mut().find(|i| i.id == id))
                && item.code != text
            {
                item.code = text;
                item.renamed = false;
                cx.notify();
            }
        })
        .detach();
        let mut this = Self {
            focus,
            items: Vec::new(),
            next: 0,
            mode: Mode::Fill,
            selected: None,
            playing: None,
            taken: target.taken,
            room: target.room,
            code_max: target.code_max,
            name,
            code,
            working: 0,
            gathering: 0,
            skipped: 0,
            cut: false,
            bad_zips: 0,
            paths: Vec::new(),
            retired: Vec::new(),
        };
        this.add(paths, cx);
        this
    }

    /// Takes in more files, folders or zips.
    pub fn add(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.gathering += 1;
        self.paths.extend(paths.iter().cloned());
        cx.spawn(async move |this, cx| {
            let found = cx.background_executor().spawn(async move { emojifit::gather(paths) }).await;
            this.update(cx, |this, cx| {
                this.gathering -= 1;
                this.skipped += found.skipped;
                this.cut |= found.cut;
                this.bad_zips += found.bad_zips;
                let mut taken: HashSet<String> = this.taken.iter().cloned().chain(this.items.iter().map(|i| i.code.clone())).collect();
                for source in found.files {
                    if this.items.len() >= emojifit::MAX_FILES {
                        this.cut = true;
                        break;
                    }
                    let (code, renamed) = emojifit::shortcode(source.stem(), &taken, this.code_max);
                    taken.insert(code.clone());
                    this.items.push(Item { id: this.next, source, code, renamed, analysis: None, fitted: [Slot::Empty, Slot::Empty], manual: None });
                    this.next += 1;
                }
                this.pump(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn pump(&mut self, cx: &mut Context<Self>) {
        let mode = self.mode;
        while self.working < WORKERS {
            let Some(item) = self.items.iter_mut().find(|i| i.manual.is_none() && matches!(i.fitted[mode.index()], Slot::Empty)) else {
                return;
            };
            item.fitted[mode.index()] = Slot::Working;
            let (id, source, known) = (item.id, item.source.clone(), item.analysis.clone());
            self.working += 1;
            cx.spawn(async move |this, cx| {
                let (analysis, out) = cx.background_executor().spawn(async move { prepare(&source, known, mode) }).await;
                this.update(cx, |this, cx| {
                    this.working -= 1;
                    if let Some(item) = this.items.iter_mut().find(|i| i.id == id) {
                        item.analysis = analysis;
                        item.fitted[mode.index()] = match out {
                            Ok(f) => Slot::Done(f),
                            Err(e) => Slot::Refused(e),
                        };
                    }
                    if this.selected == Some(id) {
                        this.play(cx);
                    }
                    this.pump(cx);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    fn set_mode(&mut self, mode: Mode, cx: &mut Context<Self>) {
        if self.mode != mode {
            self.mode = mode;
            self.pump(cx);
            self.play(cx);
            cx.notify();
        }
    }

    fn select(&mut self, id: Option<u64>, window: &mut Window, cx: &mut Context<Self>) {
        self.selected = id;
        match id.and_then(|id| self.items.iter().find(|i| i.id == id)) {
            Some(item) => {
                let code = item.code.clone();
                self.code.update(cx, |t, cx| t.set_text(&code, cx));
            }
            None => window.focus(&self.focus, cx),
        }
        self.play(cx);
        cx.notify();
    }

    /// Decodes the selected emoji's frames, letting the last one's go.
    fn play(&mut self, cx: &mut Context<Self>) {
        let bytes = self.selected.and_then(|id| self.items.iter().find(|i| i.id == id)).and_then(|i| match i.slot(self.mode) {
            Slot::Done(f) => Some(f.bytes),
            _ => None,
        });
        if let (Some(now), Some((was, _))) = (&bytes, &self.playing)
            && Arc::ptr_eq(now, was)
        {
            return;
        }
        self.retired.extend(self.playing.take().map(|(_, i)| i));
        let Some(bytes) = bytes else { return };
        cx.spawn(async move |this, cx| {
            let b = bytes.clone();
            let Some(image) = cx.background_executor().spawn(async move { decode(&b, false) }).await else { return };
            this.update(cx, |this, cx| {
                let current = this.selected.and_then(|id| this.items.iter().find(|i| i.id == id));
                if current.is_some_and(|i| matches!(i.slot(this.mode), Slot::Done(f) if Arc::ptr_eq(&f.bytes, &bytes))) {
                    this.retired.extend(this.playing.replace((bytes, image)).map(|(_, i)| i));
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn forget(&mut self, item: Item) {
        for slot in item.fitted {
            if let Slot::Done(f) = slot {
                self.retired.extend(f.thumb);
            }
        }
        self.retired.extend(item.manual.and_then(|f| f.thumb));
    }

    fn remove(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(at) = self.items.iter().position(|i| i.id == id) {
            let item = self.items.remove(at);
            self.forget(item);
            if self.selected == Some(id) {
                self.select(None, window, cx);
            }
            cx.notify();
        }
    }

    fn crop(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(source) = self.items.iter().find(|i| i.id == id).map(|i| i.source.clone()) else { return };
        cx.spawn(async move |this, cx| {
            let opened = cx.background_executor().spawn(async move {
                let bytes = crate::backend::packs::web_safe(source.read(MAX_EMOJI_SOURCE).ok()?).ok()?;
                let ext = vector_core::crypto::extension_from_mime(vector_core::crypto::mime_from_magic_bytes(&bytes));
                let (image, w, h) = crate::media::decode(&bytes, &ext, (2048, 2048))?;
                Some((bytes, image, w, h))
            });
            let Some((bytes, image, w, h)) = opened.await else { return };
            let (tx, rx) = futures::channel::oneshot::channel::<Option<CropRect>>();
            if this.update(cx, |_, cx| cx.emit(CropFor(Arc::new(image), (w, h), std::cell::RefCell::new(Some(tx))))).is_err() {
                return;
            }
            let Ok(Some(rect)) = rx.await else { return };
            let out = cx
                .background_executor()
                .spawn(async move {
                    let out = crate::crop::crop_emoji(bytes, rect, MAX_EMOJI_BYTES).map_err(|_| Refused::Unreadable)?;
                    if out.len() > MAX_EMOJI_BYTES { Err(Refused::TooBig) } else { Ok(fitted(out)) }
                })
                .await;
            this.update(cx, |this, cx| {
                let Some(item) = this.items.iter_mut().find(|i| i.id == id) else { return };
                match out {
                    Ok(f) => this.retired.extend(item.manual.replace(f).and_then(|f| f.thumb)),
                    // The fit it had still stands.
                    Err(_) => return,
                }
                this.play(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn uncrop(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
            self.retired.extend(item.manual.take().and_then(|f| f.thumb));
            self.pump(cx);
            self.play(cx);
            cx.notify();
        }
    }

    /// The emojis that will upload, and those that can't.
    fn usable(&self) -> (Vec<&Item>, usize) {
        let (good, bad): (Vec<&Item>, Vec<&Item>) = self.items.iter().partition(|i| !matches!(i.slot(self.mode), Slot::Refused(_)));
        (good, bad.len())
    }

    /// Names two of them share, or one of them shares with the pack.
    fn clashes(&self) -> HashSet<&str> {
        let mut seen: HashMap<&str, usize> = self.taken.iter().map(|c| (c.as_str(), 1)).collect();
        for item in self.usable().0 {
            *seen.entry(item.code.as_str()).or_default() += 1;
        }
        seen.into_iter().filter(|(_, n)| *n > 1).map(|(c, _)| c).collect()
    }

    fn ready(&self, cx: &Context<Self>) -> bool {
        let (good, _) = self.usable();
        self.gathering == 0
            && !good.is_empty()
            && good.len() <= self.room
            && good.iter().all(|i| !i.code.is_empty() && matches!(i.slot(self.mode), Slot::Done(_)))
            && self.clashes().is_empty()
            && !self.name.read(cx).text().trim().is_empty()
    }

    fn upload(&mut self, cx: &mut Context<Self>) {
        if !self.ready(cx) {
            return;
        }
        let name = self.name.read(cx).text().trim().to_string();
        let emojis = self
            .usable()
            .0
            .into_iter()
            .filter_map(|i| match i.slot(self.mode) {
                Slot::Done(f) => Some((i.code.clone(), f.bytes)),
                _ => None,
            })
            .collect();
        cx.emit(Done::Upload { name, emojis });
    }

    fn trim_extras(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let extras: Vec<u64> = self.usable().0.into_iter().skip(self.room).map(|i| i.id).collect();
        for id in extras {
            self.remove(id, window, cx);
        }
    }

    /// Lets go of every picture and any picked copy; the view is finished.
    pub fn release(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for item in std::mem::take(&mut self.items) {
            self.forget(item);
        }
        self.retired.extend(self.playing.take().map(|(_, i)| i));
        for image in self.retired.drain(..) {
            cx.drop_image(image, Some(window));
        }
        for path in self.paths.drain(..) {
            crate::picked::release(&path);
        }
    }

    fn pick_more(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: cfg!(target_os = "macos"),
            multiple: true,
            filters: crate::pickers::pack_emoji(),
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else { return };
            let paths = cx.background_executor().spawn(async move { crate::picked::on_disk(paths) }).await;
            this.update(cx, |this, cx| this.add(paths, cx)).ok();
        })
        .detach();
    }

    fn tile(&self, item: &Item, over: bool, clash: bool, cx: &mut Context<Self>) -> AnyElement {
        let id = item.id;
        let slot = item.slot(self.mode);
        let selected = self.selected == Some(id);
        let wide = item.manual.is_none() && item.analysis.as_ref().is_some_and(|a| a.wide(self.mode));
        let failed = matches!(slot, Slot::Refused(_));
        let edge = if failed || clash || item.code.is_empty() || over {
            c(DANGER)
        } else if selected {
            c(PRIMARY)
        } else if wide || item.renamed {
            c(0xf0a500)
        } else {
            white_a(0.07)
        };
        let face: AnyElement = match slot {
            Slot::Done(f) => f.thumb.map_or_else(|| div().into_any_element(), |t| img(gpui::ImageSource::Render(t)).size(px(TILE - 26.)).into_any_element()),
            Slot::Refused(_) => div().text_size(px(22.)).text_color(c(DANGER)).child("\u{26A0}").into_any_element(),
            _ => crate::attachments::spinner(18., 2., 0.9, 0.28, white_a(0.15), white_a(0.6)).into_any_element(),
        };
        let code: SharedString = format!(":{}:", item.code).into();
        div()
            .id(("import-tile", id))
            .w(px(TILE))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(3.))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, window, cx| this.select(Some(id), window, cx)))
            .child(
                div()
                    .size(px(TILE - 8.))
                    .rounded(px(12.))
                    .bg(if selected { white_a(0.07) } else { white_a(0.03) })
                    .border_1()
                    .border_color(edge)
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(over, |d| d.opacity(0.4))
                    .child(face),
            )
            .child(div().w_full().text_size(px(10.)).text_color(white_a(0.55)).text_center().truncate().child(code))
            .into_any_element()
    }

    fn inspector(&self, clash: bool, cx: &mut Context<Self>) -> AnyElement {
        let item = self.selected.and_then(|id| self.items.iter().find(|i| i.id == id));
        let bar = div().flex_shrink_0().min_h(px(96.)).px(px(16.)).py(px(10.)).border_t_1().border_color(c(crate::kit::MODAL_BORDER)).flex().items_center().gap(px(14.));
        let Some(item) = item else {
            return bar.justify_center().text_size(px(12.)).text_color(white_a(0.45)).child(t::packs_import_hint()).into_any_element();
        };
        let id = item.id;
        let slot = item.slot(self.mode);
        let picture = self.playing.as_ref().map(|(_, i)| i.clone()).or_else(|| match &slot {
            Slot::Done(f) => f.thumb.clone(),
            _ => None,
        });
        let (note, bad): (Option<SharedString>, bool) = match &slot {
            Slot::Refused(r) => (Some(refusal(*r)), true),
            _ if item.code.is_empty() => (Some(t::packs_shortcode_rules()), true),
            _ if clash => (Some(t::packs_import_duplicate()), true),
            _ if item.manual.is_none() && item.analysis.as_ref().is_some_and(|a| a.wide(self.mode)) => (Some(t::packs_import_wide()), false),
            _ if item.renamed => (Some(t::packs_import_renamed()), false),
            _ => (None, false),
        };
        let small = |id: &'static str, label: SharedString| dialog_button(id, label, false).px(px(12.)).py(px(7.)).text_size(px(12.));
        bar.child(
            div()
                .size(px(72.))
                .flex_shrink_0()
                .rounded(px(12.))
                .bg(white_a(0.04))
                .flex()
                .items_center()
                .justify_center()
                .children(picture.map(|p| img(gpui::ImageSource::Render(p)).size(px(60.)))),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .px(px(10.))
                        .py(px(6.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(if clash || item.code.is_empty() { c(DANGER) } else { white_a(0.14) })
                        .bg(c(0x030303))
                        .child(self.code.clone()),
                )
                .children(note.map(|n| div().text_size(px(11.)).text_color(if bad { c(DANGER) } else { c(0xf0a500) }).child(n))),
        )
        .child(
            div()
                .flex_shrink_0()
                .flex()
                .flex_col()
                .gap(px(6.))
                .when(item.analysis.is_some(), |d| d.child(small("import-crop", t::packs_import_crop()).on_click(cx.listener(move |this, _, _, cx| this.crop(id, cx)))))
                .when(item.manual.is_some(), |d| d.child(small("import-uncrop", t::packs_import_uncrop()).on_click(cx.listener(move |this, _, _, cx| this.uncrop(id, cx)))))
                .child(small("import-remove", t::packs_import_remove()).text_color(c(DANGER)).on_click(cx.listener(move |this, _, window, cx| this.remove(id, window, cx)))),
        )
        .into_any_element()
    }
}

impl Render for Import {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        for image in self.retired.drain(..) {
            cx.drop_image(image, Some(window));
        }
        let view = window.viewport_size();
        let narrow = f32::from(view.width) < 640.;
        let (good, bad) = self.usable();
        let count = good.len();
        let over: HashSet<u64> = good.iter().skip(self.room).map(|i| i.id).collect();
        let clashes: HashSet<String> = self.clashes().into_iter().map(str::to_string).collect();
        let ready = self.ready(cx);
        let busy = self.gathering > 0 || good.iter().any(|i| !matches!(i.slot(self.mode), Slot::Done(_)));
        let tiles: Vec<AnyElement> = self
            .items
            .iter()
            .map(|i| (i.id, clashes.contains(&i.code)))
            .collect::<Vec<_>>()
            .into_iter()
            .enumerate()
            .map(|(at, (id, clash))| self.tile(&self.items[at], over.contains(&id), clash, cx))
            .collect();
        let selected_clash = self.selected.and_then(|id| self.items.iter().find(|i| i.id == id)).is_some_and(|i| clashes.contains(&i.code));

        let segment = |id: &'static str, label: SharedString, mode: Mode, on: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .px(px(12.))
                .py(px(5.))
                .rounded(px(8.))
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .cursor_pointer()
                .when(on, |d| d.bg(c(0x2a2b2c)).text_color(c(0xffffff)))
                .when(!on, |d| d.text_color(white_a(0.5)))
                .on_click(cx.listener(move |this, _, _, cx| this.set_mode(mode, cx)))
                .child(label)
        };
        let head = div()
            .flex_shrink_0()
            .p(px(16.))
            .pb(px(12.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .child(div().text_size(px(18.)).font_weight(FontWeight::BOLD).child(t::packs_import_title()))
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(px(12.))
                            .text_color(if count > self.room { c(DANGER) } else { white_a(0.5) })
                            .when(self.room != usize::MAX, |d| d.child(t::packs_import_count(count, self.room))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(10.))
                    .child(div().flex_1().min_w(px(180.)).px(px(10.)).py(px(7.)).rounded(px(10.)).border_1().border_color(white_a(0.12)).bg(c(0x030303)).child(self.name.clone()))
                    .child(
                        div()
                            .flex()
                            .p(px(3.))
                            .rounded(px(10.))
                            .bg(c(0x17181a))
                            .child(segment("import-fill", t::packs_import_fill(), Mode::Fill, self.mode == Mode::Fill, cx))
                            .child(segment("import-keep", t::packs_import_keep(), Mode::Keep, self.mode == Mode::Keep, cx)),
                    ),
            );

        let more = div()
            .id("import-more")
            .size(px(TILE - 8.))
            .mx(px(4.))
            .rounded(px(12.))
            .border(px(1.5))
            .border_dashed()
            .border_color(white_a(0.18))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|s| s.border_color(c(PRIMARY)))
            .on_click(cx.listener(|this, _, _, cx| this.pick_more(cx)))
            .child(svg().path("icons/plus-circle.svg").size(px(22.)).text_color(white_a(0.6)));
        let grid = div()
            .id("import-grid")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(12.))
            .pb(px(12.))
            .when(self.items.is_empty(), |d| {
                d.child(div().py(px(24.)).text_center().text_size(px(13.)).text_color(white_a(0.55)).child(if self.gathering > 0 { t::packs_import_reading() } else { t::packs_import_empty() }))
            })
            .child(div().flex().flex_wrap().justify_center().gap_x(px(4.)).gap_y(px(8.)).children(tiles).child(more));

        let mut notes: Vec<(SharedString, bool)> = Vec::new();
        if count > self.room {
            notes.push((t::packs_import_over(count - self.room), true));
        }
        if bad > 0 {
            notes.push((t::packs_import_left_out(bad), false));
        }
        if self.skipped > 0 {
            notes.push((t::packs_import_skipped(self.skipped), false));
        }
        if self.cut {
            notes.push((t::packs_import_cut(emojifit::MAX_FILES), false));
        }
        if self.bad_zips > 0 {
            notes.push((t::packs_import_bad_zip(), true));
        }
        let foot = div()
            .flex_shrink_0()
            .p(px(14.))
            .border_t_1()
            .border_color(c(crate::kit::MODAL_BORDER))
            .flex()
            .flex_wrap()
            .items_center()
            .justify_end()
            .gap(px(8.))
            .child(
                div()
                    .flex_1()
                    .min_w(px(160.))
                    .flex()
                    .flex_col()
                    .text_size(px(11.))
                    .children(notes.into_iter().map(|(n, bad)| div().text_color(if bad { c(DANGER) } else { white_a(0.5) }).child(n))),
            )
            .when(count > self.room, |d| d.child(dialog_button("import-trim", t::packs_import_trim(), false).on_click(cx.listener(|this, _, window, cx| this.trim_extras(window, cx)))))
            .child(dialog_button("import-cancel", t::dialog_cancel(), false).on_click(cx.listener(|_, _, _, cx| cx.emit(Done::Cancel))))
            .child(
                dialog_button("import-upload", t::packs_import_upload(count), true)
                    .when(!ready, |d| d.opacity(0.4).cursor_default())
                    .when(busy, |d| d.child(div().ml(px(8.)).child(crate::attachments::spinner(12., 2., 0.9, 0.28, gpui::black().opacity(0.2), gpui::black()))))
                    .flex()
                    .items_center()
                    .on_click(cx.listener(|this, _, _, cx| this.upload(cx))),
            );

        let card = modal_card()
            .id("import-card")
            .occlude()
            .overflow_hidden()
            .when(narrow, |d| d.size_full().rounded_none())
            .when(!narrow, |d| d.w(px(680.)).max_w(view.width - px(48.)).h(px(620.)).max_h(view.height - px(48.)))
            .text_color(c(0xffffff))
            .child(head)
            .child(grid)
            .child(self.inspector(selected_clash, cx))
            .child(foot);

        div()
            .id("pack-import")
            .track_focus(&self.focus)
            .occlude()
            .size_full()
            .bg(gpui::black().opacity(0.7))
            .flex()
            .items_center()
            .justify_center()
            .font_family(crate::theme::INTER)
            .drag_over::<ExternalPaths>(|s, _, _, _| s.bg(gpui::black().opacity(0.82)))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                cx.stop_propagation();
                this.add(paths.paths().to_vec(), cx);
            }))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                if e.keystroke.key == "escape" {
                    cx.stop_propagation();
                    match this.selected {
                        Some(_) => this.select(None, window, cx),
                        None => cx.emit(Done::Cancel),
                    }
                }
            }))
            .child(card)
    }
}
