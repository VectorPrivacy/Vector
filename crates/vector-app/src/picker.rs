//! The emoji picker (`PickerPanel.svelte`): search, the mode toggle, the section rail, and the
//! sections (search results, recently used, every emoji) as one virtual list, so the ~1,900
//! cells cost only the rows on screen. Kaomoji mode is `KaomojiGrid.svelte`; GIF mode is
//! `GifGrid.svelte` over `gifs.js`.

use crate::kit::Tipped as _;
use crate::lang::LangFonts as _;
use crate::t;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{AnyElement, App, Context, Entity, EventEmitter, FocusHandle, Focusable, FontWeight, IntoElement, ListAlignment, ListOffset, ListState, ParentElement, Render, ScrollHandle, SharedString, Styled, Window, div, list, prelude::*, px, svg};
use crate::pic::img;

use crate::composer::{CancelInput, InputChanged, Look, SendText, TextInput};
use gpui::AnimationExt;

use crate::backend::gifs::Gif;
use crate::emoji::{self, Emoji, Kaomoji};
use crate::theme::*;

const COLS: usize = 6;
const CELL: f32 = 42.;
const GAP: f32 = 4.;
/// Rows laid out past the grid's edge: each costs every cold open, and two cover a wheel step.
const OVERDRAW: f32 = 2. * (CELL + GAP);
const KAOMOJI_RECENTS: usize = 18;
const GIF_PAGE: usize = 12;
const GIF_GAP: f32 = 6.;
/// Two columns across the panel's 400px, less its 8px sides, 4px scrollbar room and the gap.
const GIF_SIDE: f32 = (400. - 16. - 4. - GIF_GAP) / 2.;
const GIF_TRENDING_TTL: std::time::Duration = std::time::Duration::from_secs(5 * 60);
const GIF_SEARCHES: usize = 10;
/// A pack grid's row stride, thumb and hover box (`pack-canvas.js`).
const PACK_ROW: f32 = 38.;
const PACK_THUMB: f32 = 28.;
const PACK_BOX: f32 = 34.;

/// What a grid cell's key sends: a favourite is keyed by its link, a listing's GIF by its id.
fn gif_link(key: &str) -> String {
    if key.contains("://") {
        key.to_string()
    } else {
        crate::backend::gifs::original_url(key)
    }
}

#[derive(Clone, PartialEq)]
enum GifPhase {
    Idle,
    Loading,
    Empty(String),
    Ready,
}

enum Preview {
    Loading,
    Ready(Arc<gpui::RenderImage>),
    Failed,
}

/// The GIF grid: the listing shown, its paging, and what has been fetched for it.
struct Gifs {
    phase: GifPhase,
    items: Vec<Gif>,
    /// The search shown; empty for trending.
    query: String,
    offset: usize,
    more: bool,
    loading_more: bool,
    /// Bumped by each new listing, so a slower earlier answer lands nowhere.
    seq: u64,
    trending: Option<(web_time::Instant, Vec<Gif>)>,
    searches: std::collections::VecDeque<(String, Vec<Gif>)>,
    previews: HashMap<String, Preview>,
    thumbs: HashMap<String, Option<Arc<gpui::RenderImage>>>,
    scroll: ScrollHandle,
    debounce: Option<gpui::Task<()>>,
    /// The Favourites folder is open.
    fav_open: bool,
    /// The favourite the folder tile previews this opening, and its small still.
    cover: Option<(String, Option<Arc<gpui::RenderImage>>)>,
    /// When the grid last changed shape: a cover over it fades off from then.
    veil_at: Option<web_time::Instant>,
    /// Whether the last paint carried the folder tile.
    tile_was: bool,
}

impl Default for Gifs {
    fn default() -> Self {
        Self {
            phase: GifPhase::Idle,
            items: Vec::new(),
            query: String::new(),
            offset: 0,
            more: false,
            loading_more: false,
            seq: 0,
            trending: None,
            searches: Default::default(),
            previews: HashMap::new(),
            thumbs: HashMap::new(),
            scroll: ScrollHandle::new(),
            debounce: None,
            fav_open: false,
            cover: None,
            veil_at: None,
            tile_was: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Section {
    Results,
    Recents,
    All,
    /// An equipped pack, by its place in `packs`.
    Pack(usize),
}

/// One custom emoji as the picker offers it.
#[derive(PartialEq)]
pub struct PackEmoji {
    /// The shortcode written between colons, `~N`-suffixed when packs collide.
    pub code: String,
    /// What the message carries.
    pub url: String,
    /// Where its picture is read from.
    pub src: String,
}

/// An equipped pack, in the rail's order.
#[derive(Clone, PartialEq)]
pub struct Pack {
    pub id: String,
    /// The `d` tag an edit republishes under.
    pub identifier: String,
    pub title: String,
    /// The logo as published.
    pub logo_url: Option<String>,
    /// The logo's source; none draws the title's first letter.
    pub logo: Option<String>,
    pub own: bool,
    /// Revoked (1) or missing (2): shown greyed with why, never offered.
    pub status: u8,
    pub emojis: Vec<Rc<PackEmoji>>,
    /// The theme's pinned pack: no Remove, and it moves as the `theme_slot` marker.
    pub theme: bool,
}

impl Pack {
    pub fn dead(&self) -> bool {
        matches!(self.status, 1 | 2)
    }

    /// `deadPackMessage`: picked by the id so it never shuffles between opens.
    fn dead_message(&self) -> SharedString {
        const REVOKED: [fn() -> SharedString; 3] = [t::picker_pack_revoked_1, t::picker_pack_revoked_2, t::picker_pack_revoked_3];
        const MISSING: [fn() -> SharedString; 3] = [t::picker_pack_missing_1, t::picker_pack_missing_2, t::picker_pack_missing_3];
        let h = self
            .id
            .encode_utf16()
            .fold(0u32, |h, c| h.wrapping_mul(31).wrapping_add(c as u32));
        (if self.status == 1 { REVOKED } else { MISSING })[h as usize % 3]()
    }
}

/// `_assignEmojiDisambig`: a shortcode live packs use with different pictures becomes
/// `code~N`, numbered by the sorted URLs, as the send resolver numbers them.
pub fn packs_from_core(
    packs: Vec<vector_core::emoji_packs::EmojiPack>,
    src: impl Fn(&str) -> String,
) -> Vec<Pack> {
    let mut urls: HashMap<&str, Vec<&str>> = HashMap::new();
    for p in packs.iter().filter(|p| !matches!(p.status, 1 | 2)) {
        for e in &p.emojis {
            let v = urls.entry(e.shortcode.as_str()).or_default();
            if !v.contains(&e.url.as_str()) {
                v.push(&e.url);
            }
        }
    }
    for v in urls.values_mut() {
        v.sort_unstable();
    }
    let code = |shortcode: &str, url: &str| match urls.get(shortcode) {
        Some(v) if v.len() > 1 => v
            .iter()
            .position(|u| *u == url)
            .map_or(shortcode.to_string(), |i| format!("{shortcode}~{}", i + 1)),
        _ => shortcode.to_string(),
    };
    packs
        .iter()
        .map(|p| Pack {
            id: p.id.clone(),
            identifier: p.identifier.clone(),
            logo_url: (!p.image_url.is_empty()).then(|| p.image_url.clone()),
            title: crate::kit::one_line(if p.title.is_empty() { &p.identifier } else { &p.title }).into_owned(),
            logo: (!p.image_url.is_empty()).then(|| src(&p.image_url)),
            own: p.is_own,
            status: p.status,
            theme: false,
            emojis: p
                .emojis
                .iter()
                .map(|e| {
                    Rc::new(PackEmoji {
                        code: code(&e.shortcode, &e.url),
                        url: e.url.clone(),
                        src: src(&e.url),
                    })
                })
                .collect(),
        })
        .collect()
}

#[derive(Clone)]
pub enum Cell {
    Stock(&'static Emoji),
    Custom(Rc<PackEmoji>),
}

impl Section {
    /// For element ids.
    fn id(self) -> &'static str {
        match self {
            Section::Results => "results",
            Section::Recents => "recents",
            Section::All => "all",
            Section::Pack(_) => "",
        }
    }

    fn title(self) -> SharedString {
        match self {
            Section::Recents => t::picker_recently_used(),
            Section::All => t::picker_emojis(),
            Section::Results | Section::Pack(_) => SharedString::default(),
        }
    }

    fn icon(self) -> Option<&'static str> {
        match self {
            Section::Results | Section::Pack(_) => None,
            Section::Recents => Some("icons/clock.svg"),
            Section::All => Some("icons/smile-face.svg"),
        }
    }
}

enum Item {
    Header(Section),
    Row {
        cells: Vec<Cell>,
        last: bool,
    },
    /// A pack's grid row: 38px, the thumbs at 28.
    PackRow {
        cells: Vec<Rc<PackEmoji>>,
        last: bool,
    },
    /// A dead pack's grid, under its notice.
    Dead(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Emoji,
    Gif,
    Kaomoji,
}

/// A pick: the emoji, and whether Shift kept the panel open.
pub struct Picked(pub String, pub bool);
/// A custom emoji: its code, its picture, and whether Shift kept the panel open.
pub struct PickedCustom(pub String, pub String, pub bool);
/// A dead pack's Remove Pack.
pub struct RemovePack(pub String);
/// A GIF's context menu, at the pointer: the URL a pick would send.
pub struct GifMenu(pub String, pub gpui::Point<gpui::Pixels>);
/// A custom emoji's context menu, at the pointer: its shortcode and URL.
pub struct EmojiMenu(pub String, pub String, pub gpui::Point<gpui::Pixels>);
/// A pack tab or header's context menu, at the pointer.
pub struct PackMenu(pub String, pub bool, pub bool, pub gpui::Point<gpui::Pixels>);
/// The rail's new order, as `reorder_emoji_packs` takes it.
pub struct ReorderPacks(pub Vec<String>);

/// A pack tab in flight, by its place in the rail.
#[derive(Clone, Copy)]
struct PackDrag(usize);

/// `.emoji-pack-tab-ghost`: the tab, shrunk and lifted, centred on the pointer.
struct TabGhost {
    logo: Option<String>,
    letter: String,
    media: MediaRef,
    grab: gpui::Point<gpui::Pixels>,
}

impl Render for TabGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let size = 30. * 0.85;
        let face = match &self.logo {
            Some(src) => {
                let state = self.media.as_ref().map(|(m, _)| m.borrow_mut().custom(src, true));
                thumb_of(state, size)
            }
            None => letter_plate(&self.letter, 28. * 0.85, 13. * 0.85),
        };
        div()
            .lang_fonts()
            .ml(self.grab.x - px(size / 2.))
            .mt(self.grab.y - px(size / 2.))
            .size(px(size))
            .rounded_full()
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .opacity(0.9)
            .shadow(vec![gpui::BoxShadow {
                color: ca(0, 0, 0, 0.55),
                offset: gpui::point(px(0.), px(8.)),
                blur_radius: px(20.),
                spread_radius: px(0.),
                inset: false,
            }])
            .child(face)
    }
}

/// `.emoji-pack-tab-letter-plate`: a pack with no logo, by its title's first letter.
fn letter_plate(letter: &str, size: f32, text: f32) -> AnyElement {
    div()
        .size(px(size))
        .rounded(px(4.))
        .bg(c(0x2a2a2a))
        .flex()
        .items_center()
        .justify_center()
        .font_family(INTER)
        .text_size(px(text))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(0xffffff))
        .child(letter.to_string())
        .into_any_element()
}

/// The rail's drag: the tab lifted, where it would land, and the edge scroll.
#[derive(Default)]
struct RailDrag {
    from: Option<usize>,
    /// The tab the marker sits on, and whether above it.
    drop: Option<(usize, bool)>,
    /// Each tab's vertical extent, as last laid out.
    tabs: Vec<(f32, f32)>,
    y: f32,
    /// Pixels a frame the rail scrolls while the pointer holds an edge.
    edge: f32,
}

