//! Vector Hub inside Vector: the public Community directory as a full pane beside the rail.
//! A spotlight, shelves (picked for you, popular, new, one per category), filters that fold to
//! pills, every listing in a grid, and one listing's page over it.

use crate::kit::Tipped as _;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::rc::Rc;
use web_time::Instant;

use gpui::{AnimationExt as _, AnyElement, App, Entity, FontWeight, Hsla, ObjectFit, ScrollHandle, SharedString, Window, div, prelude::*, px, svg};

use crate::backend::hub::Listing;
use crate::composer::TextInput;
use crate::pic::img;
use crate::t;
use crate::theme::*;

const BG: u32 = 0x030303;
const CARD: u32 = 0x0a0a0a;
const CARD_HI: u32 = 0x0e0e0e;
const LINE_2: u32 = 0x2a2a2a;
const DIM: u32 = 0xa3a3a3;
const MUTE: u32 = 0x7d7d7d;
const PAGE_MAX: f32 = 1320.;
const CARD_MIN: f32 = 236.;
const GAP: f32 = 14.;
/// A card's height, and with the line saying why it was picked: its rows are fixed, so
/// one that has not changed replays without being built.
const CARD_TALL: f32 = 179.;
const CARD_WHY_TALL: f32 = 204.;
/// Under this width a card's foot has no room for "members" beside Join: the count stands alone.
const CARD_TIGHT: f32 = 260.;
/// A shelf's title row, without and with its page arrows, and the room under it.
const SHELF_HEAD: f32 = 24.;
const SHELF_HEAD_ARROWS: f32 = 28.;
const SHELF_GAP: f32 = 12.;
/// Room under a phone's sideways shelf.
const SHELF_UNDER: f32 = 4.;
/// A phone shelf's cards: how wide, and how far apart.
const SLIM_CARD: f32 = 262.;
const SLIM_GAP: f32 = 10.;
/// New for this long after listing.
const FRESH_SECS: u64 = 14 * 86_400;
/// The spotlight turns this often while nothing holds it.
pub const SPOT_SECS: u64 = 7;
const SHOWN_STEP: usize = 16;

/// The Hub's categories as it sends them, in its own order, each with its label and tint.
// i18n-exempt: the Hub API's category ids; people see `category_label`
pub const CATEGORIES: [&str; 9] = ["General", "Bitcoin & Crypto", "Privacy & Security", "Technology", "Art & Creative", "Gaming", "Music", "Local & Regional", "Other"];
const LABELS: [fn() -> SharedString; 9] = [
    t::hub_cat_general,
    t::hub_cat_crypto,
    t::hub_cat_privacy,
    t::hub_cat_tech,
    t::hub_cat_art,
    t::hub_cat_gaming,
    t::hub_cat_music,
    t::hub_cat_local,
    t::hub_cat_other,
];
const TINTS: [u32; 9] = [0xbdbdbd, 0xf2b45a, 0x6fd3ff, 0x9fa8ff, 0xff9ad1, 0xff8a8a, 0xc99bff, 0x8fe3b0, 0xbdbdbd];
const GENERAL: &str = CATEGORIES[0];
const OTHER: &str = CATEGORIES[8];

pub fn category_label(c: &str) -> SharedString {
    match CATEGORIES.iter().position(|x| *x == c) {
        Some(i) => LABELS[i](),
        None => c.to_string().into(),
    }
}

fn category_tint(c: &str) -> u32 {
    CATEGORIES.iter().position(|x| *x == c).map_or(0xbdbdbd, |i| TINTS[i])
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    Popular,
    Members,
    Newest,
    Az,
}

impl Sort {
    pub const ALL: [Sort; 4] = [Sort::Popular, Sort::Members, Sort::Newest, Sort::Az];

    fn label(self) -> SharedString {
        match self {
            Sort::Popular => t::hub_sort_popular(),
            Sort::Members => t::hub_sort_members(),
            Sort::Newest => t::hub_sort_new(),
            Sort::Az => t::hub_sort_az(),
        }
    }

    fn hint(self) -> Option<SharedString> {
        match self {
            Sort::Popular => Some(t::hub_sort_popular_hint()),
            Sort::Members => Some(t::hub_sort_members_hint()),
            Sort::Newest => Some(t::hub_sort_new_hint()),
            Sort::Az => None,
        }
    }
}

/// Member-count buckets, spread so a big Community has a bucket of its own.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Size {
    Any,
    Small,
    Medium,
    Large,
    Huge,
}

impl Size {
    pub const ALL: [Size; 5] = [Size::Any, Size::Small, Size::Medium, Size::Large, Size::Huge];

    pub fn holds(self, members: u64) -> bool {
        match self {
            Size::Any => true,
            Size::Small => members < 50,
            Size::Medium => (50..=150).contains(&members),
            Size::Large => (151..=500).contains(&members),
            Size::Huge => members > 500,
        }
    }