impl RailDrag {
    /// `nearestByCentre` on the y axis.
    fn resolve(&mut self) {
        self.drop = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(_, (t, b))| b > t)
            .min_by(|a, b| {
                let d = |(t, b): &(f32, f32)| (self.y - (t + b) / 2.).abs();
                d(a.1).total_cmp(&d(b.1))
            })
            .map(|(i, (t, b))| (i, self.y < (t + b) / 2.));
    }
}
/// A kaomoji, typed as text; Shift keeps the panel open. Carries the new recents to keep.
pub struct PickedText(pub String, pub bool, pub Vec<String>);
/// A GIF, as the URL its message carries.
pub struct PickedGif(pub String);
pub struct Dismissed;

pub struct EmojiPicker {
    /// `.emoji-grid`'s columns: five on a phone of 380px or less.
    cols: usize,
    search: Entity<TextInput>,
    query: String,
    used: Rc<HashMap<String, f64>>,
    items: Rc<Vec<Item>>,
    starts: Vec<(Section, usize)>,
    list: ListState,
    collapsed: HashSet<Section>,
    pub mode: Mode,
    /// Reactions take one emoji: no kaomoji.
    pub reaction: bool,
    /// The status dialog's panel: emoji and kaomoji only.
    pub no_gifs: bool,
    /// Opened over a game: its picks go to the game overlay's composer, not the window's.
    pub for_overlay: bool,
    /// Drawn ahead of the tap that opens it, whose own press lands outside it.
    pub unseen: bool,
    kaomoji_list: ScrollHandle,
    kaomoji_strip: ScrollHandle,
    /// The category the kaomoji list is scrolled to.
    kaomoji_at: usize,
    kaomoji_recents: Vec<String>,
    gifs: Gifs,
    packs: Rc<Vec<Pack>>,
    custom_map: std::cell::RefCell<(Rc<Vec<Pack>>, Rc<std::collections::HashMap<String, String>>)>,
    media: Option<(Rc<std::cell::RefCell<crate::media::Media>>, bool)>,
    creator: Option<creator::Creator>,
    overlays: creator::Overlays,
    rail: ScrollHandle,
    /// The section the rail last saw, and whether it's still easing its tab into view.
    rail_seen: Option<Section>,
    rail_chase: bool,
    /// The rail's marker: the tab it left, the tab it shows, and when it moved.
    marker: (Option<Section>, Option<Section>, Option<web_time::Instant>),
    rail_drag: RailDrag,
    ring: ring::Ring,
}

#[path = "pickerring.rs"]
mod ring;
pub use ring::open as open_panel;
use ring::{Spot, ringed};

#[path = "packcreator.rs"]
mod creator;
pub use creator::{CellMenu, CropFor, ImportFor, ShowAgain};

impl EventEmitter<CropFor> for EmojiPicker {}
impl EventEmitter<CellMenu> for EmojiPicker {}
impl EventEmitter<ImportFor> for EmojiPicker {}
impl EventEmitter<ShowAgain> for EmojiPicker {}

impl EventEmitter<Picked> for EmojiPicker {}
impl EventEmitter<PickedCustom> for EmojiPicker {}
impl EventEmitter<RemovePack> for EmojiPicker {}
impl EventEmitter<PackMenu> for EmojiPicker {}
impl EventEmitter<ReorderPacks> for EmojiPicker {}
impl EventEmitter<PickedGif> for EmojiPicker {}
impl EventEmitter<GifMenu> for EmojiPicker {}
impl EventEmitter<EmojiMenu> for EmojiPicker {}
impl EventEmitter<PickedText> for EmojiPicker {}
impl EventEmitter<Dismissed> for EmojiPicker {}

impl Focusable for EmojiPicker {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.search.read(cx).focus_handle(cx)
    }
}

impl EmojiPicker {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let look = Look {
            family: INTER,
            weight: FontWeight::MEDIUM,
            size: px(16.),
            line_height: px(19.),
            color: c(0xffffff),
            placeholder: c(0x757575),
            ..Default::default()
        };
        let search = cx.new(|cx| {
            TextInput::localised(t::picker_search_emojis, cx)
                .with_look(look)
                .submit_empty()
                .submit_empty()
        });
        cx.subscribe(&search, |this, input, _: &InputChanged, cx| {
            let text = input.read(cx).text().to_string();
            if this.mode == Mode::Gif {
                this.gif_search_later(text, cx);
                this.ring_home();
                return;
            }
            this.query = text.trim().to_string();
            this.rebuild_top();
            this.ring_home();
            cx.notify();
        })
        .detach();
        cx.subscribe(&search, |_, _, _: &CancelInput, cx| cx.emit(Dismissed))
            .detach();
        cx.subscribe(&search, |this, _, _: &SendText, cx| this.pick_first(cx))
            .detach();
        let mut this = Self {
            search,
            query: String::new(),
            used: Rc::default(),
            items: Rc::default(),
            starts: Vec::new(),
            list: ListState::new(0, ListAlignment::Top, px(OVERDRAW)),
            collapsed: HashSet::new(),
            mode: Mode::Emoji,
            reaction: false,
            no_gifs: false,
            for_overlay: false,
            unseen: false,
            cols: COLS,
            kaomoji_list: ScrollHandle::new(),
            kaomoji_strip: ScrollHandle::new(),
            kaomoji_at: 0,
            kaomoji_recents: Vec::new(),
            gifs: Gifs::default(),
            packs: Rc::default(),
            custom_map: Default::default(),
            media: None,
            creator: None,
            overlays: Default::default(),
            rail: ScrollHandle::new(),
            rail_seen: None,
            rail_chase: false,
            marker: (None, None, None),
            rail_drag: RailDrag::default(),
            ring: Default::default(),
        };
        this.rebuild();
        this
    }

    /// Opened afresh: an empty search and the top of the list, ranked by the usage it last knew.
    pub fn reset(
        &mut self,
        reaction: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.reaction = reaction;
        self.no_gifs = false;
        self.for_overlay = false;
        self.set_mode(Mode::Emoji, cx);
        self.search.update(cx, |s, cx| s.clear(window, cx));
        self.query.clear();
        self.collapsed.retain(|s| !matches!(s, Section::Pack(_)));
        self.rebuild_top();
        cx.notify();
    }

    /// Opens it to the user: until then it may be drawn unseen, deaf to presses outside it.
    pub fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.unseen = false;
        window.move_focus(Some(&self.search.read(cx).focus_handle(cx)), cx);
        self.ring_opened(window, cx);
        cx.notify();
    }

    pub fn set_usage(&mut self, used: HashMap<String, f64>, cx: &mut Context<Self>) {
        // Every score fades alike, so only a new order changes what shows.
        let same = ranking(&self.used) == ranking(&used);
        self.used = Rc::new(used);
        if !same {
            self.rebuild();
            cx.notify();
        }
    }

    /// Where the packs' pictures come from; `live` reads them through the backend.
    pub fn set_media(&mut self, media: Rc<std::cell::RefCell<crate::media::Media>>, live: bool) {
        self.media = Some((media, live));
    }

    pub fn pack_count(&self) -> usize {
        self.packs.len()
    }

    pub fn set_packs(&mut self, packs: Vec<Pack>, cx: &mut Context<Self>) {
        // Read again at every opening, and nearly always the same.
        if *self.packs == packs {
            return;
        }
        self.packs = Rc::new(packs);
        self.collapsed.retain(|s| !matches!(s, Section::Pack(_)));
        self.rebuild();
        cx.notify();
    }

    /// `extractMessageEmojis`' custom half: each distinct `:code:` a live pack names.
    /// Every live pack emoji by shortcode, rebuilt only when the packs change.
    pub fn custom_map(&self, store: &crate::data::Store) -> Rc<std::collections::HashMap<String, String>> {
        let mut cache = self.custom_map.borrow_mut();
        if !Rc::ptr_eq(&cache.0, &self.packs) {
            let map = self
                .packs
                .iter()
                .filter(|p| !p.dead())
                .flat_map(|p| p.emojis.iter())
                .map(|e| (e.code.clone(), crate::timeline::emoji_source(store, &e.url)))
                .collect();
            *cache = (self.packs.clone(), Rc::new(map));
        }
        cache.1.clone()
    }

    pub fn customs_in(&self, text: &str) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        for (a, b) in crate::markdown::shortcodes(text) {
            let code = text[a..b].trim_matches(':').to_string();
            if out.iter().any(|(c, _)| *c == code) {
                continue;
            }
            if let Some(e) = self
                .packs
                .iter()
                .filter(|p| !p.dead())
                .flat_map(|p| p.emojis.iter())
                .find(|e| e.code == code)
            {
                out.push((code, e.url.clone()));
            }
        }
        out
    }

    pub fn set_kaomoji_recents(&mut self, recents: Vec<String>, cx: &mut Context<Self>) {
        let recents = recents.into_iter().filter(|f| emoji::kaomoji(f).is_some()).take(KAOMOJI_RECENTS).collect();
        if self.kaomoji_recents != recents {
            self.kaomoji_recents = recents;
            cx.notify();
        }
    }

    fn set_mode(&mut self, mode: Mode, cx: &mut Context<Self>) {
        self.mode = mode;
        let placeholder: fn() -> gpui::SharedString = match mode {
            Mode::Emoji => t::picker_search_emojis,
            Mode::Gif => t::picker_search_gifs,
            Mode::Kaomoji => t::picker_search_kaomoji,
        };
        self.search
            .update(cx, |s, cx| s.set_localised_placeholder(placeholder, cx));
        if mode == Mode::Gif {
            let text = self.search.read(cx).text().trim().to_string();
            if self.gifs.phase == GifPhase::Idle || text != self.gifs.query {
                self.gif_list(text, cx);
            }
        } else {
            // Emoji and kaomoji share one query: what's typed carries across.
            let text = self.search.read(cx).text().trim().to_string();
            if text != self.query {
                self.query = text;
                self.rebuild_top();
            }
        }
        cx.notify();
    }

    /// The open picker warms the trending page, so GIF mode shows it at once.
    pub fn prefetch_gifs(&mut self, cx: &mut Context<Self>) {
        self.pick_cover(cx);
        if self
            .gifs
            .trending
            .as_ref()
            .is_some_and(|(at, _)| at.elapsed() < GIF_TRENDING_TTL)
        {
            return;
        }
        let rx = crate::backend::run(crate::backend::gifs::listing(
            crate::backend::gifs::trending(0, GIF_PAGE),
        ));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(gifs)) = rx.await else { return };
            if gifs.is_empty() {
                return;
            }
            this.update(cx, |this, _| {
                this.gifs.trending = Some((web_time::Instant::now(), gifs))
            })
            .ok();
        })
        .detach();
    }

    fn gif_search_later(&mut self, text: String, cx: &mut Context<Self>) {
        self.gifs.fav_open = false;
        self.gifs.debounce = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(300))
                .await;
            this.update(cx, |this, cx| this.gif_list(text.trim().to_string(), cx))
                .ok();
        }));
    }

    /// The first page of trending (an empty query) or of a search, from cache when it has one.
    fn gif_list(&mut self, query: String, cx: &mut Context<Self>) {
        let g = &mut self.gifs;
        g.seq += 1;
        g.query = query.clone();
        g.offset = 0;
        g.more = true;
        g.loading_more = false;
        g.scroll.set_offset(gpui::point(px(0.), px(0.)));
        let key = query.to_lowercase();
        let cached = if query.is_empty() {
            g.trending
                .as_ref()
                .filter(|(at, _)| at.elapsed() < GIF_TRENDING_TTL)
                .map(|(_, v)| v.clone())
        } else {
            g.searches
                .iter()
                .position(|(k, _)| *k == key)
                .and_then(|i| g.searches.remove(i))
                .map(|(k, v)| {
                    g.searches.push_back((k, v.clone()));
                    v
                })
        };
        if let Some(items) = cached {
            g.more = items.len() >= GIF_PAGE;
            g.offset = items.len();
            g.items = items;
            g.phase = GifPhase::Ready;
            cx.notify();
            return;
        }
        g.phase = GifPhase::Loading;
        g.items.clear();
        let seq = g.seq;
        let q = if query.is_empty() {
            crate::backend::gifs::trending(0, GIF_PAGE)
        } else {
            crate::backend::gifs::search(&query, 0, GIF_PAGE)
        };
        let rx = crate::backend::run(crate::backend::gifs::listing(q));
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err(String::new()));
            this.update(cx, |this, cx| {
                let g = &mut this.gifs;
                if g.seq != seq {
                    return;
                }
                match result {
                    Ok(items) if !items.is_empty() => {
                        if query.is_empty() {
                            g.trending = Some((web_time::Instant::now(), items.clone()));
                        } else {
                            if g.searches.len() >= GIF_SEARCHES {
                                g.searches.pop_front();
                            }
                            g.searches.push_back((key, items.clone()));
                        }
                        g.more = items.len() >= GIF_PAGE;
                        g.offset = items.len();
                        g.items = items;
                        g.phase = GifPhase::Ready;
                    }
                    Ok(_) => {
                        g.more = false;
                        g.phase = GifPhase::Empty(if query.is_empty() {
                            t::picker_gifs_no_trending().into()
                        } else {
                            let shown: String = query.chars().take(32).collect();
                            let ellipsis = if query.chars().count() > 32 {
                                "..."
                            } else {
                                ""
                            };
                            t::picker_gifs_none(format!("{shown}{ellipsis}")).into()
                        });
                    }
                    Err(_) => {
                        g.more = false;
                        g.phase = GifPhase::Empty(if query.is_empty() {
                            t::picker_gifs_failed().into()
                        } else {
                            t::picker_gifs_search_failed().into()
                        });
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn gif_more(&mut self, cx: &mut Context<Self>) {
        let g = &mut self.gifs;
        if g.loading_more || !g.more || g.phase != GifPhase::Ready {
            return;
        }
        g.loading_more = true;
        let (seq, offset) = (g.seq, g.offset);
        let q = if g.query.is_empty() {
            crate::backend::gifs::trending(offset, GIF_PAGE)
        } else {
            crate::backend::gifs::search(&g.query, offset, GIF_PAGE)
        };
        let rx = crate::backend::run(crate::backend::gifs::listing(q));
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err(String::new()));
            this.update(cx, |this, cx| {
                let g = &mut this.gifs;
                if g.seq != seq {
                    return;
                }
                g.loading_more = false;
                match result {
                    Ok(items) if !items.is_empty() => {
                        g.more = items.len() >= GIF_PAGE;
                        g.offset += items.len();
                        g.items.extend(items);
                    }
                    _ => g.more = false,
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// A random favourite for the folder tile, drawn from a small still: the GPU stretches it soft.
    fn pick_cover(&mut self, cx: &mut Context<Self>) {
        let entries = crate::gifstar::entries();
        if entries.is_empty() {
            self.gifs.cover = None;
            return;
        }
        let url = entries[vector_core::clock::now_ms() as usize % entries.len()].url.clone();
        self.gifs.cover = Some((url.clone(), None));
        let rx = crate::backend::run(crate::backend::gifs::preview(url.clone()));
        cx.spawn(async move |this, cx| {
            let Some(bytes) = rx.await.ok().flatten() else { return };
            let image = cx
                .background_executor()
                .spawn(async move { crate::media::decode_gif_veil(&bytes, 24) })
                .await;
            this.update(cx, |this, cx| {
                if let Some((u, slot)) = &mut this.gifs.cover
                    && *u == url
                {
                    *slot = image.map(Arc::new);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// The grid is about to change shape: a cover fades off it.
    fn gif_veil(&mut self) {
        self.gifs.veil_at = Some(web_time::Instant::now());
    }

    fn gif_preview(&mut self, id: &str, side: u32, cx: &mut Context<Self>) {
        if self.gifs.previews.contains_key(id) {
            return;
        }
        self.gifs.previews.insert(id.to_string(), Preview::Loading);
        let rx = crate::backend::run(crate::backend::gifs::preview(id.to_string()));
        let id = id.to_string();
        cx.spawn(async move |this, cx| {
            let bytes = rx.await.ok().flatten();
            let image = match bytes {
                Some(b) => {
                    cx.background_executor()
                        .spawn(async move { crate::media::decode_gif_cover(&b, side) })
                        .await
                }
                None => None,
            };
            this.update(cx, |this, cx| {
                this.gifs.previews.insert(
                    id,
                    image.map_or(Preview::Failed, |i| Preview::Ready(Arc::new(i))),
                );
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn gif_body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let side = GIF_SIDE;
        let device = (side * window.scale_factor()).round() as u32;
        let pitch = side + GIF_GAP;
        let skeleton = |i: usize| {
            div()
                .id(SharedString::from(format!("gif-skel-{i}")))
                .h(px(side))
                .rounded(px(8.))
                .bg(c(0x1a1a1a))
                .with_animation(
                    SharedString::from(format!("gif-skel-a-{i}")),
                    gpui::Animation::new(std::time::Duration::from_millis(1500)).repeat(),
                    |d, t| {
                        let wave = (1. - (t * 2. - 1.0f32).abs()).max(0.);
                        let v = 0x1a as f32 + (0x25 - 0x1a) as f32 * wave;
                        d.bg(gpui::rgb(((v as u32) << 16) | ((v as u32) << 8) | v as u32))
                    },
                )
        };
        let grid = |cells: Vec<AnyElement>| {
            let mut rows = div().flex().flex_col().gap(px(GIF_GAP));
            let mut it = cells.into_iter().peekable();
            while it.peek().is_some() {
                let a = it.next().unwrap();
                let b = it.next().unwrap_or_else(|| div().into_any_element());
                rows = rows.child(
                    div()
                        .flex()
                        .gap(px(GIF_GAP))
                        .child(div().flex_1().min_w_0().child(a))
                        .child(div().flex_1().min_w_0().child(b)),
                );
            }
            rows
        };
        if self.gifs.fav_open && crate::gifstar::count() == 0 {
            self.gifs.fav_open = false;
            self.gif_veil();
        }
        let tile = self.gif_tile();
        if tile != self.gifs.tile_was {
            self.gifs.tile_was = tile;
            self.gif_veil();
            if tile && !self.gifs.cover.as_ref().is_some_and(|(u, _)| crate::gifstar::is_fav(u)) {
                self.pick_cover(cx);
            }
        }
        let phase = if self.gifs.fav_open { GifPhase::Ready } else { self.gifs.phase.clone() };
        let content: AnyElement = match phase {
            GifPhase::Idle | GifPhase::Loading => grid(
                (0..GIF_PAGE)
                    .map(|i| skeleton(i).into_any_element())
                    .collect(),
            )
            .into_any_element(),
            GifPhase::Empty(message) => div()
                .min_h(px(150.))
                .p(px(20.))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .text_size(px(13.))
                .text_color(white_a(0.4))
                .child(
                    svg()
                        .path("icons/image.svg")
                        .size(px(32.))
                        .text_color(white_a(0.2)),
                )
                .child(message)
                .into_any_element(),
            GifPhase::Ready => {
                let folder = self.gifs.fav_open;
                let view = self.gifs.scroll.bounds().size.height.max(px(280.));
                let top = -self.gifs.scroll.offset().y;
                let reach = ((f32::from(top + view) + 200.) / pitch).ceil() as usize * 2;
                let items: Vec<Gif> = if folder {
                    crate::gifstar::entries()
                        .into_iter()
                        .map(|e| Gif { id: e.url, title: String::new(), thumbhash: e.th })
                        .collect()
                } else {
                    self.gifs.items.clone()
                };
                let wanted: Vec<String> = items.iter().take(reach).map(|g| g.id.clone()).collect();
                for id in wanted {
                    self.gif_preview(&id, device, cx);
                }
                let mut cells = Vec::with_capacity(items.len() + GIF_PAGE);
                if !folder && self.gifs.query.is_empty() && crate::gifstar::count() > 0 {
                    let el = self.gif_folder_tile(side, cx);
                    cells.push(self.gif_ringed(el, 0));
                }
                for gif in items {
                    let el = self.gif_cell(gif, side, cx);
                    cells.push(self.gif_ringed(el, cells.len()));
                }
                if folder {
                    return self.gif_frame(grid(cells).into_any_element(), true, window, cx);
                }
                if self.gifs.loading_more {
                    cells.extend((0..GIF_PAGE).map(|i| skeleton(100 + i).into_any_element()));
                }
                // Within 100px of the end fetches the next page.
                let max = self.gifs.scroll.max_offset().y;
                if max > px(0.) && max - top < px(100.) {
                    let me = cx.entity().downgrade();
                    cx.defer(move |cx| {
                        me.update(cx, |this, cx| this.gif_more(cx)).ok();
                    });
                }
                grid(cells).into_any_element()
            }
        };
        self.gif_frame(content, false, window, cx)
    }

    fn gif_ringed(&self, el: AnyElement, i: usize) -> AnyElement {
        if self.ring.at != Some(Spot::Gif(i)) {
            return el;
        }
        let edge = div().absolute().inset_0().rounded(px(8.)).border_2().border_color(c(crate::theme::ACCENT));
        div().relative().child(el).child(edge).into_any_element()
    }

    /// The scrolling grid, under the folder's back bar while it is open.
    fn gif_frame(&mut self, content: AnyElement, folder: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let veil = self.gifs.veil_at.and_then(|at| {
            let t = at.elapsed().as_secs_f32() / 0.24;
            if t >= 1. {
                return None;
            }
            window.request_slide_frame();
            Some(div().absolute().inset_0().bg(c(0x0a0a0a).opacity(1. - t * t * (3. - 2. * t))))
        });
        let bar = folder.then(|| {
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .h(px(36.))
                .child(
                    div()
                        .id("gif-fav-back")
                        .size(px(28.))
                        .rounded(px(8.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(|s| s.bg(white_a(0.1)))
                        .tip(t::picker_gifs_back())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.gif_folder(false, cx)
                        }))
                        .child(svg().path("icons/chevron-left.svg").size(px(16.)).text_color(white_a(0.8))),
                )
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(white_a(0.9))
                        .child(t::picker_gifs_favourites()),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(white_a(0.4))
                        .child(t::picker_gifs_favourites_count(crate::gifstar::count() as u64)),
                )
        });
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .px(px(8.))
            .pb(px(8.))
            .bg(c(0x0a0a0a))
            .relative()
            .children(bar)
            .child(
                div()
                    .id("gif-grid")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.gifs.scroll)
                    .pr(px(4.))
                    .child(content),
            )
            .children(veil)
            .into_any_element()
    }

    /// The first box of the trending grid while favourites exist: opens them. A soft still of
    /// one favourite sits under a grey cover in the box's own colour.
    fn gif_folder_tile(&mut self, side: f32, cx: &mut Context<Self>) -> AnyElement {
        let still = self.gifs.cover.as_ref().and_then(|(_, i)| i.clone());
        div()
            .id("gif-fav-folder")
            .relative()
            .w_full()
            .h(px(side))
            .rounded(px(8.))
            .overflow_hidden()
            .bg(c(0x1a1a1a))
            .border_2()
            .border_color(gpui::transparent_black())
            .hover(|s| s.border_color(c(PRIMARY)))
            .active(|s| s.border_color(c(PRIMARY)).opacity(0.8))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.gif_folder(true, cx)
            }))
            .children(still.map(|i| {
                img(i).absolute().inset_0().size_full().object_fit(gpui::ObjectFit::Cover)
            }))
            .child(div().absolute().inset_0().bg(c(0x1a1a1a).opacity(0.72)))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(white_a(0.92))
                            .child(t::picker_gifs_favourites()),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(white_a(0.55))
                            .child(t::picker_gifs_favourites_count(crate::gifstar::count() as u64)),
                    ),
            )
            .into_any_element()
    }

    /// One GIF's box: its picture, the star on its corner, a click to send, a right-click for its menu.
    fn gif_cell(&mut self, gif: Gif, side: f32, cx: &mut Context<Self>) -> AnyElement {
        let thumb = match &gif.thumbhash {
            Some(h) => self
                .gifs
                .thumbs
                .entry(gif.id.clone())
                .or_insert_with(|| crate::media::decode_thumbhash(h).map(Arc::new))
                .clone(),
            None => None,
        };
        let inner: AnyElement = match self.gifs.previews.get(&gif.id) {
            Some(Preview::Ready(image)) => img(image.clone())
                .absolute()
                .inset_0()
                .size_full()
                .object_fit(gpui::ObjectFit::Cover)
                .into_any_element(),
            Some(Preview::Failed) => div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(svg().path("icons/image.svg").size(px(24.)).text_color(white_a(0.3)))
                .into_any_element(),
            _ => div()
                .size_full()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .children(thumb.map(|t| {
                    img(t)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(gpui::ObjectFit::Cover)
                }))
                .child(crate::attachments::spinner(24., 2., 0.8, 0.25, white_a(0.1), c(PRIMARY)))
                .into_any_element(),
        };
        let id = gif.id.clone();
        let group = SharedString::from(format!("gifcell-{}", gif.id));
        let me = cx.entity().downgrade();
        let faved: Rc<dyn Fn(&mut Window, &mut App)> = Rc::new(move |_, cx| {
            me.update(cx, |_, cx| cx.notify()).ok();
        });
        div()
            .id(SharedString::from(format!("gif-{}", gif.id)))
            .group(group.clone())
            .relative()
            .w_full()
            .h(px(side))
            .rounded(px(8.))
            .overflow_hidden()
            .bg(c(0x1a1a1a))
            .border_2()
            .border_color(gpui::transparent_black())
            .hover(|s| s.border_color(c(PRIMARY)))
            .active(|s| s.border_color(c(PRIMARY)).opacity(0.8))
            .cursor_pointer()
            .on_mouse_down(
                gpui::MouseButton::Right,
                cx.listener({
                    let id = id.clone();
                    move |_, ev: &gpui::MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        cx.emit(GifMenu(gif_link(&id), ev.position))
                    }
                }),
            )
            .on_click(cx.listener({
                let id = id.clone();
                move |_, _, _, cx| cx.emit(PickedGif(gif_link(&id)))
            }))
            .child(inner)
            .child({
                let link = gif_link(&id);
                let vis = if crate::gifstar::is_fav(&link) { crate::gifstar::Vis::Always } else { crate::gifstar::Vis::Group(group) };
                crate::gifstar::star(&link, vis, (0, 0), gif.thumbhash.clone(), faved)
            })
            .into_any_element()
    }

    fn pick_kaomoji(&mut self, face: &'static str, shift: bool, cx: &mut Context<Self>) {
        self.kaomoji_recents.retain(|f| f != face);
        self.kaomoji_recents.insert(0, face.to_string());
        self.kaomoji_recents.truncate(KAOMOJI_RECENTS);
        cx.emit(PickedText(
            face.to_string(),
            shift,
            self.kaomoji_recents.clone(),
        ));
        cx.notify();
    }

    /// Enter in the search: the first result, or the first recent.
    fn pick_first(&mut self, cx: &mut Context<Self>) {
        if self.ring.at.is_some() {
            return self.ring_press(cx);
        }
        match self.mode {
            Mode::Emoji => {
                let first = self.items.iter().find_map(|i| match i {
                    Item::Row { cells, .. } => cells.first().cloned(),
                    Item::PackRow { cells, .. } => cells.first().cloned().map(Cell::Custom),
                    Item::Header(_) | Item::Dead(_) => None,
                });
                match first {
                    Some(Cell::Stock(e)) => cx.emit(Picked(e.emoji.to_string(), false)),
                    Some(Cell::Custom(e)) => {
                        cx.emit(PickedCustom(e.code.clone(), e.url.clone(), false))
                    }
                    None => {}
                }
            }
            Mode::Kaomoji => {
                let first = if self.query.is_empty() {
                    self.kaomoji_recents
                        .first()
                        .and_then(|f| emoji::kaomoji(f))
                        .or_else(|| emoji::KAOMOJI.first().and_then(|c| c.items.first()))
                } else {
                    emoji::search_kaomoji(&self.query).into_iter().next()
                };
                if let Some(k) = first {
                    self.pick_kaomoji(k.face, false, cx);
                }
            }
            Mode::Gif => {
                if let Some(g) = self
                    .gifs
                    .items
                    .first()
                    .filter(|_| self.gifs.phase == GifPhase::Ready)
                {
                    cx.emit(PickedGif(gif_link(&g.id)));
                }
            }
        }
    }

    fn kaomoji_item(&self, k: &'static Kaomoji, spot: Spot, cx: &mut Context<Self>) -> AnyElement {
        let on = self.ring.at == Some(spot);
        div()
            .id(SharedString::from(format!("kao-{}", k.face)))
            .px(px(10.))
            .py(px(6.))
            .rounded(px(8.))
            .max_w_full()
            .overflow_hidden()
            .bg(white_a(0.05))
            .hover(|s| s.bg(white_a(0.12)))
            .active(|s| s.bg(white_a(0.2)))
            .cursor_pointer()
            .text_color(white_a(0.9))
            .whitespace_nowrap()
            .text_ellipsis()
            .tip(k.name)
            .on_click(cx.listener(move |this, ev: &gpui::ClickEvent, _, cx| {
                this.pick_kaomoji(k.face, ev.modifiers().shift, cx)
            }))
            .child(k.face)
            .relative()
            .when(on, |d| d.child(ringed(div().absolute().inset_0().rounded(px(8.)), true)))
            .into_any_element()
    }

    fn kaomoji_body(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let drawn = self.ring.faces.clone();
        drawn.borrow_mut().clear();
        let items = |this: &Self, group: usize, faces: Vec<&'static Kaomoji>, cx: &mut Context<Self>| {
            let drawn = drawn.clone();
            div()
                .flex()
                .flex_wrap()
                .gap(px(6.))
                .on_children_prepainted(move |at, _, _| {
                    let mut drawn = drawn.borrow_mut();
                    if drawn.len() <= group {
                        drawn.resize(group + 1, Vec::new());
                    }
                    drawn[group] = at;
                })
                .children(faces.into_iter().enumerate().map(|(i, k)| this.kaomoji_item(k, Spot::Face(group, i), cx)))
                // A recent face is listed again under its category: each group is its own id space.
                .id(("kao-group", group))
                .into_any_element()
        };
        let header = |icon: Option<&'static str>, title: SharedString| {
            div()
                .pt(px(8.))
                .pb(px(4.))
                .flex()
                .items_center()
                .font_family(INTER)
                .text_size(px(14.))
                .line_height(px(24.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(c(0xffffff))
                .children(icon.map(|i| {
                    svg()
                        .path(i)
                        .size(px(18.))
                        .mr(px(8.))
                        .text_color(c(0xffffff))
                }))
                .child(title)
        };
        let mut list = div()
            .id("kaomoji-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.kaomoji_list)
            .px(px(8.))
            .pb(px(8.))
            .font_family(".SystemUIFont")
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(14.))
            .line_height(px(14. * 1.3));
        let mut faces = self.faces().into_iter().enumerate();
        let mut strip = None;
        if !self.query.is_empty() {
            let hits = faces.next().map(|f| f.1).unwrap_or_default();
            list = list.child(if hits.is_empty() {
                div()
                    .py(px(24.))
                    .px(px(8.))
                    .flex()
                    .justify_center()
                    .font_family(INTER)
                    .text_size(px(13.))
                    .text_color(white_a(0.5))
                    .child(t::picker_kaomoji_none(&*self.query))
                    .into_any_element()
            } else {
                items(self, 0, hits, cx)
            });
        } else {
            let shift = faces.len() - emoji::KAOMOJI.len();
            if shift > 0 && let Some((g, recents)) = faces.next() {
                list = list.child(
                    div()
                        .child(header(Some("icons/clock.svg"), t::picker_recently_used()))
                        .child(items(self, g, recents, cx)),
                );
            }
            for (cat, (g, faces)) in emoji::KAOMOJI.iter().zip(faces) {
                list = list.child(div().child(header(None, cat.name.into())).child(items(
                    self,
                    g,
                    faces,
                    cx,
                )));
            }
            // The strip follows the list: the category under the top edge lights up.
            let at = self.kaomoji_list.top_item().saturating_sub(shift);
            if at != self.kaomoji_at {
                self.kaomoji_at = at;
                self.kaomoji_strip.scroll_to_item(at);
            }
            let pills = emoji::KAOMOJI.iter().enumerate().map(|(i, cat)| {
                let on = i == self.kaomoji_at;
                div()
                    .id(SharedString::from(format!("kao-cat-{i}")))
                    .flex_shrink_0()
                    .px(px(9.))
                    .py(px(3.))
                    .rounded_full()
                    .cursor_pointer()
                    .font_family(INTER)
                    .text_size(px(11.))
                    .line_height(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .bg(white_a(if on { 0.16 } else { 0.06 }))
                    .text_color(if on { c(0xffffff) } else { white_a(0.65) })
                    .hover(|s| s.bg(white_a(0.12)).text_color(c(0xffffff)))
                    .active(|s| s.bg(white_a(0.2)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.kaomoji_list.scroll_to_top_of_item(i + shift);
                        cx.notify();
                    }))
                    .child(cat.name)
            });
            // 15% of the strip, as the stylesheet's mask; the panel's own width before its first layout.
            let strip_w = self.kaomoji_strip.bounds().size.width;
            let fade = if strip_w > px(0.) { strip_w * 0.15 } else { px(60.) };
            strip = Some(
                div()
                    .relative()
                    .flex_shrink_0()
                    .child(
                        div()
                            .id("kaomoji-cats")
                            .flex()
                            .gap(px(4.))
                            .px(px(8.))
                            .pb(px(6.))
                            .overflow_x_scroll()
                            .edge_fades(gpui::Edges { left: fade, right: fade, ..Default::default() })
                            .track_scroll(&self.kaomoji_strip)
                            .children(pills),
                    ),
            );
        }
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(c(0x0a0a0a))
            .children(strip)
            .child(list)
            .into_any_element()
    }

    /// A pick counts toward the recents before the next open reloads them.
    pub fn bump(&mut self, emoji: &str) {
        let used = Rc::make_mut(&mut self.used);
        let v = used.entry(emoji.to_string()).or_insert(0.);
        *v = (*v + 1.).min(25.);
    }

    /// Scored matches for `query`, best first, stock and custom together (`searchEmojis` and
    /// `searchCustomEmojis`); `names` keeps only stock whose words contain it, as the picker does.
    pub fn search(&self, query: &str, names: bool) -> Vec<Cell> {
        let score = |e: &str| self.used.get(e).copied().unwrap_or(0.);
        let q = query.to_lowercase();
        let mut hits: Vec<(Cell, f64)> = emoji::search_scored(query, &score)
            .into_iter()
            .filter(|(e, _)| !names || emoji::named(e, &q))
            .map(|(e, s)| (Cell::Stock(e), s))
            .collect();
        let q = q.trim_start_matches(':').trim_end_matches(':');
        let mut seen = HashSet::new();
        let mut custom = Vec::new();
        for e in self.live_customs() {
            let sc = e.code.split('~').next().unwrap_or(&e.code).to_lowercase();
            let base = if sc == q {
                -2.0
            } else if sc.starts_with(q) {
                -1.5
            } else if sc.contains(q) {
                0.3
            } else {
                continue;
            };
            if q.is_empty() || self.failed(e) || !seen.insert(e.code.clone()) {
                continue;
            }
            custom.push((
                Cell::Custom(e.clone()),
                base - score(&format!(":{}:", e.code)) * emoji::USAGE_WEIGHT,
                e.code.len(),
            ));
        }
        custom.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.2.cmp(&b.2)));
        hits.extend(custom.into_iter().map(|(c, s, _)| (c, s)));
        hits.sort_by(|a, b| a.1.total_cmp(&b.1));
        hits.into_iter().map(|(c, _)| c).collect()
    }

    /// Most used first, stock and custom together.
    pub fn recents(&self) -> Vec<Cell> {
        let score = |e: &str| self.used.get(e).copied().unwrap_or(0.);
        let mut recents: Vec<(Cell, f64)> = emoji::most_used(score)
            .into_iter()
            .map(|e| (Cell::Stock(e), score(e.emoji)))
            .collect();
        let mut seen = HashSet::new();
        let mut custom: Vec<(Cell, f64)> = self
            .live_customs()
            .filter_map(|e| {
                let used = score(&format!(":{}:", e.code));
                (used > 0. && !self.failed(e) && seen.insert(e.code.clone()))
                    .then(|| (Cell::Custom(e.clone()), used))
            })
            .collect();
        custom.sort_by(|a, b| b.1.total_cmp(&a.1));
        custom.truncate(24);
        recents.extend(custom);
        recents.sort_by(|a, b| b.1.total_cmp(&a.1));
        recents.into_iter().map(|(c, _)| c).collect()
    }

    /// The equipped pack a custom emoji belongs to, by the URL a message carries: (id, title).
    pub fn pack_with(&self, url: &str) -> Option<(String, SharedString)> {
        let pack = self.packs.iter().filter(|p| !p.dead()).find(|p| p.emojis.iter().any(|e| e.url == url))?;
        Some((pack.id.clone(), pack.title.clone().into()))
    }

    /// A stock emoji by its character.
    pub fn stock(ch: &str) -> Option<&'static Emoji> {
        emoji::by_char(ch)
    }

    /// Whether a custom emoji goes by `name`, whatever its `~N`.
    pub fn has_custom(&self, name: &str) -> bool {
        self.live_customs()
            .any(|e| e.code.split('~').next().is_some_and(|c| c.eq_ignore_ascii_case(name)))
    }

    fn live_customs(&self) -> impl Iterator<Item = &Rc<PackEmoji>> {
        self.packs
            .iter()
            .filter(|p| !p.dead())
            .flat_map(|p| p.emojis.iter())
    }

    fn failed(&self, e: &PackEmoji) -> bool {
        self.media.as_ref().is_some_and(|(m, _)| {
            m.borrow().custom_missing(&e.src)
        })
    }

    fn rebuild(&mut self) {
        let cols = self.cols;
        let mut items = Vec::new();
        let mut starts = Vec::new();
        let section = |items: &mut Vec<Item>,
                       starts: &mut Vec<(Section, usize)>,
                       s: Section,
                       cells: Vec<Cell>,
                       collapsed: bool| {
            starts.push((s, items.len()));
            // Results are the only section while searching: no header to fold.
            if s != Section::Results {
                items.push(Item::Header(s));
            }
            if collapsed {
                return;
            }
            let rows: Vec<_> = cells.chunks(cols).map(|c| c.to_vec()).collect();
            let n = rows.len();
            for (i, cells) in rows.into_iter().enumerate() {
                items.push(Item::Row {
                    cells,
                    last: i + 1 == n,
                });
            }
        };
        if !self.query.is_empty() {
            let mut hits = self.search(&self.query, true);
            hits.truncate(48);
            section(&mut items, &mut starts, Section::Results, hits, false);
        } else {
            let mut recents = self.recents();
            recents.truncate(24);
            section(
                &mut items,
                &mut starts,
                Section::Recents,
                recents,
                self.collapsed.contains(&Section::Recents),
            );
            for (i, p) in self.packs.iter().enumerate() {
                let s = Section::Pack(i);
                starts.push((s, items.len()));
                items.push(Item::Header(s));
                if self.collapsed.contains(&s) {
                    continue;
                }
                if p.dead() {
                    items.push(Item::Dead(i));
                    continue;
                }
                let cells: Vec<_> = p
                    .emojis
                    .iter()
                    .filter(|e| !self.failed(e))
                    .cloned()
                    .collect();
                let rows: Vec<_> = cells.chunks(cols).map(|c| c.to_vec()).collect();
                let n = rows.len().max(1);
                if rows.is_empty() {
                    items.push(Item::PackRow {
                        cells: Vec::new(),
                        last: true,
                    });
                }
                for (i, cells) in rows.into_iter().enumerate() {
                    items.push(Item::PackRow {
                        cells,
                        last: i + 1 == n,
                    });
                }
            }
            section(
                &mut items,
                &mut starts,
                Section::All,
                emoji::EMOJIS.iter().map(Cell::Stock).collect(),
                self.collapsed.contains(&Section::All),
            );
        }
        let anchor = self.anchor();
        self.starts = starts;
        self.list = ListState::new(items.len(), ListAlignment::Top, px(OVERDRAW));
        self.items = Rc::new(items);
        if let Some((s, rel, offset_in_item)) = anchor {
            self.restore(s, rel, offset_in_item);
        }
        self.ring_rebuilt();
    }

    /// A rebuild that starts at the top: a new search shows its first match.
    fn rebuild_top(&mut self) {
        if let Some((m, _)) = &self.media {
            m.borrow_mut().cut_custom();
        }
        self.rebuild();
        self.list.scroll_to(ListOffset::default());
    }

    /// Where the list is scrolled, as its section and the row within it, so packs or usage
    /// landing late keep the rows on screen rather than jumping.
    fn anchor(&self) -> Option<(Section, usize, gpui::Pixels)> {
        let top = self.list.logical_scroll_top();
        let (s, start) = self.starts.iter().rev().find(|(_, start)| *start <= top.item_ix)?;
        Some((*s, top.item_ix - start, top.offset_in_item))
    }

    fn restore(&mut self, s: Section, rel: usize, offset_in_item: gpui::Pixels) {
        let Some(at) = self.starts.iter().position(|(x, _)| *x == s) else {
            return;
        };
        let start = self.starts[at].1;
        let end = self.starts.get(at + 1).map_or(self.items.len(), |(_, e)| *e);
        let item_ix = (start + rel).min(end.saturating_sub(1)).max(start);
        let offset_in_item = if item_ix == start + rel { offset_in_item } else { px(0.) };
        if item_ix == 0 && offset_in_item == px(0.) {
            return;
        }
        self.list.scroll_to(ListOffset { item_ix, offset_in_item });
    }

    fn active(&self) -> Option<Section> {
        let top = self.list.logical_scroll_top().item_ix;
        self.starts
            .iter()
            .rev()
            .find(|(_, start)| *start <= top)
            .map(|(s, _)| *s)
    }

    fn jump(&mut self, s: Section, cx: &mut Context<Self>) {
        if let Some((_, ix)) = self.starts.iter().find(|(x, _)| *x == s) {
            self.list.scroll_to(ListOffset {
                item_ix: *ix,
                offset_in_item: px(0.),
            });
            cx.notify();
        }
    }

    /// A rail tab: the creator saves and steps aside first.
    fn go(&mut self, s: Section, cx: &mut Context<Self>) {
        if self.creator.is_none() {
            self.jump(s, cx);
            return;
        }
        let task = self.close_creator(cx);
        cx.spawn(async move |this, cx| {
            if task.await {
                this.update(cx, |this, cx| this.jump(s, cx)).ok();
            }
        })
        .detach();
    }

    fn toggle(&mut self, s: Section, cx: &mut Context<Self>) {
        if !self.collapsed.remove(&s) {
            self.collapsed.insert(s);
        }
        self.rebuild();
        cx.notify();
    }

    fn header(&self, s: Section, cx: &mut Context<Self>) -> AnyElement {
        if let Section::Pack(i) = s {
            return self.pack_header(i, cx);
        }
        let collapsed = self.collapsed.contains(&s);
        div()
            .id(SharedString::from(format!("picker-h-{}", s.id())))
            .h(px(32. + if collapsed { 3. } else { 6. }))
            .pb(px(if collapsed { 3. } else { 6. }))
            .flex()
            .items_center()
            .cursor_pointer()
            .font_family(INTER)
            .text_size(px(14.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(c(0xffffff))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle(s, cx)))
            .children(s.icon().map(|i| {
                svg()
                    .path(i)
                    .size(px(18.))
                    .mr(px(8.))
                    .text_color(c(0xffffff))
            }))
            .child(s.title())
            .child(
                svg()
                    .path("icons/chevron-down.svg")
                    .size(px(18.))
                    .ml(px(2.))
                    .text_color(white_a(0.5))
                    .with_transformation(crate::kit::turn(
                        format!("picker-caret-{}", s.id()),
                        collapsed,
                        -std::f32::consts::FRAC_PI_2,
                        0.2,
                        crate::kit::css_ease(),
                    )),
            )
            .into_any_element()
    }

    fn pack_header(&self, i: usize, cx: &mut Context<Self>) -> AnyElement {
        let s = Section::Pack(i);
        let collapsed = self.collapsed.contains(&s);
        let Some(p) = self.packs.get(i) else {
            return div().into_any_element();
        };
        let logo = p.logo.as_ref().map(|src| {
            div()
                .size(px(18.))
                .flex_shrink_0()
                .rounded(px(4.))
                .overflow_hidden()
                .child(self.thumb(src, 18., true))
        });
        div()
            .id(SharedString::from(format!("picker-pack-{i}")))
            .w_full()
            .h(px(if collapsed { 35. } else { 32. }))
            .pb(px(if collapsed { 3. } else { 0. }))
            .flex()
            .items_center()
            .gap(px(6.))
            .cursor_pointer()
            .font_family(INTER)
            .font_weight(FontWeight::MEDIUM)
            .when(p.dead(), |d| d.opacity(0.6))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle(s, cx)))
            .on_mouse_down(
                gpui::MouseButton::Right,
                cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                    this.pack_menu(i, ev.position, cx)
                }),
            )
            .children(logo)
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_size(px(14.))
                    .text_color(c(0xffffff))
                    .child(p.title.clone()),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(12.))
                    .text_color(white_a(0.55))
                    .child(format!("({})", p.emojis.len())),
            )
            .child(
                svg()
                    .path("icons/chevron-down.svg")
                    .size(px(18.))
                    .ml(px(-2.))
                    .flex_shrink_0()
                    .text_color(white_a(0.5))
                    .with_transformation(crate::kit::turn(
                        format!("picker-pack-caret-{}", p.id),
                        collapsed,
                        -std::f32::consts::FRAC_PI_2,
                        0.2,
                        crate::kit::css_ease(),
                    )),
            )
            .when(p.own, |d| {
                d.child(
                    div()
                        .id(SharedString::from(format!("picker-pack-edit-{i}")))
                        .tip(t::picker_edit_pack())
                        .ml_auto()
                        .px(px(4.))
                        .flex_shrink_0()
                        .opacity(0.6)
                        .hover(|s| s.opacity(1.))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            let id = this.packs.get(i).map(|p| p.id.clone());
                            this.open_creator(id, window, cx);
                        }))
                        .child(
                            svg()
                                .path("icons/edit.svg")
                                .size(px(16.))
                                .text_color(c(0xffffff)),
                        ),
                )
            })
            .into_any_element()
    }

    fn pack_menu(&mut self, i: usize, at: gpui::Point<gpui::Pixels>, cx: &mut Context<Self>) {
        if let Some(p) = self.packs.get(i) {
            cx.emit(PackMenu(p.id.clone(), p.own, p.theme, at));
        }
    }

    /// The edge scroll a held drag keeps running; a finished drag lets go of its marker.
    fn rail_tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let d = &mut self.rail_drag;
        if !cx.has_active_drag() {
            if d.from.is_some() {
                d.from = None;
                d.drop = None;
            }
            d.edge = 0.;
            self.rail_follow(window, cx);
            return;
        }
        if d.edge == 0. {
            return;
        }
        let off = self.rail.offset();
        let max = self.rail.max_offset().y;
        let y = (off.y - px(d.edge)).clamp(-max, px(0.));
        if y == off.y {
            return;
        }
        let moved = f32::from(y - off.y);
        self.rail.set_offset(gpui::point(off.x, y));
        for t in &mut d.tabs {
            t.0 += moved;
            t.1 += moved;
        }
        d.resolve();
        window.request_slide_frame();
    }

    /// The rail eases after the section scrolled to once its tab leaves view; a rail scrolled
    /// by hand stays put until the section changes again.
    fn rail_follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let active = if self.query.is_empty() { self.active() } else { None };
        if active != self.rail_seen {
            self.rail_seen = active;
            self.rail_chase = active.is_some();
        }
        if !self.rail_chase {
            return;
        }
        let ix = match active {
            Some(Section::Recents) => 0,
            Some(Section::All) => 1,
            Some(Section::Pack(i)) => 2 + i,
            _ => return,
        };
        let (Some(item), view) = (self.rail.bounds_for_item(ix), self.rail.bounds()) else { return };
        const PAD: f32 = 6.;
        let off = f32::from(self.rail.offset().y);
        // A child's bounds are where it lays out unscrolled: on screen it sits `off` from there.
        let (top, bottom) = (f32::from(item.top()) + off, f32::from(item.bottom()) + off);
        let max = f32::from(self.rail.max_offset().y);
        // The first tab and the last pack take the rail to its ends, with nothing cut above or below.
        let want = if ix == 0 && off < 0. {
            0.
        } else if ix == 1 + self.packs.len() && off > -max {
            -max
        } else if top < f32::from(view.top()) + PAD {
            off + f32::from(view.top()) + PAD - top
        } else if bottom > f32::from(view.bottom()) - PAD {
            off - (bottom - f32::from(view.bottom()) + PAD)
        } else {
            self.rail_chase = false;
            return;
        };
        let want = want.clamp(-f32::from(self.rail.max_offset().y), 0.);
        let gap = want - off;
        if gap.abs() < 0.5 {
            self.rail.set_offset(gpui::point(self.rail.offset().x, px(want)));
            self.rail_chase = false;
            return;
        }
        let step = gap * 0.22;
        let step = if step.abs() < 0.5 { 0.5f32.copysign(gap) } else { step };
        self.rail.set_offset(gpui::point(self.rail.offset().x, px(off + step)));
        // The next step is taken in render: a frame alone replays the picker as it was drawn.
        cx.on_next_frame(window, |_, _, cx| cx.notify());
    }

    /// `_applyPackTabReorder`: the lifted tab lands at the marker, and the order persists.
    fn drop_pack(&mut self, cx: &mut Context<Self>) {
        let d = std::mem::take(&mut self.rail_drag);
        let (Some(from), Some((to, above))) = (d.from, d.drop) else {
            return;
        };
        let n = self.packs.len();
        if from == to || from >= n || to >= n {
            return;
        }
        let mut order: Vec<usize> = (0..n).collect();
        order.remove(from);
        let at = order.iter().position(|&k| k == to).unwrap_or(0) + usize::from(!above);
        order.insert(at, from);
        if order.iter().enumerate().all(|(j, &k)| j == k) {
            return;
        }
        let packs: Vec<Pack> = order.iter().map(|&k| self.packs[k].clone()).collect();
        self.collapsed = self
            .collapsed
            .iter()
            .map(|s| match s {
                Section::Pack(k) => Section::Pack(order.iter().position(|o| o == k).unwrap_or(*k)),
                s => *s,
            })
            .collect();
        let ids = packs
            .iter()
            .map(|p| if p.theme { "theme_slot".to_string() } else { p.id.clone() })
            .collect();
        self.packs = Rc::new(packs);
        self.rebuild();
        cx.emit(ReorderPacks(ids));
        cx.notify();
    }

    /// A custom emoji's picture, asked of the shared cache on first sight.
    fn thumb(&self, src: &str, size: f32, icon: bool) -> AnyElement {
        let state = self
            .media
            .as_ref()
            .map(|(m, _)| m.borrow_mut().custom(src, icon));
        thumb_of(state, size)
    }

    fn dead(&self, i: usize, picker: gpui::WeakEntity<Self>) -> AnyElement {
        let Some(p) = self.packs.get(i) else {
            return div().into_any_element();
        };
        let id = p.id.clone();
        div()
            .h(px(170. - 32.))
            .mb(px(3.))
            .p(px(12.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .font_family(INTER)
            .child(
                div()
                    .text_size(px(13.))
                    .line_height(px(13. * 1.35))
                    .text_color(white_a(0.85))
                    .child(p.dead_message()),
            )
            .child(
                div()
                    .mt(px(-4.))
                    .text_size(px(11.5))
                    .line_height(px(11.5 * 1.35))
                    .text_color(white_a(0.55))
                    .child(t::picker_pack_dead_note()),
            )
            .child(
                div()
                    .id(SharedString::from(format!("picker-dead-{i}")))
                    .px(px(14.))
                    .py(px(6.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(c(PRIMARY))
                    .bg(c(0x0f0f0f))
                    .text_size(px(12.5))
                    .text_color(c(PRIMARY))
                    .cursor_pointer()
                    .on_click(move |_, _, cx| {
                        picker
                            .update(cx, |_, cx| cx.emit(RemovePack(id.clone())))
                            .ok();
                    })
                    .child(t::picker_pack_remove()),
            )
            .into_any_element()
    }

    fn pack_row(
        cells: &[Rc<PackEmoji>],
        cols: usize,
        last: bool,
        ring: Option<usize>,
        media: &MediaRef,
        picker: gpui::WeakEntity<Self>,
    ) -> AnyElement {
        let mut row = div()
            .w_full()
            .h(px(PACK_ROW))
            .flex()
            .gap(px(GAP))
            .when(last, |d| d.h(px(PACK_ROW + 3.)).pb(px(3.)));
        for (i, e) in cells.iter().enumerate() {
            let group: SharedString = format!("pick-c-{}", e.code).into();
            let state = media
                .as_ref()
                .map(|(m, _)| m.borrow_mut().custom_text(&e.src, PACK_THUMB));
            let picker = picker.clone();
            let e = e.clone();
            row = row.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h(px(PACK_ROW))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        ringed(div(), ring == Some(i))
                            .id(group.clone())
                            .tip(format!(":{}:", e.code))
                            .group(group.clone())
                            .size(px(PACK_BOX))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(6.))
                            .cursor_pointer()
                            .hover(|s| s.bg(white_a(0.1)))
                            .on_mouse_down(gpui::MouseButton::Right, {
                                let (picker, e) = (picker.clone(), e.clone());
                                move |ev, _, cx| {
                                    cx.stop_propagation();
                                    let at = ev.position;
                                    picker.update(cx, |_, cx| cx.emit(EmojiMenu(e.code.clone(), e.url.clone(), at))).ok();
                                }
                            })
                            .on_click(move |ev, _, cx| {
                                let shift = ev.modifiers().shift;
                                picker
                                    .update(cx, |_, cx| {
                                        cx.emit(PickedCustom(e.code.clone(), e.url.clone(), shift))
                                    })
                                    .ok();
                            })
                            .child(
                                div()
                                    .size(px(PACK_THUMB))
                                    .group_hover(group, |s| s.size(px(PACK_THUMB * 1.125)))
                                    .child(thumb_of(state, PACK_THUMB)),
                            ),
                    ),
            );
        }
        for _ in cells.len()..cols {
            row = row.child(div().flex_1());
        }
        row.into_any_element()
    }

    fn row(
        cells: &[Cell],
        cols: usize,
        last: bool,
        ring: Option<usize>,
        media: &MediaRef,
        picker: gpui::WeakEntity<Self>,
    ) -> AnyElement {
        let mut row = div()
            .w_full()
            .flex()
            .gap(px(GAP))
            .pb(px(if last { 3. } else { GAP }));
        for (i, cell) in cells.iter().enumerate() {
            let e = match cell {
                Cell::Stock(e) => *e,
                Cell::Custom(e) => {
                    let group: SharedString = format!("pick-c-{}", e.code).into();
                    let state = media
                        .as_ref()
                        .map(|(m, _)| m.borrow_mut().custom_text(&e.src, PACK_THUMB));
                    let picker = picker.clone();
                    let e = e.clone();
                    row = row.child(
                        div().flex_1().min_w_0().h(px(CELL)).child(
                            ringed(div(), ring == Some(i))
                                .id(group.clone())
                                .tip(format!(":{}:", e.code))
                                .size(px(CELL))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(6.))
                                .cursor_pointer()
                                .hover(|s| s.bg(white_a(0.08)))
                                .on_mouse_down(gpui::MouseButton::Right, {
                                let (picker, e) = (picker.clone(), e.clone());
                                move |ev, _, cx| {
                                    cx.stop_propagation();
                                    let at = ev.position;
                                    picker.update(cx, |_, cx| cx.emit(EmojiMenu(e.code.clone(), e.url.clone(), at))).ok();
                                }
                            })
                            .on_click(move |ev, _, cx| {
                                    let shift = ev.modifiers().shift;
                                    picker
                                        .update(cx, |_, cx| {
                                            cx.emit(PickedCustom(
                                                e.code.clone(),
                                                e.url.clone(),
                                                shift,
                                            ))
                                        })
                                        .ok();
                                })
                                .child(thumb_of(state, PACK_THUMB)),
                        ),
                    );
                    continue;
                }
            };
            let group: SharedString = format!("pick-{}", e.emoji).into();
            let glyph: AnyElement = match emoji::twemoji(e.emoji) {
                Some(src) => img(src)
                    .size(px(30.))
                    .group_hover(group.clone(), |s| s.size(px(33.75)))
                    .into_any_element(),
                None => div().text_size(px(24.)).child(emoji::plain_text_symbols(e.emoji).into_owned()).into_any_element(),
            };
            let picker = picker.clone();
            let emoji = e.emoji;
            row = row.child(
                div().flex_1().min_w_0().h(px(CELL)).child(
                    ringed(div(), ring == Some(i))
                        .id(group.clone())
                        .aria_label(emoji::name_of(e))
                        .tip(if e.shortcode.is_empty() {
                            emoji::name_of(e)
                        } else {
                            format!(":{}:", e.shortcode).into()
                        })
                        .group(group)
                        .size(px(CELL))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(6.))
                        .cursor_pointer()
                        .hover(|s| s.bg(white_a(0.1)))
                        .on_click(move |ev, _, cx| {
                            let shift = ev.modifiers().shift;
                            picker
                                .update(cx, |_, cx| cx.emit(Picked(emoji.to_string(), shift)))
                                .ok();
                        })
                        .child(glyph),
                ),
            );
        }
        for _ in cells.len()..cols {
            row = row.child(div().flex_1());
        }
        row.into_any_element()
    }
}