    fn label(self) -> SharedString {
        match self {
            Size::Any => t::hub_size_any_full(),
            Size::Small => t::hub_size_s(),
            Size::Medium => t::hub_size_m(),
            Size::Large => t::hub_size_l(),
            Size::Huge => t::hub_size_xl(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Menu {
    Size,
    Sort,
    Categories,
}

#[derive(Clone)]
pub enum Act {
    Retry,
    OpenWeb,
    ListYours,
    ClearSearch,
    Spot(usize),
    SpotStep(bool),
    SpotHold(bool),
    SpotSwipe(gpui::ScrollEvent),
    ByCategory,
    AllListed,
    Menu(Menu),
    CloseMenu,
    Sort(Sort),
    Size(Size),
    Category(String),
    ClearCategories,
    HideJoined,
    ClearAll,
    Page(&'static str, bool),
    SeeAll(Option<String>, Option<Sort>),
    More,
    Details(u64),
    CloseDetails,
    Join(u64),
    OpenCommunity(String),
    Copy(u64),
    Share(u64),
    Translate(crate::translation::Act),
    WelcomePick(String),
    WelcomeDone,
    WelcomeSkip,
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

fn click(on: &OnAct, act: impl Fn() -> Act + 'static) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let on = on.clone();
    move |_, w, cx| {
        cx.stop_propagation();
        on(act(), w, cx)
    }
}

pub struct Hub {
    /// The grid's cards at this width are under [`CARD_TIGHT`].
    tight: std::cell::Cell<bool>,
    pub listings: Vec<Listing>,
    pub loading: bool,
    pub error: String,
    /// Unix seconds of the list on screen: what the offline line says.
    pub saved_at: u64,
    pub search: Entity<TextInput>,
    pub all: bool,
    pub sort: Sort,
    pub size: Size,
    pub cats: Vec<String>,
    pub hide_joined: bool,
    pub menu: Option<Menu>,
    /// When a menu last shut by a press outside it: its own button's click then leaves it shut.
    pub menu_shut: Option<(Menu, Instant)>,
    pub spot: usize,
    pub spot_hold: bool,
    pub spot_turned: Instant,
    pub swipe: crate::carousel::Swipe,
    /// The turn a wake is already set for.
    pub spot_armed: Option<Instant>,
    pub details: Option<u64>,
    /// A page fading out after its close, and when it closed.
    pub closing: Option<(u64, Instant)>,
    /// The listing whose link was just copied, and when.
    pub copied: Option<(u64, Instant)>,
    /// Find your people, shown the first time this account opens the Hub.
    pub welcome: bool,
    pub pages: HashMap<&'static str, usize>,
    pub shown: usize,
    pub wash: HashMap<u64, Hsla>,
    /// Each opened page's banner: its icon as a soft blur, small and stretched by the GPU.
    pub banners: HashMap<u64, std::sync::Arc<gpui::RenderImage>>,
    pub banner_pending: HashSet<u64>,
    /// Each opened page's More like this, worked out once per list.
    pub similar: HashMap<u64, Vec<u64>>,
    /// Listings joined from here this session, before the Community list catches up.
    pub joined_here: HashSet<u64>,
    pub joining: Option<u64>,
    /// Bumped whenever what the results show changes, so they rise in afresh.
    pub turn: u64,
    /// The last shelf page step went forward.
    pub paged_fwd: bool,
    /// This opening of the Hub, keying its entrance; 0 draws it settled, as its fade-out does.
    pub opened: u64,
    pub scroll: ScrollHandle,
    pub sheet_scroll: ScrollHandle,
    /// Each phone shelf's sideways place, kept while it is off screen and not drawn.
    rows: std::cell::RefCell<HashMap<&'static str, ScrollHandle>>,
    /// Where each phone shelf, and each card of the whole list, stands in the page.
    places: std::cell::RefCell<HashMap<(&'static str, u64), crate::lazy::Place>>,
    /// How many phone shelves this frame has drawn so far.
    shelved: std::cell::Cell<u32>,
    /// The page's width.
    wide: std::cell::Cell<f32>,
    pub slim: bool,
    /// The window space below the open menu's button, measured as it paints, so a long menu scrolls.
    pub menu_room: std::rc::Rc<std::cell::Cell<f32>>,
    pub now: u64,
    /// The names of Communities this account is in, as the rail lists them.
    pub mine: HashSet<String>,
    pub mine_names: HashSet<String>,
}

impl Hub {
    pub fn new(search: Entity<TextInput>, now: u64) -> Self {
        Self {
            listings: Vec::new(),
            loading: false,
            error: String::new(),
            saved_at: 0,
            search,
            all: false,
            sort: Sort::Popular,
            size: Size::Any,
            cats: Vec::new(),
            hide_joined: false,
            menu: None,
            menu_shut: None,
            spot: 0,
            spot_hold: false,
            spot_turned: Instant::now(),
            swipe: Default::default(),
            spot_armed: None,
            details: None,
            closing: None,
            copied: None,
            welcome: false,
            pages: HashMap::new(),
            shown: SHOWN_STEP,
            wash: HashMap::new(),
            banners: HashMap::new(),
            banner_pending: HashSet::new(),
            similar: HashMap::new(),
            joined_here: HashSet::new(),
            joining: None,
            turn: 0,
            paged_fwd: true,
            opened: {
                static OPENED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
                OPENED.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            },
            scroll: ScrollHandle::new(),
            sheet_scroll: ScrollHandle::new(),
            rows: Default::default(),
            places: Default::default(),
            shelved: Default::default(),
            wide: Default::default(),
            tight: Default::default(),
            slim: false,
            menu_room: std::rc::Rc::new(std::cell::Cell::new(f32::MAX)),
            now,
            mine: HashSet::new(),
            mine_names: HashSet::new(),
        }
    }

    pub fn query(&self, cx: &App) -> String {
        self.search.read(cx).text().trim().to_lowercase()
    }

    pub fn listing(&self, id: u64) -> Option<&Listing> {
        self.listings.iter().find(|l| l.id == id)
    }

    pub fn joined(&self, l: &Listing) -> bool {
        self.joined_here.contains(&l.id)
            || l.community_id.as_ref().is_some_and(|c| self.mine.contains(c))
            || (l.community_id.is_none() && self.mine_names.contains(&l.name.to_lowercase()))
    }

    /// The Community this account holds for a listing, when it's in it.
    pub fn community_of(&self, l: &Listing) -> Option<String> {
        l.community_id.clone().filter(|c| self.mine.contains(c))
    }

    /// When `id`'s link was copied, while its tick still shows.
    fn copied_at(&self, id: u64) -> Option<web_time::Instant> {
        self.copied.filter(|(i, at)| *i == id && at.elapsed().as_millis() < 2000).map(|(_, at)| at)
    }

    fn place(&self, key: &'static str, id: u64) -> crate::lazy::Place {
        self.places.borrow_mut().entry((key, id)).or_default().clone()
    }

    fn fresh(&self, l: &Listing) -> bool {
        self.now.saturating_sub(l.created_at) < FRESH_SECS
    }

    fn filtering(&self, q: &str) -> bool {
        !self.cats.is_empty() || self.size != Size::Any || self.hide_joined || !q.is_empty()
    }

    fn passes(&self, l: &Listing, q: &str) -> bool {
        (self.cats.is_empty() || self.cats.iter().any(|c| *c == l.category))
            && self.size.holds(l.members())
            && !(self.hide_joined && self.joined(l))
            && (q.is_empty() || l.name.to_lowercase().contains(q) || l.description.to_lowercase().contains(q))
    }

    fn ordered<'a>(&self, mut list: Vec<&'a Listing>) -> Vec<&'a Listing> {
        match self.sort {
            Sort::Popular => {}
            Sort::Members => list.sort_by_key(|l| std::cmp::Reverse(l.members())),
            Sort::Newest => list.sort_by_key(|l| std::cmp::Reverse(l.created_at)),
            Sort::Az => list.sort_by_cached_key(|l| l.name.to_lowercase()),
        }
        list
    }

    pub fn filtered(&self, q: &str) -> Vec<&Listing> {
        self.ordered(self.listings.iter().filter(|l| self.passes(l, q)).collect())
    }

    pub fn counts(&self) -> HashMap<&str, usize> {
        let mut m = HashMap::new();
        for l in &self.listings {
            *m.entry(l.category.as_str()).or_insert(0) += 1;
        }
        m
    }

    /// Categories biggest first, Other last.
    pub fn categories_by_size(&self) -> Vec<(String, usize)> {
        let counts = self.counts();
        let mut cats: Vec<(String, usize)> = CATEGORIES.iter().map(|c| (c.to_string(), counts.get(c).copied().unwrap_or(0))).collect();
        for (c, n) in &counts {
            if !CATEGORIES.contains(c) {
                cats.push((c.to_string(), *n));
            }
        }
        cats.retain(|(_, n)| *n > 0);
        cats.sort_by_key(|(c, n)| (c == OTHER, std::cmp::Reverse(*n)));
        cats
    }

    /// On-device picks: listings sharing a category with a joined one, or with a picked
    /// category, each with the reason it's here.
    pub fn picks(&self) -> Vec<(&Listing, SharedString)> {
        let joined: Vec<&Listing> = self.listings.iter().filter(|l| self.joined(l)).collect();
        let mut out = Vec::new();
        for l in self.listings.iter().filter(|l| !self.joined(l)) {
            if let Some(j) = joined.iter().find(|j| j.category == l.category && !j.official) {
                out.push((l, t::hub_why_in(j.name.as_str())));
            } else if self.cats.contains(&l.category) {
                out.push((l, t::hub_why_pick(category_label(&l.category).to_string())));
            }
            if out.len() == 12 {
                break;
            }
        }
        out
    }

    /// The spotlight's slides: an Official one, a pick, the newest, and the top of the biggest
    /// category, never the same listing twice.
    pub fn slides(&self) -> Vec<(&Listing, SharedString)> {
        let mut out: Vec<(&Listing, SharedString)> = Vec::new();
        fn add<'a>(l: Option<&'a Listing>, why: SharedString, out: &mut Vec<(&'a Listing, SharedString)>) {
            if let Some(l) = l.filter(|l| !out.iter().any(|(o, _)| o.id == l.id)) {
                out.push((l, why));
            }
        }
        let picks = self.picks();
        add(self.listings.iter().find(|l| l.official), t::hub_spot_official(), &mut out);
        add(picks.first().map(|p| p.0), t::hub_spot_picked(), &mut out);
        add(self.listings.iter().max_by_key(|l| l.created_at), t::hub_spot_new(), &mut out);
        if let Some((cat, _)) = self.categories_by_size().into_iter().find(|(c, _)| c != GENERAL && c != OTHER) {
            let top = self.listings.iter().find(|l| l.category == cat && !out.iter().any(|(o, _)| o.id == l.id));
            add(top, t::hub_spot_top(category_label(&cat).to_string()), &mut out);
        }
        out
    }

    pub fn spot_due(&self) -> bool {
        !self.spot_hold && self.details.is_none() && self.menu.is_none() && self.spot_turned.elapsed().as_secs() >= SPOT_SECS
    }
}

/// Up to three listings like `id`: shared words weighted by how rare they are across the Hub,
/// or a specific category in common. Fewer, or none, rather than unrelated ones.
pub fn similar_to(list: &[Listing], id: u64) -> Vec<u64> {
    // i18n-exempt: words every listing's blurb leans on, which say nothing about its subject
    const FILLER: &[&str] = &["the", "and", "for", "you", "your", "with", "about", "this", "that", "are", "our", "all", "from", "who", "where", "what", "when", "join", "here", "into", "more", "like", "just", "chat", "talk", "come", "welcome", "community", "communities", "group", "vector", "nostr", "people", "anyone", "everything", "things", "share", "discuss", "discussion", "place", "space", "https", "http", "www", "github", "com", "love", "such", "those", "these", "them", "they", "their", "have", "will", "please", "rules", "spam", "advertising", "allowed", "posting", "content", "good"];
    let words = |l: &Listing| -> HashSet<String> {
        format!("{} {}", l.name, l.description)
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.chars().count() >= 4)
            .map(str::to_lowercase)
            .filter(|w| !FILLER.contains(&w.as_str()))
            .collect()
    };
    let Some(me) = list.iter().find(|l| l.id == id) else { return Vec::new() };
    let all: Vec<(&Listing, HashSet<String>)> = list.iter().map(|l| (l, words(l))).collect();
    let n = all.len() as f32;
    let mut df: HashMap<&str, usize> = HashMap::new();
    for (_, ws) in &all {
        for w in ws {
            *df.entry(w.as_str()).or_insert(0) += 1;
        }
    }
    let mine = words(me);
    let broad = me.category == GENERAL || me.category == OTHER;
    let mut scored: Vec<(f32, &Listing)> = all
        .iter()
        .filter(|(l, _)| l.id != id)
        .map(|(l, ws)| {
            let shared: f32 = mine
                .intersection(ws)
                .filter_map(|w| df.get(w.as_str()))
                .filter(|d| (**d as f32) <= n / 4.)
                .map(|d| (n / *d as f32).ln())
                .sum();
            let kin = l.category == me.category && !broad;
            (shared + if kin { 2. } else { 0. }, kin || shared >= 4., *l)
        })
        .filter(|(_, close, _)| *close)
        .map(|(s, _, l)| (s, l))
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.members().cmp(&a.1.members())));
    scored.into_iter().take(3).map(|(_, l)| l.id).collect()
}

// ---- pieces ----

fn glyph(name: &str, size: f32, color: Hsla) -> gpui::Svg {
    svg().path(SharedString::from(format!("icons/{name}.svg"))).size(px(size)).flex_shrink_0().text_color(color)
}

pub fn icon(h: &Hub, l: &Listing, size: f32) -> gpui::Div {
    icon_framed(h, l, size, px(0.), Vec::new(), c(0x151515))
}

/// [`icon`] whose tile stands `spread` out in `fill` and casts `shadows`.
fn icon_framed(h: &Hub, l: &Listing, size: f32, spread: gpui::Pixels, shadows: Vec<gpui::BoxShadow>, fill: Hsla) -> gpui::Div {
    icon_of(l.icon.clone(), &l.name, size, h.wash.get(&l.id).copied(), gpui::Plate { fill, rim: Some(white_a(0.07)), spread, shadows })
}

fn icon_of(path: Option<PathBuf>, name: &str, size: f32, wash: Option<Hsla>, plate: gpui::Plate) -> gpui::Div {
    let radius = size * 0.26;
    let base = div().relative().size(px(size)).flex_shrink_0();
    match path {
        Some(p) => base.child(crate::pic::img_face(p, size).size_full().rounded(px(radius)).object_fit(ObjectFit::Cover).plate(plate)),
        None => {
            let initial = name.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().collect::<String>()).unwrap_or_else(|| "?".into());
            let tint = wash.unwrap_or_else(|| {
                let h = name.bytes().fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32)) % 360;
                gpui::hsla(h as f32 / 360., 0.42, 0.32, 1.)
            });
            let under = div().absolute().inset(-plate.spread).rounded(px(radius) + plate.spread).bg(plate.fill).shadow(plate.shadows);
            let letter = div()
                .relative()
                .size_full()
                .rounded(px(radius))
                .flex()
                .items_center()
                .justify_center()
                .bg(tint)
                .text_size(px(size * 0.44))
                .line_height(px(size * 0.44))
                .font_weight(FontWeight::BOLD)
                .text_color(white_a(0.92))
                .child(initial);
            base.child(under).child(letter).child(div().absolute().inset_0().rounded(px(radius)).border_1().border_color(white_a(0.07)))
        }
    }
}