/// One emoji can be on screen twice (recents and its pack, or two packs), and buttons sharing an
/// id cancel each other's clicks: every row is its own id space.
fn scoped(ix: usize, row: AnyElement) -> AnyElement {
    div().id(("pick-at", ix)).w_full().child(row).into_any_element()
}

type MediaRef = Option<(Rc<std::cell::RefCell<crate::media::Media>>, bool)>;

/// A custom picture: drawn when decoded, a faint plate while loading, nothing when unavailable.
fn thumb_of(state: Option<crate::media::Custom>, size: f32) -> AnyElement {
    match state {
        Some(crate::media::Custom::Ready(image)) => img(gpui::ImageSource::Render(image))
            .size_full()
            .max_w(px(size * 1.125))
            .aspect_ratio(1.)
            .map(|i| gpui::StyledImage::object_fit(i, gpui::ObjectFit::Contain))
            .into_any_element(),
        Some(crate::media::Custom::Missing(_)) => div().into_any_element(),
        _ => div()
            .size(px(size))
            .rounded(px(4.))
            .bg(white_a(0.03))
            .into_any_element(),
    }
}

/// The active tab's marker at `level` of its pop: 35% to full height about its middle, faded in.
/// Around a tab, apart from it: one that is on is as green as the ring.
fn tab_ring() -> gpui::Div {
    div().absolute().inset(px(-4.)).rounded(px(9.)).border_2().border_color(c(crate::theme::ACCENT))
}