fn pill(text: SharedString, tint: u32, line: Hsla) -> gpui::Div {
    div()
        .flex_shrink_0()
        .h(px(19.))
        .px(px(7.))
        .rounded(px(6.))
        .border_1()
        .border_color(line)
        .flex()
        .items_center()
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(tint))
        .whitespace_nowrap()
        .child(text)
}

fn new_badge() -> gpui::Div {
    div()
        .flex_shrink_0()
        .h(px(17.))
        .px(px(5.))
        .rounded(px(4.))
        .bg(c(PRIMARY))
        .flex()
        .items_center()
        .text_size(px(9.5))
        .font_weight(FontWeight::EXTRA_BOLD)
        .text_color(c(0x04140d))
        .child(t::hub_new().to_uppercase())
}

fn official_tick(size: f32) -> gpui::Svg {
    glyph("vector-check", size, c(PRIMARY))
}

fn members_line(l: &Listing) -> gpui::Div {
    members_line_of(l, t::hub_members(l.members() as i64))
}

fn members_line_of(l: &Listing, text: impl Into<SharedString>) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap(px(5.))
        .text_size(px(12.))
        .text_color(c(MUTE))
        .whitespace_nowrap()
        .child(glyph("users-multi", 13., c(MUTE)))
        .child(text.into())
}

fn button(id: impl Into<SharedString>, label: SharedString, accent: bool, tall: f32) -> gpui::Stateful<gpui::Div> {
    button_with(id, label, accent, tall, None)
}

fn button_with(id: impl Into<SharedString>, label: SharedString, accent: bool, tall: f32, icon_name: Option<&str>) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id.into())
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .gap(px(7.))
        .h(px(tall))
        .px(px(14.))
        .rounded(px(10.))
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .cursor_pointer()
        .map(|d| {
            if accent {
                d.bg(c(ACCENT)).text_color(c(0x04140d)).hover(|s| s.opacity(0.92))
            } else {
                d.bg(c(0x08110c)).border_1().border_color(c(0x2f3a34)).text_color(c(0xe9fff4)).hover(|s| s.border_color(c(PRIMARY)))
            }
        })
        .children(icon_name.map(|n| glyph(n, 14., if accent { c(0x04140d) } else { c(0xe9fff4) })))
        .child(label)
}

fn copy_square(copied: Option<web_time::Instant>, key: impl Into<SharedString>, id: u64, size: f32, on: &OnAct) -> gpui::Stateful<gpui::Div> {
    let key = key.into();
    let Some(at) = copied else {
        return square(key, "copy", size).tip(t::hub_copy_link()).on_click(click(on, move || Act::Copy(id)));
    };
    let check = svg().path("icons/check.svg").size(px(size * 0.46)).text_color(c(PRIMARY));
    let check = crate::kit::rise(SharedString::from(format!("{key}-ok-{at:?}")), check, 260, (0., 0., 0.4), crate::kit::bezier(0.34, 1.56, 0.64, 1.));
    div()
        .id(key)
        .flex_shrink_0()
        .size(px(size))
        .rounded(px(9.))
        .border_1()
        .border_color(ca(89, 252, 179, 0.35))
        .bg(ca(89, 252, 179, 0.08))
        .flex()
        .items_center()
        .justify_center()
        .child(check)
}

fn square(id: impl Into<SharedString>, icon_name: &str, size: f32) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id.into())
        .flex_shrink_0()
        .size(px(size))
        .rounded(px(9.))
        .border_1()
        .border_color(c(LINE_2))
        .bg(c(0x0d0d0d))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_color(c(DIM))
        .hover(|s| s.text_color(c(0xffffff)).border_color(c(0x444444)))
        .child(svg().path(SharedString::from(format!("icons/{icon_name}.svg"))).size(px(size * 0.42)).text_color(c(DIM)))
}

/// Join, Joining or Joined for one listing.
fn join_control(joining: bool, joined: bool, l: &Listing, key: &str, on: &OnAct, big: bool) -> AnyElement {
    let tall = if big { 40. } else { 34. };
    if joining {
        return button(SharedString::from(format!("hub-joining-{key}-{}", l.id)), t::hub_joining(), false, tall)
            .cursor_default()
            .into_any_element();
    }
    if joined {
        let id = l.id;
        return div()
            .id(SharedString::from(format!("hub-joined-{key}-{}", l.id)))
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(5.))
            .h(px(tall))
            .px(px(8.))
            .rounded(px(10.))
            .text_size(px(12.5))
            .text_color(c(0x9a9a9a))
            .cursor_pointer()
            .hover(|s| s.bg(white_a(0.04)))
            .on_click(click(on, move || Act::Details(id)))
            .child(glyph("check", 13., c(PRIMARY)))
            .child(t::hub_joined())
            .into_any_element();
    }
    let id = l.id;
    let green = l.official || big;
    button_with(SharedString::from(format!("hub-join-{key}-{}", l.id)), if big { t::hub_join_community() } else { t::hub_join() }, green, tall, Some("user-plus"))
    .on_click(click(on, move || Act::Join(id)))
    .into_any_element()
}

/// What one card shows, owned, for its build to run only when this changes.
struct Face {
    l: Listing,
    desc: String,
    why: Option<SharedString>,
    fresh: bool,
    wash: Option<Hsla>,
    joining: bool,
    joined: bool,
    copied: Option<web_time::Instant>,
    tight: bool,
}

impl Hash for Face {
    fn hash<H: Hasher>(&self, h: &mut H) {
        let Face { l, desc, why, fresh, wash, joining, joined, copied, tight } = self;
        (l, desc, why, fresh, joining, joined, copied, tight).hash(h);
        wash.map(|w| [w.h, w.s, w.l, w.a].map(f32::to_bits)).hash(h);
    }
}

fn face(h: &Hub, l: &Listing, why: Option<SharedString>, grid: bool, tr: &dyn Fn(&Listing) -> Option<String>) -> Face {
    Face {
        desc: tr(l).unwrap_or_else(|| l.description.clone()),
        fresh: h.fresh(l),
        wash: h.wash.get(&l.id).copied(),
        joining: h.joining == Some(l.id),
        joined: h.joined(l),
        copied: h.copied_at(l.id),
        tight: grid && h.tight.get(),
        why,
        l: l.clone(),
    }
}

fn seen(v: impl Hash) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}

/// A card of the whole list, built only near the screen.
fn card_near(h: &Hub, l: &Listing, least: f32, key: &'static str, tr: &dyn Fn(&Listing) -> Option<String>, on: &OnAct) -> AnyElement {
    let place = h.place(key, l.id);
    let child = place.near(&h.scroll, least).then(|| card_of(face(h, l, None, true, tr), key, None, on));
    crate::lazy::lazy_near(slot_style(CARD_TALL, None), child, Some((place, h.scroll.clone()))).into_any_element()
}

fn card_style(face: &Face, width: Option<f32>) -> gpui::StyleRefinement {
    slot_style(face.tall(), width)
}

fn slot_style(tall: f32, width: Option<f32>) -> gpui::StyleRefinement {
    let style = gpui::StyleRefinement::default().h(px(tall));
    match width {
        Some(w) => style.w(px(w)).flex_shrink_0(),
        None => style.w_full(),
    }
}

/// A card as a pure keyed subtree: scrolls, hovers elsewhere and changes elsewhere in the app
/// replay it, so its key is everything it reads.
fn card_of(face: Face, key: &'static str, width: Option<f32>, on: &OnAct) -> AnyElement {
    let style = card_style(&face, width);
    let on = on.clone();
    gpui::keyed(SharedString::from(format!("hub-card-{key}-{}", face.l.id)), seen(&face), style, move |_, _| face.draw(key, &on)).pure().into_any_element()
}

impl Face {
    fn tall(&self) -> f32 {
        if self.why.is_some() { CARD_WHY_TALL } else { CARD_TALL }
    }