fn rail_marker(level: f32) -> impl IntoElement {
    let h = 28. * (0.35 + 0.65 * level);
    div()
        .absolute()
        .left(px(-12.))
        .top(px(1. + (28. - h) / 2.))
        .w(px(6.))
        .h(px(h))
        .rounded(px(2.))
        .bg(c(PRIMARY))
        .opacity(level)
}

/// What was used, most first.
fn ranking(used: &HashMap<String, f64>) -> Vec<&str> {
    let mut order: Vec<(&str, f64)> = used.iter().map(|(e, v)| (e.as_str(), *v)).collect();
    order.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
    order.into_iter().map(|(e, _)| e).collect()
}

/// The picker's box in a window `vw` wide.
fn box_size(vw: f32) -> gpui::Size<gpui::Pixels> {
    gpui::size(px(if vw < 700. { (vw * 0.9).min(400.) + 2. } else { 402. }), px(352.))
}

/// `picker` `slide` of the way up into its place, `fade` faded in. It is drawn once, and that
/// drawing moved, then kept where it lands.
pub fn sliding(picker: &Entity<EmojiPicker>, slide: f32, fade: f32, window: &Window) -> gpui::Zoom {
    let size = box_size(f32::from(window.viewport_size().width));
    let view = gpui::AnyView::from(picker.clone()).cached(gpui::StyleRefinement::default().w(size.width).h(size.height));
    gpui::zoom(view.slides()).shift_rel(0., 1. - slide).opacity(fade)
}