    fn draw(self, key: &str, on: &OnAct) -> AnyElement {
        let Face { l, desc, why, fresh, wash, joining, joined, copied, tight } = self;
        let id = l.id;
        let (tag, tint, line) = if l.official {
            (t::hub_official(), PRIMARY, ca(31, 90, 66, 1.))
        } else {
            (category_label(&l.category), category_tint(&l.category), c(0x2c2c2c))
        };
        let art = icon_of(l.icon.clone(), &l.name, 52., wash, gpui::Plate { fill: c(0x151515), rim: Some(white_a(0.07)), spread: px(0.), shadows: Vec::new() });
        div()
            .id(SharedString::from(format!("hub-card-{key}-{id}")))
            .size_full()
            .flex()
            .flex_col()
            .gap(px(11.))
            .p(px(15.))
            .rounded(px(16.))
            .bg(c(CARD))
            .border_1()
            .border_color(if l.official { ca(89, 252, 179, 0.32) } else { white_a(0.08) })
            .cursor_pointer()
            .hover(|s| s.bg(c(CARD_HI)).border_color(white_a(0.2)))
            .on_click(click(on, move || Act::Details(id)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(art)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(div().min_w_0().truncate().text_size(px(14.5)).line_height(px(20.)).font_weight(FontWeight::BOLD).text_color(c(0xffffff)).child(l.name.clone()))
                                    .when(l.official, |d| d.child(official_tick(16.))),
                            )
                            .child(
                                div()
                                    .mt(px(5.))
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(pill(tag, tint, line))
                                    .when(fresh, |d| d.child(new_badge())),
                            ),
                    ),
            )
            .child(div().h(px(39.)).text_size(px(13.)).line_height(px(19.5)).text_color(c(DIM)).line_clamp(2).text_ellipsis().child(desc))
            .when_some(why, |d, why| {
                d.child(
                    div()
                        .mt(px(-4.))
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .text_size(px(11.5))
                        .line_height(px(18.))
                        .text_color(c(0x6f8f80))
                        .child(glyph("sparkle", 12., c(0x6f8f80)))
                        .child(div().min_w_0().truncate().child(why)),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(div().flex_1().min_w_0().child(if tight { members_line_of(&l, l.members().to_string()) } else { members_line(&l) }))
                    .child(join_control(joining, joined, &l, key, on, false))
                    .child(copy_square(copied, format!("hub-copy-{key}-{id}"), id, 34., on)),
            )
            .into_any_element()
    }
}

fn columns(inner: f32) -> usize {
    (((inner + GAP) / (CARD_MIN + GAP)).floor() as usize).clamp(1, 4)
}

fn grid(items: Vec<AnyElement>, cols: usize) -> gpui::Div {
    let mut g = div().flex().flex_col().gap(px(GAP));
    let mut it = items.into_iter().peekable();
    while it.peek().is_some() {
        let mut row = div().flex().gap(px(GAP));
        for i in 0..cols {
            match it.next() {
                Some(el) => row = row.child(div().flex_1().min_w_0().child(el)),
                None => row = row.child(div().flex_1().min_w_0().when(i == usize::MAX, |d| d)),
            }
        }
        g = g.child(row);
    }
    g
}

fn kicker(text: SharedString, color: Hsla) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap(px(7.))
        .text_size(px(11.5))
        .font_weight(FontWeight::BOLD)
        .text_color(color)
        .child(glyph("sparkle", 13., color))
        .child(crate::kit::spaced(text.to_uppercase(), 11.5 * 0.08))
}

fn spot_card(h: &Hub, (l, why): &(&Listing, SharedString), enter: bool, on: &OnAct) -> AnyElement {
    let wash = h.wash.get(&l.id).copied().unwrap_or(c(PRIMARY));
    let id = l.id;
    let narrow = h.slim;
    let art = if narrow { 64. } else { 148. };
    let body = div()
        .flex()
        .items_center()
        .gap(px(36.))
        .px(px(if narrow { 18. } else { 40. }))
        .pt(px(if narrow { 18. } else { 30. }))
        .pb(px(if narrow { 44. } else { 48. }))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .when(narrow, |d| d.child(div().mb(px(12.)).child(icon(h, l, art))))
                .child(kicker(why.clone(), if l.official { c(PRIMARY) } else { c(0x9fd8ff) }))
                .child(
                    div()
                        .mt(px(10.))
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(div().min_w_0().truncate().text_size(px(if narrow { 22. } else { 32. })).line_height(px(if narrow { 30. } else { 42. })).font_weight(FontWeight::EXTRA_BOLD).text_color(c(0xffffff)).child(l.name.clone()))
                        .when(l.official, |d| d.child(official_tick(if narrow { 19. } else { 24. }))),
                )
                .when(!narrow, |d| {
                    d.child(div().mt(px(8.)).max_w(px(560.)).h(px(44.)).text_size(px(15.)).line_height(px(22.)).text_color(white_a(0.72)).line_clamp(2).text_ellipsis().child(l.description.clone()))
                })
                .child(
                    div()
                        .mt(px(16.))
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(join_control(h.joining == Some(l.id), h.joined(l), l, "spot", on, true))
                        .when(!narrow, |d| {
                            d.child(
                                button("hub-spot-view", t::hub_view(), false, 40.)
                                    .bg(white_a(0.06))
                                    .border_color(white_a(0.14))
                                    .on_click(click(on, move || Act::Details(id))),
                            )
                        })
                        .child(
                            div()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .text_size(px(13.))
                                .text_color(c(0x9a9a9a))
                                .child(glyph("users-multi", 14., c(0x9a9a9a)))
                                .child(div().min_w_0().truncate().child(format!("{} · {}", t::hub_members(l.members() as i64), category_label(&l.category)))),
                        ),
                ),
        )
        .when(!narrow, |d| {
            let cast = gpui::BoxShadow {
                color: ca(0, 0, 0, 0.6),
                offset: gpui::point(px(0.), px(20.)),
                blur_radius: px(60.),
                spread_radius: px(0.),
                inset: false,
            };
            d.child(icon_framed(h, l, art, px(0.), vec![cast], c(0x151515)))
        });
    let body = if enter {
        crate::kit::rise(SharedString::from(format!("hub-spot-{id}")), body, 450, (24., 0., 1.), crate::kit::bezier(0.22, 1., 0.36, 1.))
    } else {
        body.into_any_element()
    };
    div()
        .id("hub-spot")
        .flex_1()
        .relative()
        .overflow_hidden()
        .rounded(px(20.))
        .border_1()
        .border_color(white_a(0.09))
        .bg(c(0x060606))
        .cursor_pointer()
        .on_click(click(on, move || Act::Details(id)))
        .child(div().absolute().inset_0().bg(gpui::linear_gradient(
            90.,
            gpui::linear_color_stop(ca(3, 3, 3, 0.), 0.2),
            gpui::linear_color_stop(wash.opacity(0.55), 1.),
        )))
        .child(div().absolute().inset_0().bg(gpui::linear_gradient(
            90.,
            // Near-black rather than black, so the fade under the text follows the ground.
            gpui::linear_color_stop(ca(3, 3, 3, 0.93), 0.),
            gpui::linear_color_stop(ca(3, 3, 3, 0.15), 1.),
        )))
        .child(body)
        .into_any_element()
}

fn spotlight(h: &Hub, on: &OnAct) -> Option<AnyElement> {
    let slides = h.slides();
    let count = slides.len();
    let at = h.spot.min(count.checked_sub(1)?);
    let narrow = h.slim;
    let mut dots = div().absolute().left(px(if narrow { 18. } else { 40. })).bottom(px(18.)).flex().items_center().gap(px(6.));
    for i in 0..slides.len() {
        dots = dots.child(
            div()
                .id(SharedString::from(format!("hub-dot-{i}")))
                .h(px(7.))
                .w(px(crate::kit::ease(SharedString::from(format!("hub-dot-{i}")), if i == at { 22. } else { 7. }, 0.3, crate::kit::bezier(0.22, 1., 0.36, 1.))))
                .rounded(px(4.))
                .bg(if i == at { c(PRIMARY) } else { c(0x3a3a3a) })
                .cursor_pointer()
                .on_click(click(on, move || Act::Spot(i))),
        );
    }
    let arrows = (!narrow).then(|| {
        div()
            .absolute()
            .right(px(18.))
            .bottom(px(16.))
            .flex()
            .gap(px(6.))
            .child(square("hub-spot-prev", "chevron-left", 30.).bg(ca(3, 3, 3, 0.4)).tip(t::hub_previous()).on_click(click(on, || Act::SpotStep(false))))
            .child(square("hub-spot-next", "chevron-right", 30.).bg(ca(3, 3, 3, 0.4)).tip(t::hub_next()).on_click(click(on, || Act::SpotStep(true))))
    });
    // A touch leaves the pointer behind, which is no hover to hold the turn for.
    let (on_in, on_out, on_swipe) = (on.clone(), on.clone(), on.clone());
    Some(
        h.swipe
            .frame("hub-spot-pane", |beside| {
                let i = match beside {
                    None => at,
                    Some(true) => (at + 1) % count,
                    Some(false) => (at + count - 1) % count,
                };
                spot_card(h, &slides[i], beside.is_none() && !h.swipe.arrived, on)
            })
            .mb(px(26.))
            .on_hover(move |hovered, w, cx| if *hovered { on_in(Act::SpotHold(!w.last_input_was_touch()), w, cx) } else { on_out(Act::SpotHold(false), w, cx) })
            .on_scroll(move |e, w, cx| on_swipe(Act::SpotSwipe(e.clone()), w, cx))
            .child(dots)
            .children(arrows)
            .into_any_element(),
    )
}

fn welcome(h: &Hub, shown: usize, on: &OnAct) -> AnyElement {
    let mut chips = div().flex().flex_wrap().gap(px(10.)).mb(px(22.));
    for (cat, n) in h.categories_by_size() {
        let on_now = h.cats.contains(&cat);
        let pick = cat.clone();
        chips = chips.child(
            div()
                .id(SharedString::from(format!("hub-welcome-{cat}")))
                .h(px(44.))
                .pl(px(14.))
                .pr(px(18.))
                .rounded(px(22.))
                .border_1()
                .border_color(if on_now { c(0xe9fff4) } else { white_a(0.16) })
                .bg(if on_now { c(0xe9fff4) } else { c(0x141716) })
                .when(!on_now, |d| d.hover(|s| s.bg(c(0x1c201e)).border_color(white_a(0.28))))
                .text_color(if on_now { c(0x04140d) } else { c(0xcfe3d9) })
                .flex()
                .items_center()
                .gap(px(9.))
                .text_size(px(14.5))
                .font_weight(FontWeight::SEMIBOLD)
                .cursor_pointer()
                .on_click(click(on, move || Act::WelcomePick(pick.clone())))
                .child(
                    div()
                        .size(px(20.))
                        .rounded_full()
                        .border_1()
                        .border_color(if on_now { c(0x04140d) } else { c(0x3d4d45) })
                        .bg(if on_now { c(0x04140d) } else { ca(0, 0, 0, 0.) })
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(on_now, |d| d.child(glyph("check", 11., c(0xe9fff4)))),
                )
                .child(category_label(&cat))
                .child(div().text_size(px(12.5)).font_weight(FontWeight::MEDIUM).opacity(0.55).child(n.to_string())),
        );
    }
    let cta = if h.cats.is_empty() { t::hub_welcome_everything() } else { t::hub_welcome_show(shown as i64) };
    div()
        .id("hub-welcome")
        .relative()
        .rounded(px(20.))
        .border_1()
        .border_color(ca(89, 252, 179, 0.14))
        .bg(gpui::linear_gradient(
            160.,
            gpui::linear_color_stop(ca(51, 219, 152, 0.055), 0.),
            gpui::linear_color_stop(c(0x070a08), 0.55),
        ))
        .px(px(if h.slim { 20. } else { 30. }))
        .py(px(28.))
        .mb(px(22.))
        .child(
            square("hub-welcome-close", "x", 30.)
                .absolute()
                .right(px(16.))
                .top(px(16.))
                .border_0()
                .bg(ca(0, 0, 0, 0.))
                .tip(t::hub_close())
                .on_click(click(on, || Act::WelcomeSkip)),
        )
        .child(kicker(t::hub_welcome_kicker(), c(PRIMARY)))
        .child(div().mt(px(8.)).mb(px(6.)).text_size(px(28.)).font_weight(FontWeight::EXTRA_BOLD).text_color(c(0xffffff)).child(t::hub_welcome_title()))
        .child(div().mb(px(20.)).max_w(px(640.)).text_size(px(14.5)).line_height(px(22.)).text_color(c(0x9fb2a8)).child(t::hub_welcome_text()))
        .child(chips)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(14.))
                .child(button("hub-welcome-done", cta, true, 42.).px(px(22.)).text_size(px(14.)).on_click(click(on, || Act::WelcomeDone)))
                .when(!h.cats.is_empty(), |d| d.child(
                    div()
                        .id("hub-welcome-skip")
                        .text_size(px(14.))
                        .text_color(c(0x8f8f8f))
                        .cursor_pointer()
                        .hover(|s| s.text_color(c(0xffffff)))
                        .on_click(click(on, || Act::WelcomeSkip))
                        .child(t::hub_welcome_skip()),
                ))
                .when(!h.slim, |d| d.child(div().flex_1()).child(div().text_size(px(12.)).text_color(c(0x5f6f67)).child(t::hub_welcome_note()))),
        )
        .into_any_element()
}

fn dropdown_button(id: &'static str, icon_name: &str, label: SharedString, value: SharedString, open: bool, on: &OnAct, menu: Menu) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(8.))
        .h(px(36.))
        .px(px(12.))
        .rounded(px(10.))
        .border_1()
        .border_color(if open { c(0x444444) } else { c(LINE_2) })
        .bg(c(0x0a0a0a))
        .text_size(px(13.))
        .text_color(c(0xcfcfcf))
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(|s| s.border_color(c(0x444444)))
        .on_click(click(on, move || Act::Menu(menu)))
        .child(glyph(icon_name, 14., c(0xcfcfcf)))
        .child(div().text_color(c(MUTE)).child(label))
        .child(value)
        .child(glyph("chevron-down", 13., c(0x777777)))
}

fn menu_row(id: SharedString, label: SharedString, hint: Option<SharedString>, count: Option<usize>, checked: bool, boxed: bool, act: Act, on: &OnAct) -> AnyElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(10.))
        .min_h(px(34.))
        .py(px(6.))
        .px(px(10.))
        .rounded(px(8.))
        .cursor_pointer()
        .hover(|s| s.bg(c(0x1c1c1c)))
        .on_click(click(on, move || act.clone()))
        .when(boxed, |d| {
            d.child(
                div()
                    .size(px(16.))
                    .rounded(px(5.))
                    .border_1()
                    .border_color(if checked { c(PRIMARY) } else { c(0x444444) })
                    .bg(if checked { c(PRIMARY) } else { ca(0, 0, 0, 0.) })
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(checked, |d| d.child(glyph("check", 11., c(0x04140d)))),
            )
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().text_size(px(13.)).text_color(c(0xdddddd)).child(label))
                .when_some(hint, |d, h| d.child(div().mt(px(2.)).text_size(px(11.5)).line_height(px(15.)).text_color(c(MUTE)).child(h))),
        )
        .when_some(count, |d, n| d.child(div().text_size(px(12.)).text_color(c(0x777777)).child(n.to_string())))
        .when(checked && !boxed, |d| d.child(glyph("check", 14., c(PRIMARY))))
        .into_any_element()
}

fn menu_panel(h: &Hub, menu: Menu, on: &OnAct) -> AnyElement {
    let counts = h.counts();
    let mut p = div()
        .id(SharedString::from(format!("hub-menu-{menu:?}")))
        .occlude()
        .absolute()
        .top(px(42.))
        .right_0()
        .w(px(match menu {
            Menu::Size => 220.,
            Menu::Sort => 280.,
            Menu::Categories => 260.,
        }))
        .max_h(px((h.menu_room.get() - 42. - 12.).max(140.)))
        .overflow_y_scroll()
        .p(px(6.))
        .rounded(px(12.))
        .bg(c(0x121212))
        .border_1()
        .border_color(c(LINE_2))
        .shadow(vec![gpui::BoxShadow {
            color: ca(0, 0, 0, 0.7),
            offset: gpui::point(px(0.), px(18.)),
            blur_radius: px(50.),
            spread_radius: px(0.),
            inset: false,
        }])
        .on_mouse_down_out({
            let on = on.clone();
            move |_, w, cx| on(Act::CloseMenu, w, cx)
        });
    match menu {
        Menu::Size => {
            for s in Size::ALL {
                let n = h.listings.iter().filter(|l| s.holds(l.members())).count();
                p = p.child(menu_row(SharedString::from(format!("hub-size-{s:?}")), s.label(), None, Some(n), h.size == s, false, Act::Size(s), on));
            }
        }
        Menu::Sort => {
            for s in Sort::ALL {
                p = p.child(menu_row(SharedString::from(format!("hub-sort-{s:?}")), s.label(), s.hint(), None, h.sort == s, false, Act::Sort(s), on));
            }
        }
        Menu::Categories => {
            for (cat, _) in h.categories_by_size() {
                let n = counts.get(cat.as_str()).copied().unwrap_or(0);
                let on_now = h.cats.contains(&cat);
                p = p.child(menu_row(SharedString::from(format!("hub-cat-{cat}")), category_label(&cat), None, Some(n), on_now, true, Act::Category(cat.clone()), on));
            }
            p = p.child(div().mt(px(6.)).pt(px(6.)).border_t_1().border_color(c(0x222222)).child(menu_row("hub-cat-clear".into(), t::hub_clear(), None, None, false, false, Act::ClearCategories, on)));
        }
    }
    let p = crate::kit::rise(SharedString::from(format!("hub-menu-in-{menu:?}")), p, 140, (0., -4., 0.97), crate::kit::bezier(0.22, 1., 0.36, 1.));
    gpui::deferred(p).with_priority(3).into_any_element()
}

fn toolbar(h: &Hub, on: &OnAct) -> AnyElement {
    let seg = |id: &'static str, icon_name: &str, label: SharedString, on_now: bool, act: Act| {
        div()
            .id(id)
            .flex()
            .items_center()
            .gap(px(7.))
            .h(px(30.))
            .px(px(13.))
            .rounded(px(8.))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .bg(if on_now { c(0x152a20) } else { ca(0, 0, 0, 0.) })
            .text_color(if on_now { c(PRIMARY) } else { c(0x9a9a9a) })
            .cursor_pointer()
            .on_click(click(on, move || act.clone()))
            .child(glyph(icon_name, 14., if on_now { c(PRIMARY) } else { c(0x9a9a9a) }))
            .child(label)
    };
    let menu_at = |menu: Menu, el: gpui::Stateful<gpui::Div>| {
        // Measured on every paint, so the room is known before a click opens the menu.
        let room = h.menu_room.clone();
        div()
            .relative()
            .child(el)
            .child(
                gpui::canvas(move |b, window, _| room.set(f32::from(window.viewport_size().height - b.bottom())), |_, _, _, _| {})
                    .absolute()
                    .size_full(),
            )
            .when(h.menu == Some(menu), |d| d.child(menu_panel(h, menu, on)))
    };
    let size_value = if h.size == Size::Any { t::hub_size_any() } else { h.size.label() };
    let cat_value: SharedString = if h.cats.is_empty() { t::hub_categories_all() } else { h.cats.len().to_string().into() };
    let hide = h.hide_joined;
    let segs = div()
        .flex()
        .p(px(3.))
        .rounded(px(11.))
        .border_1()
        .border_color(c(0x232323))
        .bg(c(0x080808))
        .child(seg("hub-by-cat", "grid", t::hub_by_category(), !h.all, Act::ByCategory))
        .child(seg("hub-all", "list", format!("{}  {}", t::hub_all_listed(), h.listings.len()).into(), h.all, Act::AllListed));
    let filters = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.))
        .child(menu_at(Menu::Size, dropdown_button("hub-size", "users-multi", t::hub_size(), size_value, h.menu == Some(Menu::Size), on, Menu::Size)))
        .child(menu_at(Menu::Sort, dropdown_button("hub-sort", "sort", t::hub_sort(), h.sort.label(), h.menu == Some(Menu::Sort), on, Menu::Sort)))
        .child(menu_at(Menu::Categories, dropdown_button("hub-cats", "list", t::hub_categories(), cat_value, h.menu == Some(Menu::Categories), on, Menu::Categories)))
        .child(
            div()
                .id("hub-hide")
                .flex()
                .items_center()
                .gap(px(8.))
                .h(px(36.))
                .px(px(12.))
                .rounded(px(10.))
                .border_1()
                .border_color(if hide { ca(31, 90, 66, 1.) } else { c(LINE_2) })
                .bg(c(0x0a0a0a))
                .text_size(px(13.))
                .text_color(if hide { c(0xe9fff4) } else { c(0xcfcfcf) })
                .cursor_pointer()
                .on_click(click(on, || Act::HideJoined))
                .child(
                    div()
                        .relative()
                        .w(px(28.))
                        .h(px(16.))
                        .rounded(px(8.))
                        .bg(if hide { c(ACCENT) } else { c(0x333333) })
                        .child(div().absolute().top(px(2.)).left(px(if hide { 14. } else { 2. })).size(px(12.)).rounded_full().bg(c(0xffffff))),
                )
                .child(t::hub_hide_joined()),
        );
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.))
        .mb(px(12.))
        .child(segs)
        .child(div().flex_1())
        .child(filters)
        .into_any_element()
}