impl Render for EmojiPicker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.rail_tick(window, cx);
        let vw = f32::from(window.viewport_size().width);
        let cols = if vw <= 380. { 5 } else { COLS };
        if cols != self.cols {
            self.cols = cols;
            self.rebuild();
        }
        let tight = vw <= 480.;
        let mode_btn = |id: &'static str, label: SharedString, mode: Mode, cx: &mut Context<Self>| {
            let active = self.mode == mode;
            div()
                .id(id)
                .h(px(27.))
                .px(px(if tight { 8. } else { 12. }))
                .flex()
                .items_center()
                .rounded(px(6.))
                .cursor_pointer()
                .font_family(INTER)
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .when(active, |d| d.bg(c(PRIMARY)).text_color(c(0x000000)))
                .when(!active, |d| {
                    d.text_color(white_a(0.5))
                        .hover(|s| s.text_color(white_a(0.8)))
                })
                .on_click(cx.listener(move |this, _, _, cx| this.set_mode(mode, cx)))
                .relative()
                .when(self.ring.at == Some(Spot::Tab(mode)), |d| d.child(tab_ring()))
                .child(label)
        };
        let search = div()
            .p(px(10.))
            .bg(c(0x0a0a0a))
            .rounded_tr(px(12.))
            .flex()
            .items_center()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .h(px(40.))
                    .rounded(px(8.))
                    .bg(c(0x202020))
                    .pl(px(44.))
                    .pr(px(12.))
                    .flex()
                    .items_center()
                    .child(self.search.clone())
                    .child(
                        svg()
                            .path("icons/search.svg")
                            .absolute()
                            .left(px(12.))
                            .top(px(8.))
                            .size(px(24.))
                            .text_color(white_a(0.4)),
                    ),
            )
            .child(
                div()
                    .ml(px(if tight { 14. } else { 16. }))
                    .flex()
                    .flex_shrink_0()
                    .gap(px(if tight { 2. } else { 4. }))
                    .child(mode_btn("Emoji", t::picker_emoji(), Mode::Emoji, cx)) // i18n-exempt: element id
                    .when(!self.no_gifs, |d| d.child(mode_btn("GIF", "GIF".into(), Mode::Gif, cx)))
                    .when(!self.reaction, |d| {
                        d.child(mode_btn("(◕‿◕)", "(◕‿◕)".into(), Mode::Kaomoji, cx))
                    }),
            );

        let active = if self.query.is_empty() {
            self.active()
        } else {
            None
        };
        // `.emoji-category-btn::before`: the marker pops out of the tab left as it pops into
        // the next, 130ms ease-out; the first one shown is simply there.
        let (_, cur, _) = self.marker;
        if active != cur {
            self.marker = (cur, active, cur.map(|_| web_time::Instant::now()));
        }
        let (left, shown, at) = self.marker;
        let t = at.map_or(1., |a| (a.elapsed().as_secs_f32() / 0.13).min(1.));
        if t < 1. {
            cx.on_next_frame(window, |_, _, cx| cx.notify());
        }
        let eased = 1. - (1. - t) * (1. - t);
        let level = move |s: Option<Section>| {
            if s.is_none() {
                0.
            } else if s == shown {
                eased
            } else if s == left {
                1. - eased
            } else {
                0.
            }
        };
        let rail_btn = |icon: &'static str, s: Option<Section>, cx: &mut Context<Self>| {
            let on = level(s);
            div()
                .id(icon)
                .when(s.is_none(), |d| d.tip(t::picker_create_pack()))
                .when(s == Some(Section::Recents), |d| d.aria_label(t::picker_rail_recents()))
                .when(s == Some(Section::All), |d| d.aria_label(t::picker_rail_all()))
                .relative()
                .size(px(30.))
                .my(px(3.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.))
                .cursor_pointer()
                .hover(|d| d.opacity(0.7))
                .when(s.is_none(), |d| {
                    d.border_1().border_dashed().border_color(white_a(0.18))
                })
                .when(on > 0., |d| d.child(rail_marker(on)))
                .when(s.is_some_and(|s| self.ring.at == Some(Spot::Rail(s))), |d| d.child(tab_ring()))
                .on_click(cx.listener(move |this, _, window, cx| match s {
                    Some(s) => this.go(s, cx),
                    None if this.creator.is_none() => this.open_creator(None, window, cx),
                    None => {}
                }))
                .child(svg().path(icon).size(px(26.)).text_color(if s.is_some() {
                    c(0xffffff)
                } else {
                    white_a(0.75)
                }))
        };
        let rail = div()
            .w(px(50.))
            .h_full()
            .flex_shrink_0()
            .pt(px(8.))
            .flex()
            .flex_col()
            .items_center()
            .bg(c(0x202020))
            .border_t(px(4.))
            .border_color(c(PRIMARY))
            .id("picker-rail")
            .overflow_y_scroll()
            .track_scroll(&self.rail)
            .on_drag_move(cx.listener(|this, ev: &gpui::DragMoveEvent<PackDrag>, _, cx| {
                let PackDrag(from) = *ev.drag(cx);
                let y = f32::from(ev.event.position.y);
                let (top, bottom) = (f32::from(ev.bounds.top()), f32::from(ev.bounds.bottom()));
                const ZONE: f32 = 14.;
                const MAX: f32 = 9.;
                let d = &mut this.rail_drag;
                d.from = Some(from);
                d.y = y;
                d.edge = if y < top + ZONE {
                    -MAX.min((top + ZONE - y) * 0.25)
                } else if y > bottom - ZONE {
                    MAX.min((y - (bottom - ZONE)) * 0.25)
                } else {
                    0.
                };
                let was = d.drop;
                d.resolve();
                if was != d.drop || d.edge != 0. {
                    cx.notify();
                }
            }))
            .child(rail_btn("icons/clock.svg", Some(Section::Recents), cx))
            .child(rail_btn("icons/smile-face.svg", Some(Section::All), cx))
            .children(self.packs.iter().enumerate().map(|(i, p)| {
                let s = Section::Pack(i);
                let letter = p
                    .title
                    .chars()
                    .next()
                    .map(|c| c.to_uppercase().to_string())
                    .unwrap_or_default();
                let face: AnyElement = match &p.logo {
                    Some(src) => div()
                        .size_full()
                        .rounded(px(6.))
                        .overflow_hidden()
                        .child(self.thumb(src, 30., true))
                        .into_any_element(),
                    None => letter_plate(&letter, 28., 13.),
                };
                let ghost = (p.logo.clone(), letter, self.media.clone());
                let marker = self.rail_drag.drop.filter(|(t, _)| *t == i).map(|(_, above)| {
                    div()
                        .absolute()
                        .left(px(4.))
                        .right(px(4.))
                        .h(px(3.))
                        .rounded(px(2.))
                        .bg(c(PRIMARY))
                        .shadow(vec![gpui::BoxShadow {
                            color: c(PRIMARY),
                            offset: gpui::point(px(0.), px(0.)),
                            blur_radius: px(8.),
                            spread_radius: px(0.),
                            inset: false,
                        }])
                        .map(|d| if above { d.top(px(-4.)) } else { d.bottom(px(-4.)) })
                });
                div()
                    .id(SharedString::from(format!("picker-tab-{i}")))
                    .tip(p.title.clone())
                    .relative()
                    .flex_shrink_0()
                    .size(px(30.))
                    .my(px(3.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|d| d.opacity(0.7))
                    .when(p.dead(), |d| d.opacity(0.5))
                    .when(level(Some(s)) > 0., |d| d.child(rail_marker(level(Some(s)))))
                    .when(self.rail_drag.from == Some(i), |d| d.opacity(0.3))
                    .on_click(cx.listener(move |this, _, _, cx| this.go(s, cx)))
                    .on_mouse_down(
                        gpui::MouseButton::Right,
                        cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                            this.pack_menu(i, ev.position, cx)
                        }),
                    )
                    .on_drag(PackDrag(i), move |_, grab, _, cx| {
                        let (logo, letter, media) = ghost.clone();
                        cx.new(|_| TabGhost {
                            logo,
                            letter,
                            media,
                            grab,
                        })
                    })
                    .on_drag_move(cx.listener(
                        move |this, ev: &gpui::DragMoveEvent<PackDrag>, _, _| {
                            let d = &mut this.rail_drag;
                            if d.tabs.len() <= i {
                                d.tabs.resize(i + 1, (0., 0.));
                            }
                            d.tabs[i] = (f32::from(ev.bounds.top()), f32::from(ev.bounds.bottom()));
                        },
                    ))
                    .child(face)
                    .when(self.ring.at == Some(Spot::Rail(s)), |d| d.child(tab_ring()))
                    .children(marker)
            }))
            .child(
                div()
                    .flex_shrink_0()
                    .mt(px(3.))
                    .pb(px(8.))
                    .child(rail_btn("icons/plus-circle.svg", None, cx)),
            );

        let items = self.items.clone();
        let cols = self.cols;
        let me = cx.entity().downgrade();
        let media = self.media.clone();
        let dead_of = cx.entity().downgrade();
        let header_of = cx.entity().downgrade();
        let at = self.ring.at;
        let ring = move |i: usize| match at {
            Some(Spot::Cell(item, col)) if item == i => Some(col),
            _ => None,
        };
        let grid = list(self.list.clone(), move |i, _, cx| {
            let item = match &items[i] {
                Item::Header(s) => {
                    let s = *s;
                    header_of
                        .update(cx, |this, cx| this.header(s, cx))
                        .unwrap_or_else(|_| div().into_any_element())
                }
                Item::Row { cells, last } if cells.iter().all(|c| matches!(c, Cell::Stock(_))) => {
                    use std::hash::{Hash, Hasher};
                    let mut h = std::collections::hash_map::DefaultHasher::new();
                    (cols, *last, ring(i)).hash(&mut h);
                    for cell in cells.iter() {
                        if let Cell::Stock(e) = cell {
                            e.emoji.hash(&mut h);
                        }
                    }
                    let (last, items, media, me) = (*last, items.clone(), media.clone(), me.clone());
                    gpui::keyed(
                        gpui::ElementId::NamedInteger("pick-row".into(), i as u64),
                        h.finish(),
                        gpui::StyleRefinement::default().w_full().h(px(CELL + if last { 3. } else { GAP })),
                        move |_, _| match &items[i] {
                            Item::Row { cells, .. } => Self::row(cells, cols, last, ring(i), &media, me),
                            _ => div().into_any_element(),
                        },
                    )
                    .into_any_element()
                }
                Item::Row { cells, last } => scoped(i, Self::row(cells, cols, *last, ring(i), &media, me.clone())),
                Item::PackRow { cells, last } => scoped(i, Self::pack_row(cells, cols, *last, ring(i), &media, me.clone())),
                Item::Dead(i) => {
                    let i = *i;
                    let weak = dead_of.clone();
                    dead_of
                        .upgrade()
                        .map(|p| p.read(cx).dead(i, weak))
                        .unwrap_or_else(|| div().into_any_element())
                }
            };
            // The rows are built after `render` returns, so each starts what it asked for.
            if let Some((m, live)) = &media {
                crate::media::pump(m, me.clone(), *live, cx);
            }
            item
        })
        .size_full();

        let main: AnyElement = if self.creator.is_some() && self.query.is_empty() {
            // The flag is shared: another view's check could take it before this view's pump
            // reads it, so this view asks for its own next frame.
            let (body, moving) = crate::kit::scoped_easing(|| self.creator_body(cx));
            if moving {
                window.request_animation_frame();
            }
            if let Some((m, live)) = &self.media {
                crate::media::pump(m, cx.entity().downgrade(), *live, cx);
            }
            body
        } else {
            grid.into_any_element()
        };
        let body = match self.mode {
            Mode::Emoji => div()
                .flex_1()
                .min_h_0()
                .flex()
                .bg(c(0x0a0a0a))
                .child(rail)
                .child(
                    div()
                        .flex_1()
                        .h(px(280.))
                        .pt(px(8.))
                        .pl(px(8.))
                        .pr(px(5.))
                        .child(main),
                )
                .into_any_element(),
            Mode::Kaomoji => self.kaomoji_body(cx),
            Mode::Gif => self.gif_body(window, cx),
        };

        let overlays = self.overlays(window, cx);
        div()
            .id("emoji-picker")
            .relative()
            .occlude()
            .w(box_size(vw).width)
            .h(box_size(vw).height)
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(gpui::rgb(0x0e0e0e))
            .border_1()
            .border_color(c(0x494949))
            .rounded(px(12.))
            .shadow(vec![gpui::BoxShadow {
                color: ca(0, 0, 0, 0.5),
                offset: gpui::point(px(0.), px(-8.)),
                blur_radius: px(32.),
                spread_radius: px(0.),
                inset: false,
            }])
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                if !this.unseen {
                    cx.emit(Dismissed)
                }
            }))
            .on_mouse_move(cx.listener(|this, _, _, cx| {
                if !crate::pad::in_use() {
                    this.ring_off(cx);
                }
            }))
            .on_drop(cx.listener(|this, _: &PackDrag, _, cx| this.drop_pack(cx)))
            .child(search)
            .child(body)
            .children(overlays)
            .child(crate::kit::pump())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn an_opening_that_learns_nothing_new_rebuilds_nothing(cx: &mut gpui::TestAppContext) {
        let used = |fade: f64| HashMap::from([("😀".to_string(), 3. * fade), ("🚀".to_string(), 9. * fade)]);
        let pack = |code: &str| Pack {
            id: "p".into(),
            identifier: "p".into(),
            title: "P".into(),
            logo_url: None,
            logo: None,
            own: false,
            status: 0,
            emojis: vec![Rc::new(PackEmoji { code: code.into(), url: "u".into(), src: "s".into() })],
            theme: false,
        };
        let picker = cx.new(EmojiPicker::new);
        let told = Rc::new(std::cell::Cell::new(0));
        let count = told.clone();
        let _watch = cx.update(|cx| cx.observe(&picker, move |_, _| count.set(count.get() + 1)));
        let mut read = |fade: f64, code: &str| {
            picker.update(cx, |p, cx| p.set_usage(used(fade), cx));
            picker.update(cx, |p, cx| p.set_packs(vec![pack(code)], cx));
            cx.run_until_parked();
            told.replace(0)
        };
        assert_eq!(read(1., "a"), 2);
        assert_eq!(read(0.9, "a"), 0, "faded scores keep their order");
        assert_eq!(read(0.9, "b"), 1);
    }

    #[gpui::test]
    fn a_searched_custom_emoji_s_load_starts_as_it_draws(cx: &mut gpui::TestAppContext) {
        let (picker, cx) = cx.add_window_view(|_, cx| EmojiPicker::new(cx));
        let media = Rc::new(std::cell::RefCell::new(crate::media::Media::default()));
        picker.update(cx, |p, cx| {
            p.set_media(media.clone(), false);
            let emoji = PackEmoji { code: "heart_spin".into(), url: "u".into(), src: "/none.gif".into() };
            let pack = Pack {
                id: "p".into(),
                identifier: "p".into(),
                title: "P".into(),
                logo_url: None,
                logo: None,
                own: false,
                status: 0,
                emojis: vec![Rc::new(emoji)],
                theme: false,
            };
            p.set_packs(vec![pack], cx);
            p.query = "heart".into();
            p.rebuild_top();
            cx.notify();
        });
        cx.run_until_parked();
        assert!(!media.borrow().custom.is_empty(), "the row asked for it");
        assert_eq!(media.borrow().loads_waiting(), 0);
    }

    #[gpui::test]
    fn an_emoji_shown_twice_picks_from_either_place(cx: &mut gpui::TestAppContext) {
        // In recents and its pack, then in two packs.
        for (used, ids) in [(1., &["a"][..]), (0., &["a", "b"][..])] {
            let (picker, cx) = cx.add_window_view(|_, cx| EmojiPicker::new(cx));
            let got = Rc::new(std::cell::Cell::new(0));
            let count = got.clone();
            let _watch = cx.update(|_, cx| cx.subscribe(&picker, move |_, _: &PickedCustom, _| count.set(count.get() + 1)));
            picker.update_in(cx, |p, window, cx| {
                p.show(window, cx);
                let emoji = Rc::new(PackEmoji { code: "cat".into(), url: "u".into(), src: "s".into() });
                let pack = |id: &&str| Pack {
                    id: id.to_string(),
                    identifier: id.to_string(),
                    title: id.to_string(),
                    logo_url: None,
                    logo: None,
                    own: false,
                    status: 0,
                    emojis: vec![emoji.clone()],
                    theme: false,
                };
                p.set_usage([(":cat:".to_string(), used)].into_iter().collect(), cx);
                // Two packs alone: the stock recents would push the second out of view.
                if used == 0. {
                    p.collapsed.insert(Section::Recents);
                }
                p.set_packs(ids.iter().map(pack).collect(), cx);
            });
            cx.run_until_parked();
            let (cols, rows): (_, Vec<_>) = picker.read_with(cx, |p, _| {
                let rows = (0..p.items.len())
                    .filter(|&i| match &p.items[i] {
                        Item::Row { cells, .. } => matches!(cells[0], Cell::Custom(_)),
                        item => matches!(item, Item::PackRow { .. }),
                    })
                    .map(|i| (matches!(p.items[i], Item::PackRow { .. }), p.list.bounds_for_item(i).expect("drawn")))
                    .collect();
                (p.cols, rows)
            });
            assert_eq!(rows.len(), 2);
            for (n, (in_pack, row)) in rows.into_iter().enumerate() {
                // A pack centres its button in the column; the recents' sits at the column's start.
                let column = (row.size.width - px(GAP * (cols - 1) as f32)) / cols as f32;
                let x = if in_pack { column / 2. } else { px(CELL / 2.) };
                cx.simulate_click(gpui::point(row.left() + x, row.top() + px(10.)), Default::default());
                assert_eq!(got.get(), n + 1, "row {n} of {ids:?}");
            }
        }
    }

    #[gpui::test]
    fn a_recent_kaomoji_picks_from_its_category_too(cx: &mut gpui::TestAppContext) {
        let (picker, cx) = cx.add_window_view(|_, cx| EmojiPicker::new(cx));
        let got = Rc::new(std::cell::Cell::new(0));
        let count = got.clone();
        let _watch = cx.update(|_, cx| cx.subscribe(&picker, move |_, _: &PickedText, _| count.set(count.get() + 1)));
        picker.update_in(cx, |p, window, cx| {
            p.show(window, cx);
            p.set_kaomoji_recents(vec![emoji::KAOMOJI[0].items[0].face.to_string()], cx);
            p.set_mode(Mode::Kaomoji, cx);
        });
        cx.run_until_parked();
        let both = picker.read_with(cx, |p, _| {
            let drawn = p.ring.faces.borrow();
            [drawn[0][0], drawn[1][0]]
        });
        for (n, face) in both.into_iter().enumerate() {
            // Picking moves the face to the front of the recents, which is where it already is.
            cx.simulate_click(face.center(), Default::default());
            assert_eq!(got.get(), n + 1, "group {n}");
        }
    }

    #[gpui::test]
    fn only_a_shown_picker_is_dismissed_by_a_press_outside_it(cx: &mut gpui::TestAppContext) {
        let (picker, cx) = cx.add_window_view(|_, cx| EmojiPicker::new(cx));
        let gone = Rc::new(std::cell::Cell::new(0));
        let count = gone.clone();
        let _watch = cx.update(|_, cx| cx.subscribe(&picker, move |_, _: &Dismissed, _| count.set(count.get() + 1)));
        let outside = gpui::point(px(-5.), px(-5.));
        picker.update(cx, |p, cx| {
            p.unseen = true;
            cx.notify();
        });
        cx.simulate_click(outside, Default::default());
        assert_eq!(gone.get(), 0, "the press opening it");
        picker.update_in(cx, |p, window, cx| p.show(window, cx));
        cx.simulate_click(outside, Default::default());
        assert_eq!(gone.get(), 1);
    }

    #[gpui::test]
    fn a_controller_s_ring_starts_on_the_first_recent_and_picks(cx: &mut gpui::TestAppContext) {
        use crate::keyboard::Dir;
        let (picker, cx) = cx.add_window_view(|_, cx| EmojiPicker::new(cx));
        let got = Rc::new(std::cell::RefCell::new(Vec::new()));
        let into = got.clone();
        let _watch = cx.update(|_, cx| cx.subscribe(&picker, move |_, Picked(e, _): &Picked, _| into.borrow_mut().push(e.clone())));
        picker.update_in(cx, |p, window, cx| {
            p.show(window, cx);
            assert!(p.ring.at.is_none(), "no controller, no ring");
            p.ring_step(Dir::Down, cx);
        });
        cx.run_until_parked();
        // The recents land after the panel opens, and the ring is still on the first of them.
        picker.update(cx, |p, cx| {
            p.ring_home();
            p.set_usage([("\u{1F600}".to_string(), 5.), ("\u{1F44D}".to_string(), 9.)].into_iter().collect(), cx);
            p.ring_press(cx);
            p.ring_step(Dir::Right, cx);
            p.ring_press(cx);
            for _ in 0..COLS {
                p.ring_step(Dir::Right, cx);
            }
            assert_eq!(p.ring.at, Some(Spot::Cell(1, p.cols - 1)), "a row's end");
            for _ in 0..p.cols {
                p.ring_step(Dir::Left, cx);
            }
            assert_eq!(p.ring.at, Some(Spot::Rail(Section::Recents)));
            p.ring_step(Dir::Down, cx);
            p.ring_press(cx);
            let all = p.starts.iter().find(|s| s.0 == Section::All).unwrap().1;
            assert_eq!(p.ring.at, Some(Spot::Cell(all + 1, 0)));
            for _ in 0..all {
                p.ring_step(Dir::Up, cx);
            }
            assert_eq!(p.ring.at, Some(Spot::Tab(Mode::Emoji)));
            p.ring_step(Dir::Down, cx);
            assert_eq!(p.ring.at, Some(Spot::Cell(1, 0)));
        });
        cx.run_until_parked();
        assert_eq!(*got.borrow(), ["\u{1F44D}", "\u{1F600}"]);
    }

    #[gpui::test]
    fn the_ring_walks_kaomoji_by_where_they_are(cx: &mut gpui::TestAppContext) {
        use crate::keyboard::Dir;
        let (picker, cx) = cx.add_window_view(|_, cx| EmojiPicker::new(cx));
        picker.update(cx, |p, cx| {
            p.set_mode(Mode::Kaomoji, cx);
            p.ring_step(Dir::Down, cx);
        });
        cx.run_until_parked();
        picker.update(cx, |p, cx| {
            assert_eq!(p.ring.at, Some(Spot::Face(0, 0)));
            p.ring_step(Dir::Right, cx);
            assert_eq!(p.ring.at, Some(Spot::Face(0, 1)));
            p.ring_step(Dir::Down, cx);
            assert!(!matches!(p.ring.at, Some(Spot::Face(0, 0 | 1))));
            for _ in 0..200 {
                p.ring_step(Dir::Down, cx);
            }
            assert!(matches!(p.ring.at, Some(Spot::Face(g, _)) if g == p.faces().len() - 1), "reaches the end");
        });
    }
}