fn pills(h: &Hub, q: &str, shown: usize, on: &OnAct) -> Option<AnyElement> {
    let mut items: Vec<(SharedString, Act)> = h.cats.iter().map(|c| (category_label(c), Act::Category(c.clone()))).collect();
    if h.size != Size::Any {
        items.push((h.size.label(), Act::Size(Size::Any)));
    }
    if h.hide_joined {
        items.push((t::hub_hiding_joined(), Act::HideJoined));
    }
    if !q.is_empty() {
        items.push((format!("“{q}”").into(), Act::ClearSearch));
    }
    if items.is_empty() {
        return None;
    }
    let mut row = div().flex().flex_wrap().items_center().gap(px(8.)).mb(px(16.));
    for (i, (label, act)) in items.into_iter().enumerate() {
        row = row.child(
            div()
                .id(SharedString::from(format!("hub-pill-{i}")))
                .flex()
                .items_center()
                .gap(px(6.))
                .h(px(28.))
                .pl(px(12.))
                .pr(px(8.))
                .rounded(px(14.))
                .border_1()
                .border_color(c(0x2f3a34))
                .bg(c(0x08110c))
                .text_size(px(12.5))
                .text_color(c(0xd6f5e6))
                .cursor_pointer()
                .on_click(click(on, move || act.clone()))
                .child(label)
                .child(glyph("x", 12., c(0xd6f5e6))),
        );
    }
    Some(
        row.child(
            div()
                .id("hub-clear-all")
                .text_size(px(12.5))
                .text_color(c(0x8f8f8f))
                .cursor_pointer()
                .hover(|s| s.text_color(c(0xffffff)))
                .on_click(click(on, || Act::ClearAll))
                .child(t::hub_clear_all()),
        )
        .child(div().flex_1())
        .child(div().text_size(px(12.5)).text_color(c(MUTE)).child(t::hub_results(shown as i64, h.listings.len() as i64)))
        .into_any_element(),
    )
}

fn shelf_head(key: &'static str, title: SharedString, sub: Option<SharedString>, count: usize, page: usize, pages: usize, see: Act, on: &OnAct, slim: bool) -> gpui::Div {
    let arrows = !slim && pages > 1;
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .mb(px(12.))
        .child(div().text_size(px(12.)).font_weight(FontWeight::BOLD).text_color(c(0x9a9a9a)).child(crate::kit::spaced(title.to_uppercase(), 12. * 0.09)))
        .when(count > 4, |d| d.child(div().text_size(px(12.)).text_color(c(0x666666)).child(count.to_string())))
        .when_some(sub.filter(|_| !slim), |d, s| d.child(div().text_size(px(12.5)).text_color(c(0x6f7f77)).child(s)))
        .child(div().flex_1())
        .child(
            div()
                .id(SharedString::from(format!("hub-see-{key}")))
                .flex()
                .items_center()
                .gap(px(2.))
                .text_size(px(12.5))
                .text_color(c(0x9a9a9a))
                .cursor_pointer()
                .hover(|s| s.text_color(c(0xffffff)))
                .on_click(click(on, move || see.clone()))
                .child(t::hub_see_all())
                .child(glyph("chevron-right", 13., c(0x9a9a9a))),
        )
        .when(arrows, |d| {
            d.child(square(SharedString::from(format!("hub-prev-{key}")), "chevron-left", 28.).opacity(if page > 0 { 1. } else { 0.35 }).on_click(click(on, move || Act::Page(key, false))))
                .child(square(SharedString::from(format!("hub-next-{key}")), "chevron-right", 28.).opacity(if page + 1 < pages { 1. } else { 0.35 }).on_click(click(on, move || Act::Page(key, true))))
        })
}

#[allow(clippy::too_many_arguments)]
fn shelf(h: &Hub, key: &'static str, title: SharedString, sub: Option<SharedString>, list: Vec<(&Listing, Option<SharedString>)>, see: Act, cols: usize, tr: &dyn Fn(&Listing) -> Option<String>, on: &OnAct) -> Option<AnyElement> {
    if list.is_empty() {
        return None;
    }
    let total = list.len();
    if h.slim {
        let tall_of = |why: &Option<SharedString>| if why.is_some() { CARD_WHY_TALL } else { CARD_TALL };
        let tall = list.iter().map(|(_, why)| tall_of(why)).fold(0., f32::max);
        let slot = gpui::StyleRefinement::default().w_full().h(px(SHELF_HEAD + SHELF_GAP + tall + SHELF_UNDER)).mb(px(24.));
        let place = h.place(key, 0);
        let shelf = place.near(&h.scroll, h.shelved.replace(h.shelved.get() + 1) as f32 * (SHELF_HEAD + SHELF_GAP + CARD_TALL)).then(|| {
            let across = h.rows.borrow_mut().entry(key).or_default().clone();
            let faces: Vec<(f32, Option<Face>)> = list
                .into_iter()
                .enumerate()
                .map(|(i, (l, why))| {
                    let near = crate::lazy::near_across(&across, i as f32 * (SLIM_CARD + SLIM_GAP), SLIM_CARD, h.wide.get());
                    (tall_of(&why), near.then(|| face(h, l, why, false, tr)))
                })
                .collect();
            let built: Vec<_> = faces.iter().map(|(_, f)| f).collect();
            let key_of = seen((built, &title, total, f32::from(across.offset().x).to_bits()));
            let on = on.clone();
            let kept = slot_style(SHELF_HEAD + SHELF_GAP + tall + SHELF_UNDER, None);
            gpui::keyed(SharedString::from(format!("hub-shelf-kept-{key}")), key_of, kept, move |_, _| {
                let mut row = div().id(SharedString::from(format!("hub-shelf-{key}"))).flex().gap(px(SLIM_GAP)).overflow_x_scroll().track_scroll(&across);
                for (tall, face) in faces {
                    row = row.child(match face {
                        Some(f) => card_of(f, key, Some(SLIM_CARD), &on),
                        None => div().w(px(SLIM_CARD)).h(px(tall)).flex_shrink_0().into_any_element(),
                    });
                }
                let head = shelf_head(key, title, sub, total, 0, 1, see, &on, true).h(px(SHELF_HEAD)).mb(px(SHELF_GAP));
                div().child(head).child(row.pb(px(SHELF_UNDER))).into_any_element()
            })
            .pure()
            .into_any_element()
        });
        return Some(crate::lazy::lazy_near(slot, shelf, Some((place, h.scroll.clone()))).into_any_element());
    }
    let pages = total.div_ceil(cols);
    let page = h.pages.get(key).copied().unwrap_or(0).min(pages - 1);
    let faces: Vec<Face> = list.into_iter().skip(page * cols).take(cols).map(|(l, why)| face(h, l, why, true, tr)).collect();
    let (turn, fwd) = (h.turn, h.paged_fwd);
    let head = if pages > 1 { SHELF_HEAD_ARROWS } else { SHELF_HEAD };
    let tall = head + SHELF_GAP + faces.iter().map(Face::tall).fold(0., f32::max);
    let key_of = seen((&faces, &title, &sub, total, page, pages, cols, turn, fwd));
    let style = gpui::StyleRefinement::default().w_full().h(px(tall));
    let slot = style.clone().mt(px(18.)).mb(px(26.));
    let on = on.clone();
    let shelf = gpui::keyed(SharedString::from(format!("hub-shelf-kept-{key}")), key_of, style, move |_, _| {
        let items = faces.into_iter().map(|f| card_of(f, key, None, &on)).collect();
        div()
            .child(shelf_head(key, title, sub, total, page, pages, see, &on, false).h(px(head)).mb(px(SHELF_GAP)))
            .child(crate::kit::rise(
                SharedString::from(format!("hub-shelf-{key}-{page}-{turn}")),
                grid(items, cols),
                260,
                (if fwd { 18. } else { -18. }, 0., 1.),
                crate::kit::bezier(0.22, 1., 0.36, 1.),
            ))
            .into_any_element()
    });
    Some(crate::lazy::lazy(slot, shelf.pure().into_any_element()).into_any_element())
}

fn shelf_key(cat: &str) -> &'static str {
    CATEGORIES.iter().find(|c| **c == cat).copied().unwrap_or(OTHER)
}

fn empty(title: SharedString, text: SharedString, button_act: Option<(SharedString, Act)>, on: &OnAct) -> AnyElement {
    div()
        .py(px(80.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.))
        .child(div().text_size(px(17.)).font_weight(FontWeight::SEMIBOLD).text_color(c(0xffffff)).child(title))
        .child(div().max_w(px(420.)).text_center().text_size(px(14.)).line_height(px(21.)).text_color(c(0x8a8a8a)).child(text))
        .when_some(button_act, |d, (label, act)| d.child(button("hub-empty-act", label, false, 38.).mt(px(10.)).on_click(click(on, move || act.clone()))))
        .into_any_element()
}

fn header(h: &Hub, on: &OnAct, cx: &App) -> AnyElement {
    let has_query = !h.search.read(cx).text().is_empty();
    let search = div()
        .relative()
        .w(px(if h.slim { 0. } else { 300. }))
        .when(h.slim, |d| d.flex_1())
        .h(px(36.))
        .rounded(px(10.))
        .border_1()
        .border_color(c(0x262626))
        .bg(c(0x080808))
        .pl(px(36.))
        .pr(px(if has_query { 32. } else { 12. }))
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(h.search.clone()))
        .child(glyph("search", 15., c(0x777777)).absolute().left(px(12.)).top(px(10.)))
        .when(has_query, |d| {
            d.child(
                div()
                    .id("hub-search-clear")
                    .absolute()
                    .right(px(9.))
                    .top(px(9.))
                    .size(px(16.))
                    .cursor_pointer()
                    .on_click(click(on, || Act::ClearSearch))
                    .child(glyph("x", 16., c(0x8a8a8a))),
            )
        });
    let brand = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(div().size(px(32.)).rounded(px(10.)).bg(c(0x111111)).border_1().border_color(c(0x262626)).flex().items_center().justify_center().child(glyph("compass", 18., c(PRIMARY))))
        .child(div().text_size(px(17.)).font_weight(FontWeight::BOLD).text_color(c(0xffffff)).whitespace_nowrap().child(t::hub_title()));
    if h.slim {
        return div()
            .flex_none()
            .px(px(16.))
            .pt(px(10.))
            .pb(px(12.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(div().flex().items_center().gap(px(10.)).child(brand).child(div().flex_1()).child(list_yours(on)))
            .child(div().flex().child(search))
            .into_any_element();
    }
    div()
        .flex_none()
        .h(px(64.))
        .px(px(32.))
        .flex()
        .items_center()
        .gap(px(14.))
        .border_b_1()
        .border_color(c(0x121212))
        .child(brand)
        .child(div().flex_1())
        .child(search)
        .child(list_yours(on))
        .into_any_element()
}

fn list_yours(on: &OnAct) -> gpui::Stateful<gpui::Div> {
    div()
        .id("hub-list-yours")
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(6.))
        .h(px(36.))
        .px(px(12.))
        .rounded(px(10.))
        .border_1()
        .border_color(ca(31, 74, 55, 1.))
        .text_size(px(13.))
        .text_color(c(PRIMARY))
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(|s| s.bg(white_a(0.03)))
        .on_click(click(on, || Act::ListYours))
        .child(glyph("plus", 14., c(PRIMARY)))
        .child(t::hub_submit())
}

/// The page's main action: Open when this account holds the Community, else Join.
fn primary(h: &Hub, l: &Listing, on: &OnAct, tall: f32) -> gpui::Stateful<gpui::Div> {
    let id = l.id;
    if let Some(cid) = h.community_of(l) {
        return button_with("hub-open", t::hub_open_community(), false, tall, None)
            .bg(c(0x141414))
            .border_color(c(LINE_2))
            .on_click(click(on, move || Act::OpenCommunity(cid.clone())));
    }
    if h.joining == Some(id) {
        return button("hub-page-joining", t::hub_joining(), false, tall).cursor_default();
    }
    if h.joined(l) {
        return button_with("hub-page-joined", t::hub_joined(), false, tall, Some("check")).cursor_default();
    }
    button_with("hub-page-join", t::hub_join_community(), true, tall, Some("user-plus")).on_click(click(on, move || Act::Join(id)))
}

/// The banner: the icon blown up behind a heavy blur, fading into the page.
fn banner(h: &Hub, l: &Listing, width: f32, tall: f32, entering: bool) -> gpui::Div {
    let wash = h.wash.get(&l.id).copied().unwrap_or(c(0x2a2a2a));
    let base = div().absolute().inset_0().overflow_hidden();
    let art = match h.banners.get(&l.id).cloned() {
        Some(blur) => {
            let art = img(gpui::ImageSource::Render(blur)).absolute().left(px(-40.)).top(px(-40.)).w(px(width + 80.)).h(px(tall + 80.)).object_fit(ObjectFit::Cover);
            if entering {
                base.child(art.with_animation(SharedString::from(format!("hub-banner-{}", l.id)), gpui::Animation::new(std::time::Duration::from_millis(220)), |d, t| d.opacity(0.7 * t)))
            } else {
                base.child(art.opacity(0.7))
            }
        }
        None => base.bg(gpui::linear_gradient(180., gpui::linear_color_stop(wash.opacity(0.75), 0.), gpui::linear_color_stop(c(BG), 1.))),
    };
    div()
        .relative()
        .h(px(tall))
        .child(art)
        .child(div().absolute().inset_0().bg(gpui::linear_gradient(180., gpui::linear_color_stop(ca(3, 3, 3, 0.), 0.3), gpui::linear_color_stop(c(BG), 1.))))
}

fn round(id: &'static str, icon_name: &str, tip: SharedString) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .absolute()
        .top(px(16.))
        .size(px(36.))
        .rounded_full()
        .bg(ca(0, 0, 0, 0.45))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(ca(0, 0, 0, 0.65)))
        .tip(tip)
        .child(glyph(icon_name, 17., c(0xeeeeee)))
}

/// One listing's page: over the Hub on a wide window, the whole screen on a phone.
fn details(h: &Hub, l: &Listing, desc: AnyElement, width: f32, on: &OnAct, entering: bool) -> AnyElement {
    let id = l.id;
    let slim = h.slim;
    let since = crate::dates::at_secs(l.created_at as i64).map(|d| d.format("%b %Y").to_string()).unwrap_or_default();
    let (tag, tint) = (category_label(&l.category), category_tint(&l.category));
    let similar: Vec<&Listing> = h.similar.get(&id).into_iter().flatten().filter_map(|o| h.listing(*o)).collect();
    let similar_empty = similar.is_empty();
    let similar_w = ((if slim { width } else { 600f32.min(width - 40.) }) - if slim { 40. } else { 64. } - 20.) / 3.;
    let mut more = div().flex().gap(px(10.));
    for o in similar {
        let oid = o.id;
        more = more.child(
            div()
                .id(SharedString::from(format!("hub-similar-{oid}")))
                .w(px(similar_w))
                .min_w_0()
                .p(px(10.))
                .rounded(px(13.))
                .border_1()
                .border_color(c(0x1f1f1f))
                .bg(c(0x0b0b0b))
                .cursor_pointer()
                .hover(|s| s.border_color(c(0x333333)))
                .on_click(click(on, move || Act::Details(oid)))
                .child(icon(h, o, 36.))
                .child(div().mt(px(7.)).w_full().truncate().text_size(px(12.5)).line_height(px(17.)).font_weight(FontWeight::SEMIBOLD).text_color(c(0xffffff)).child(o.name.clone()))
                .when(!slim, |d| d.child(div().mt(px(2.)).text_size(px(11.5)).text_color(c(0x8a8a8a)).child(t::hub_members(o.members() as i64)))),
        );
    }
    let sheet_w = if slim { width } else { 600f32.min(width - 40.) };
    let tall = if slim { 210. } else { 220. };
    let art = if slim { 84. } else { 100. };
    let body = div()
        .relative()
        .px(px(20.))
        .when(!slim, |d| d.px(px(32.)))
        .mt(px(-56.))
        .pb(px(if slim { 110. } else { 32. }))
        .child(div().p(px(4.)).w(px(art + 8.)).child(icon_framed(h, l, art, px(4.), Vec::new(), c(BG))))
        .child(
            div()
                .mt(px(10.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(div().min_w_0().text_size(px(if slim { 24. } else { 26. })).line_height(px(30.)).font_weight(FontWeight::EXTRA_BOLD).text_color(c(0xffffff)).child(l.name.clone()))
                .when(l.official, |d| d.child(official_tick(20.))),
        )
        .child(
            div()
                .mt(px(8.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(pill(tag, tint, c(0x2c2c2c)))
                .child(div().min_w_0().truncate().text_size(px(12.5)).text_color(c(0x9a9a9a)).child(format!("{} · {}", t::hub_members(l.members() as i64), t::hub_since_short(since)))),
        )
        .child(div().mt(px(14.)).mb(px(18.)).child(desc))
        .when(!slim, |d| {
            d.child(
                div()
                    .mb(px(26.))
                    .flex()
                    .gap(px(10.))
                    .child(primary(h, l, on, 46.).flex_1().rounded(px(12.)).text_size(px(14.5)))
                    .child(copy_square(h.copied_at(id), "hub-page-copy", id, 46., on)),
            )
        })
        .when(!similar_empty, |d| {
            d.child(div().mb(px(8.)).text_size(px(12.)).font_weight(FontWeight::BOLD).text_color(c(0x7d7d7d)).child(crate::kit::spaced(t::hub_more_like().to_uppercase(), 12. * 0.09)))
                .child(more)
        });
    let close = round("hub-page-close", if slim { "chevron-left" } else { "x" }, t::hub_close()).on_click(click(on, || Act::CloseDetails));
    let close = if slim { close.left(px(16.)) } else { close.right(px(16.)) };
    let share = round("hub-page-share", "share-up", t::hub_share()).on_click(click(on, move || Act::Share(id)));
    let share = if slim { share.right(px(16.)) } else { share.right(px(60.)) };
    let pinned = slim.then(|| {
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .px(px(20.))
            .pt(px(14.))
            .pb(px(24.))
            .bg(gpui::linear_gradient(180., gpui::linear_color_stop(ca(3, 3, 3, 0.), 0.), gpui::linear_color_stop(c(BG), 0.3)))
            .flex()
            .gap(px(10.))
            .child(primary(h, l, on, 50.).flex_1().rounded(px(14.)).text_size(px(15.)).font_weight(FontWeight::BOLD))
            .child(copy_square(h.copied_at(id), "hub-page-copy", id, 50., on).rounded(px(14.)))
    });
    let scroller = div()
        .id("hub-page-scroll")
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&h.sheet_scroll)
        .child(banner(h, l, sheet_w, tall, entering))
        .child(body);
    let sheet = div()
        .id("hub-page")
        .occlude()
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .w(px(sheet_w))
        .bg(c(BG))
        .when(!slim, |d| d.border_l_1().border_color(c(0x222222)))
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(scroller)
        .child(crate::kit::lit(close))
        .child(crate::kit::lit(share))
        .children(pinned);
    let sheet = if entering {
        crate::kit::rise(SharedString::from(format!("hub-page-{id}")), sheet, 320, (if slim { 0. } else { 24. }, if slim { 16. } else { 0. }, 1.), crate::kit::bezier(0.22, 1., 0.36, 1.))
    } else {
        sheet.into_any_element()
    };
    div()
        .absolute()
        .inset_0()
        .child(
            div()
                .id("hub-page-scrim")
                .occlude()
                .absolute()
                .inset_0()
                .bg(ca(0, 0, 0, 0.6))
                .on_click(click(on, || Act::CloseDetails)),
        )
        .child(sheet)
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub fn view(h: &Hub, width: f32, desc: Option<AnyElement>, tr: &dyn Fn(&Listing) -> Option<String>, on: &OnAct, cx: &App) -> AnyElement {
    h.shelved.set(0);
    h.wide.set(width);
    let q = h.query(cx);
    let pad = if h.slim { 16. } else { 32. };
    let inner = (width.min(PAGE_MAX) - pad * 2.).max(200.);
    let cols = columns(inner);
    h.tight.set((inner - GAP * (cols - 1) as f32) / (cols as f32) < CARD_TIGHT);
    let filtered = h.filtered(&q);
    let mut page = div().w_full().max_w(px(PAGE_MAX)).mx_auto().px(px(pad)).pt(px(if h.slim { 4. } else { 24. })).pb(px(72.));
    if h.loading && h.listings.is_empty() {
        page = page.child(empty(t::hub_loading(), SharedString::default(), None, on));
    } else if !h.error.is_empty() && h.listings.is_empty() {
        page = page.child(empty(t::hub_failed(), t::hub_failed_text(), Some((t::hub_try_again(), Act::Retry)), on)).child(
            div().flex().justify_center().child(
                div()
                    .id("hub-open-web")
                    .text_size(px(13.))
                    .text_color(c(PRIMARY))
                    .cursor_pointer()
                    .on_click(click(on, || Act::OpenWeb))
                    .child(t::hub_open_web()),
            ),
        );
    } else {
        if !h.error.is_empty() {
            let ago = crate::moderation::ago(h.now.saturating_sub(h.saved_at).max(1));
            page = page.child(
                div()
                    .mb(px(16.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(14.))
                    .py(px(10.))
                    .rounded(px(12.))
                    .bg(ca(242, 180, 90, 0.07))
                    .border_1()
                    .border_color(ca(242, 180, 90, 0.22))
                    .text_size(px(13.))
                    .text_color(c(0xf2d3a0))
                    .child(div().flex_1().child(t::hub_offline(ago)))
                    .child(div().id("hub-retry").cursor_pointer().font_weight(FontWeight::SEMIBOLD).on_click(click(on, || Act::Retry)).child(t::hub_retry())),
            );
        }
        let filtering = h.filtering(&q);
        if h.welcome {
            page = page.child(welcome(h, filtered.len(), on));
        } else if !filtering && !h.all {
            page = page.children(spotlight(h, on));
        }
        page = page.child(toolbar(h, on)).children(pills(h, &q, filtered.len(), on));
        let mut res = div();
        if filtered.is_empty() {
            res = res.child(empty(t::hub_nothing(), t::hub_nothing_text(), Some((t::hub_clear_all(), Act::ClearAll)), on));
        } else if h.all || !q.is_empty() {
            let shown = filtered.len().min(h.shown);
            let items = filtered.iter().take(shown).enumerate().map(|(i, l)| card_near(h, l, (i / cols) as f32 * CARD_TALL, "all", tr, on)).collect();
            res = res.child(div().mt(px(8.)).child(grid(items, cols)));
            if filtered.len() > shown {
                let left = (filtered.len() - shown).min(SHOWN_STEP);
                res = res.child(div().mt(px(22.)).flex().justify_center().child(button("hub-more", t::hub_show_more(left as i64), false, 40.).px(px(20.)).on_click(click(on, || Act::More))));
            }
        } else {
            if !filtering {
                let picks: Vec<(&Listing, Option<SharedString>)> = h.picks().into_iter().map(|(l, w)| (l, Some(w))).collect();
                res = res.children(shelf(h, "picked", t::hub_shelf_picked(), None, picks, Act::SeeAll(None, None), cols, tr, on));
                let popular = h.listings.iter().take(12).map(|l| (l, None)).collect();
                res = res.children(shelf(h, "popular", t::hub_shelf_popular(), None, popular, Act::SeeAll(None, Some(Sort::Popular)), cols, tr, on));
                let mut newest: Vec<&Listing> = h.listings.iter().collect();
                newest.sort_by_key(|l| std::cmp::Reverse(l.created_at));
                let newest = newest.into_iter().take(8).map(|l| (l, None)).collect();
                res = res.children(shelf(h, "new", t::hub_shelf_new(), None, newest, Act::SeeAll(None, Some(Sort::Newest)), cols, tr, on));
            }
            for (cat, _) in h.categories_by_size() {
                let list: Vec<(&Listing, Option<SharedString>)> = filtered.iter().filter(|l| l.category == cat).map(|l| (*l, None)).collect();
                res = res.children(shelf(h, shelf_key(&cat), category_label(&cat), None, list, Act::SeeAll(Some(cat.clone()), None), cols, tr, on));
            }
        }
        page = page.child(crate::kit::rise(SharedString::from(format!("hub-results-{}", h.turn)), res, 300, (0., 10., 1.), crate::kit::bezier(0.22, 1., 0.36, 1.)));
    }
    let scroller = div()
        .id("hub-scroll")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .track_scroll(&h.scroll)
        .child(page);
    let sheet = h.details.and_then(|id| h.listing(id)).zip(desc).map(|(l, desc)| details(h, l, desc, width, on, true));
    let sheet = sheet.or_else(|| {
        let (id, at) = h.closing.filter(|_| !crate::motion::reduced())?;
        let l = h.listing(id)?;
        let desc = div().text_size(px(15.)).line_height(px(23.)).text_color(c(0xcfcfcf)).child(l.description.clone()).into_any_element();
        let noop: OnAct = Rc::new(|_, _, _| {});
        let page = details(h, l, desc, width, &noop, false);
        let slim = h.slim;
        Some(
            div()
                .absolute()
                .inset_0()
                .child(page)
                .with_animation(
                    SharedString::from(format!("hub-page-out-{id}-{:?}", at)),
                    gpui::Animation::new(std::time::Duration::from_millis(180)).with_easing(crate::kit::bezier(0.4, 0., 1., 1.)),
                    move |d, t| d.opacity(1. - t).left(px(if slim { 0. } else { 24. * t })).top(px(if slim { 16. * t } else { 0. })),
                )
                .into_any_element(),
        )
    });
    let hub = div()
        .id("hub")
        .size_full()
        .relative()
        .flex()
        .flex_col()
        .bg(c(BG))
        .font_family(INTER)
        .child(header(h, on, cx))
        .child(scroller)
        .children(sheet.map(|s| gpui::deferred(s).with_priority(2)));
    if h.opened == 0 {
        return hub.into_any_element();
    }
    crate::kit::rise(SharedString::from(format!("hub-in-{}", h.opened)), hub, 220, (0., 8., 1.), crate::kit::bezier(0.22, 1., 0.36, 1.))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_buckets_meet_without_a_gap() {
        for n in [0u64, 49, 50, 150, 151, 500, 501, 10_000] {
            let held = Size::ALL[1..].iter().filter(|s| s.holds(n)).count();
            assert_eq!(held, 1, "{n} members sits in exactly one bucket");
        }
    }

    #[test]
    fn more_like_this_never_pads_with_strangers() {
        let l = |id, name: &str, desc: &str, cat: &str| Listing { id, name: name.into(), description: desc.into(), category: cat.into(), ..Default::default() };
        let mut list: Vec<Listing> = (10..20).map(|i| l(i, "Filler", "Chat on Vector", "General")).collect();
        list.extend([
            l(1, "Italiani", "Comunità italiana su Vector", "Local & Regional"),
            l(2, "Roma", "Romans on Vector", "Local & Regional"),
            l(3, "FOSS Apps", "Favourite FOSS apps for Linux", "Privacy & Security"),
            l(4, "Linux FOSS", "FOSS desktops and Linux", "Technology"),
            l(5, "Vector Community", "The Official Vector Privacy Community", "General"),
        ]);
        assert_eq!(similar_to(&list, 1), vec![2]);
        assert_eq!(similar_to(&list, 3), vec![4]);
        assert!(similar_to(&list, 5).is_empty());
    }

    #[test]
    fn columns_fit_the_width() {
        assert_eq!(columns(200.), 1);
        assert_eq!(columns(CARD_MIN * 2. + GAP), 2);
        assert_eq!(columns(5000.), 4);
    }
}
