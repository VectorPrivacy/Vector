//! The Nexus: Vector's Mini App store (`components/marketplace/*`, `lib/nexus.js`). Beside the
//! rail its own column holds the search, pages and categories; the page beside it is a view,
//! a search, or one app in full.

use crate::kit::Tipped as _;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use web_time::Instant;

use gpui::{AnimationExt, AnyElement, App, Entity, FontWeight, Hsla, ObjectFit, ScrollHandle, SharedString, Window, div, prelude::*, px, svg};
use crate::pic::img;

use crate::backend::market::MarketplaceApp;
use crate::composer::TextInput;
use crate::t;
use crate::theme::*;

const BG: u32 = 0x030303;
const RAISE: u32 = 0x0c0c0c;
const RAISE_2: u32 = 0x131313;
const FILL: u32 = 0x1b1b1b;
const FILL_2: u32 = 0x252525;
const LINE: u32 = 0x191919;
const LINE_2: u32 = 0x262626;
const DIM: u32 = 0xb2b2b2;
const MUTE: u32 = 0x7a7a7a;
const CTA: u32 = ACCENT;
const FAIR: u32 = 0xfca559;
const DANGER: u32 = crate::theme::DANGER;
const FEW: usize = 8;
const PAGE_MAX: f32 = 1040.;

#[derive(Clone, PartialEq, Debug)]
pub enum View {
    Discover,
    Library,
    Updates,
    All,
    Category(String),
}

/// Which games the Library lists; remembered on this device.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LibFilter {
    All,
    Vector,
    Steam,
    Programs,
}

impl LibFilter {
    fn key(self) -> &'static str {
        match self {
            LibFilter::All => "all",
            LibFilter::Vector => "vector",
            LibFilter::Steam => "steam",
            LibFilter::Programs => "programs",
        }
    }

    fn from_key(k: &str) -> LibFilter {
        match k {
            "vector" => LibFilter::Vector,
            "steam" => LibFilter::Steam,
            "programs" => LibFilter::Programs,
            _ => LibFilter::All,
        }
    }
}

/// A Steam game installed on this computer.
#[derive(Clone)]
pub struct SteamApp {
    pub app: u32,
    pub name: String,
    /// When Steam last launched it (unix secs), 0 for never.
    pub last_played: u64,
    pub art: Option<PathBuf>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Installing,
    Updating,
    Launching,
    Uninstalling,
    Delisting,
    Failed,
}

#[derive(Clone)]
pub struct Action {
    pub kind: Kind,
    pub label: SharedString,
    pub pct: f32,
}

/// What this device plays with.
#[derive(Clone, Copy)]
pub struct Device {
    pub touch: bool,
    pub keys: bool,
    pub pad: bool,
}

pub struct Nexus {
    pub apps: Vec<MarketplaceApp>,
    pub view: View,
    pub details: Option<String>,
    pub search: Entity<TextInput>,
    pub loading: bool,
    pub error: String,
    pub fit_only: bool,
    pub actions: HashMap<String, Action>,
    /// `(id, last played ms, opens)`, newest first.
    pub played: Vec<(String, i64, i64)>,
    pub more: bool,
    pub device: Device,
    pub spot: usize,
    pub spot_since: Instant,
    pub spot_held: bool,
    pub swipe: crate::carousel::Swipe,
    /// Each icon's colour, for the spotlight's wash.
    pub wash: HashMap<String, Hsla>,
    pub scroll: ScrollHandle,
    pub shelves: HashMap<&'static str, ScrollHandle>,
    /// Where each phone shelf, and each row, stands in the page.
    places: std::cell::RefCell<HashMap<(&'static str, String), crate::lazy::Place>>,
    /// When the page last changed: it rises in.
    pub turned: Instant,
    /// The page turned back to the list an app opened over (`.nx-page.pop`).
    pub returning: bool,
    pub opened: Instant,
    /// Where the list was when an app opened over it, so Back lands there.
    pub list_top: Option<(String, gpui::Point<gpui::Pixels>)>,
    /// Relative icon paths resolve here (fixtures).
    pub root: Option<PathBuf>,
    pub now_ms: i64,
    /// The spotlight turn a wake is already set for.
    pub spot_armed: Option<Instant>,
    /// Play with Friends, while its chat picker is open.
    pub picker: Option<ChatPicker>,
    /// The open page's permission toggles: its app id, then `(id, label, description, granted)` rows.
    pub perms: Option<(String, Result<Vec<(String, String, String, bool)>, String>)>,
    /// This account's npub: its own listings can be edited.
    pub me: String,
    /// A link's app the catalogue doesn't hold yet: its page opens when it arrives.
    pub awaited: Option<String>,
    /// A phone: no nav column, a back header over a search and a strip of chips.
    pub slim: bool,
    /// The page is 600px or less (`@container nx`): one column, smaller cards.
    pub narrow: bool,
    pub chips: ScrollHandle,
    /// Steam games installed here, for the Library.
    pub steam: Vec<SteamApp>,
    /// Steam games whose activity stays private, by AppID.
    pub steam_private: std::collections::HashSet<u32>,
    pub lib_filter: LibFilter,
    /// Programs picked on this computer for the overlay.
    pub programs: Vec<crate::programs::Program>,
}

pub enum Act {
    Show(View),
    Details(String),
    CloseDetails,
    Close,
    Retry,
    Card(String),
    Uninstall(String),
    Delist(String),
    UpdateAll,
    FitOnly(bool),
    More,
    Spot(usize),
    SpotHold(bool),
    SpotSwipe(gpui::ScrollEvent),
    Shelf(&'static str, f32),
    PlayWith(String),
    Publisher(String),
    OpenUrl(String),
    CopyLink(String),
    ClearSearch,
    Menu(String, gpui::Point<gpui::Pixels>),
    Perm(String, bool),
    ResetPerms,
    EditListing(String),
    LibFilter(LibFilter),
    /// Launch a Steam game through Steam.
    SteamPlay(u32),
    /// Share (true) or hide a Steam game's activity.
    SteamShare(u32, bool),
    /// Turn a game's overlay on (`true`) or off.
    Overlay { key: String, hash: Option<String>, name: String, on: bool },
    /// Pick an executable for the overlay to go over.
    AddProgram,
    RemoveProgram(String),
    RenameProgram(String),
    PlayProgram(String),
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

fn click(on: &OnAct, act: impl Fn() -> Act + 'static) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let on = on.clone();
    move |_, w, cx| on(act(), w, cx)
}

// ---- lib/nexus.js ----

pub const TOUCH: [&str; 6] = ["mobile", "touch", "touchscreen", "tap", "mobile-only", "touch-only"];
pub const PAD: [&str; 4] = ["controller", "gamepad", "controller-only", "gamepad-only"];
pub const KEYS: [&str; 3] = ["keyboard", "mouse", "kbm"];
pub const ONLY: [&str; 4] = ["mobile-only", "touch-only", "controller-only", "gamepad-only"];
/// Player modes and dimensions: tags, but not something to browse as a genre.
const MODES: [&str; 11] =
    ["multiplayer", "singleplayer", "single-player", "co-op", "coop", "pvp", "competitive", "teams", "mmo", "2d", "3d"];

pub struct Controls {
    pub touch: bool,
    pub pad: bool,
    pub keys: bool,
    pub only: bool,
}

pub fn controls_of(app: &MarketplaceApp) -> Controls {
    let has = |set: &[&str]| app.categories.iter().any(|t| set.contains(&t.as_str()));
    Controls { touch: has(&TOUCH), pad: has(&PAD), keys: has(&KEYS), only: has(&ONLY) }
}

pub fn fits(app: &MarketplaceApp, d: Device) -> bool {
    let c = controls_of(app);
    (d.keys && !c.only) || (d.touch && c.touch) || (d.pad && c.pad)
}

pub fn needs_label(app: &MarketplaceApp) -> SharedString {
    let c = controls_of(app);
    match (c.keys, c.pad, c.touch) {
        (true, false, false) => t::store_needs_keys(),
        (false, true, false) => t::store_needs_pad(),
        (false, false, true) => t::store_needs_touch(),
        (true, true, false) => t::store_needs_keys_pad(),
        (true, false, true) => t::store_needs_keys_touch(),
        (false, true, true) => t::store_needs_pad_touch(),
        (true, true, true) => t::store_needs_all(),
        (false, false, false) => t::store_needs_none(),
    }
}

pub fn is_game(app: &MarketplaceApp) -> bool {
    app.categories.iter().any(|c| c == "game") || !app.categories.iter().any(|c| c == "app")
}

pub fn is_installed(app: &MarketplaceApp) -> bool {
    app.installed || app.local_path.is_some()
}

pub fn is_multiplayer(app: &MarketplaceApp) -> bool {
    app.categories.iter().any(|c| c == "multiplayer")
}

fn in_category(app: &MarketplaceApp, cat: &str) -> bool {
    match cat {
        "app" => !is_game(app),
        "mobile" => controls_of(app).touch,
        "controller" => controls_of(app).pad,
        "keyboard" => controls_of(app).keys,
        _ => app.categories.iter().any(|c| c == cat),
    }
}

pub struct ChatPicker {
    /// The app going out.
    pub app: String,
    pub search: Entity<TextInput>,
    /// Who it can go to, newest first, as the picker opened: rows hold still under the pointer.
    pub chats: Vec<PickChat>,
    /// Those of `chats` the search matches.
    pub shown: Vec<usize>,
    pub scroll: gpui::UniformListScrollHandle,
}

pub struct PickChat {
    pub id: String,
    pub community: Option<String>,
    /// Name and second line, lowercased, for the search.
    pub find: String,
}

impl ChatPicker {
    pub fn filter(&mut self, typed: &str) {
        let q = typed.trim().to_lowercase();
        self.shown = (0..self.chats.len()).filter(|&i| q.is_empty() || self.chats[i].find.contains(&q)).collect();
    }
}

pub fn tags_of(app: &MarketplaceApp) -> impl Iterator<Item = &String> {
    app.categories.iter().filter(|c| *c != "game" && *c != "app")
}

pub fn tag_label(tag: &str) -> String {
    let said = match tag {
        "2d" => "2D",
        "3d" => "3D",
        "fps" => "FPS",
        "rpg" => "RPG",
        "mmo" => "MMO",
        "pvp" => "PvP",
        "dnd" => "D&D",
        "asmr" => "ASMR",
        "io" => "IO",
        "kbm" => return t::store_control_keys().into(),
        _ => "",
    };
    if !said.is_empty() {
        return said.into();
    }
    let mut out = String::with_capacity(tag.len());
    let mut up = true;
    for ch in tag.chars() {
        if up {
            out.extend(ch.to_uppercase());
        } else {
            out.push(ch);
        }
        up = ch == ' ' || ch == '-';
    }
    out
}

fn lead_tag(app: &MarketplaceApp) -> String {
    let tags: Vec<&String> = tags_of(app).collect();
    tags.iter()
        .find(|t| t.as_str() != "multiplayer")
        .or(tags.first())
        .map(|t| t.to_string())
        .unwrap_or_else(|| if is_game(app) { "game".into() } else { "app".into() })
}

fn newest_first<'a>(list: impl Iterator<Item = &'a MarketplaceApp>) -> Vec<&'a MarketplaceApp> {
    let mut v: Vec<_> = list.collect();
    v.sort_by(|a, b| b.published_at.cmp(&a.published_at));
    v
}

fn is_genre(tag: &str) -> bool {
    ![&TOUCH[..], &PAD, &KEYS, &MODES].iter().any(|set| set.contains(&tag))
}

fn genre_counts<'a>(apps: impl Iterator<Item = &'a MarketplaceApp>) -> Vec<(String, usize)> {
    let mut count: Vec<(String, usize)> = Vec::new();
    for app in apps {
        let mut seen: Vec<&str> = Vec::new();
        for t in tags_of(app).filter(|t| is_genre(t)) {
            let t = t.as_str();
            if seen.contains(&t) {
                continue;
            }
            seen.push(t);
            match count.iter_mut().find(|c| c.0 == t) {
                Some(c) => c.1 += 1,
                None => count.push((t.to_string(), 1)),
            }
        }
    }
    count.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    count
}

fn matches(app: &MarketplaceApp, q: &str) -> bool {
    q.is_empty()
        || app.name.to_lowercase().contains(q)
        || app.categories.iter().any(|c| c.contains(q) || tag_label(c).to_lowercase().contains(q))
        || app.developer.as_deref().unwrap_or("").to_lowercase().contains(q)
        || app.description.to_lowercase().contains(q)
}

fn search_rank(app: &MarketplaceApp, q: &str) -> u8 {
    let name = app.name.to_lowercase();
    if name == q {
        0
    } else if name.starts_with(q) {
        1
    } else if name.contains(q) {
        2
    } else if app.categories.iter().any(|c| c.contains(q)) {
        3
    } else {
        4
    }
}

pub fn action_text(app: &MarketplaceApp) -> SharedString {
    if is_game(app) { t::store_play() } else { t::store_open() }
}

pub fn launching_text(app: &MarketplaceApp) -> SharedString {
    if is_game(app) { t::store_launching() } else { t::store_opening() }
}

/// "just now", "5m ago", "2d ago", "3 Oct".
pub fn played_ago(ms: i64, now: i64) -> String {
    let s = ((now - ms).max(0) / 1000) as i64;
    match s {
        0..60 => t::store_played_now().into(),
        60..3600 => t::store_played_minutes(s / 60).into(),
        3600..86400 => t::store_played_hours(s / 3600).into(),
        86400..604800 => t::store_played_days(s / 86400).into(),
        _ => crate::dates::at_ms(ms).map(|d| crate::dates::date(&d, crate::dates::DateStyle::DayMonth)).unwrap_or_default(),
    }
}

fn publish_date(secs: u64) -> String {
    crate::dates::at_secs(secs as i64).map(|d| crate::dates::date(&d, crate::dates::DateStyle::Medium)).unwrap_or_default()
}

fn source_url(url: &str) -> String {
    match url::Url::parse(url) {
        Ok(u) => {
            let mut s = u.host_str().unwrap_or("").to_string();
            let path = u.path();
            if !path.is_empty() && path != "/" {
                if path.chars().count() > 20 {
                    s.extend(path.chars().take(20));
                    s.push_str("...");
                } else {
                    s.push_str(path);
                }
            }
            s
        }
        Err(_) if url.chars().count() > 30 => format!("{}...", url.chars().take(30).collect::<String>()),
        Err(_) => url.to_string(),
    }
}

impl Nexus {
    fn place(&self, key: &'static str, id: &str) -> crate::lazy::Place {
        self.places.borrow_mut().entry((key, id.to_string())).or_default().clone()
    }

    pub fn new(search: Entity<TextInput>, root: Option<PathBuf>) -> Self {
        let fit_only = crate::backend::device::get("nexus_fit_only").as_deref() != Some("false");
        Self {
            apps: Vec::new(),
            view: View::Discover,
            details: None,
            search,
            loading: false,
            error: String::new(),
            fit_only,
            actions: HashMap::new(),
            played: Vec::new(),
            more: false,
            device: Device { touch: false, keys: true, pad: false },
            spot: 0,
            spot_since: Instant::now(),
            spot_held: false,
            swipe: Default::default(),
            wash: HashMap::new(),
            scroll: ScrollHandle::new(),
            shelves: ["pad", "touch", "keys", "recent", "together", "tools"].into_iter().map(|k| (k, ScrollHandle::new())).collect(),
            places: Default::default(),
            turned: Instant::now(),
            returning: false,
            opened: Instant::now(),
            list_top: None,
            root,
            now_ms: vector_core::clock::now_ms() as i64,
            spot_armed: None,
            picker: None,
            perms: None,
            me: String::new(),
            awaited: None,
            slim: false,
            narrow: false,
            chips: ScrollHandle::new(),
            steam: Vec::new(),
            steam_private: Default::default(),
            lib_filter: crate::backend::device::get("nexus_lib_filter").map(|k| LibFilter::from_key(&k)).unwrap_or(LibFilter::All),
            programs: crate::programs::list(),
        }
    }

    pub fn set_lib_filter(&mut self, f: LibFilter) {
        self.lib_filter = f;
        crate::backend::device::set("nexus_lib_filter", f.key());
        self.turn();
    }

    /// The filter in force: All while the remembered one has no chip to show for it.
    fn lib_kind(&self) -> LibFilter {
        let chip = match self.lib_filter {
            LibFilter::Vector => self.apps.iter().any(is_installed),
            LibFilter::Steam => self.steam_games().next().is_some(),
            LibFilter::All | LibFilter::Programs => true,
        };
        if chip && self.lib_kinds() > 1 { self.lib_filter } else { LibFilter::All }
    }

    /// How many kinds of game the Library holds; Programs always counts where they can be added.
    fn lib_kinds(&self) -> usize {
        usize::from(self.apps.iter().any(is_installed)) + usize::from(self.steam_games().next().is_some()) + usize::from(crate::programs::supported())
    }

    /// Installed Steam apps the store calls games: soundtracks and software stay out.
    fn steam_games(&self) -> impl Iterator<Item = &SteamApp> {
        self.steam.iter().filter(|s| crate::backend::steamapps::is_game(s.app))
    }

    fn library_count(&self) -> usize {
        self.apps.iter().filter(|a| is_installed(a)).count() + self.steam_games().count() + self.programs.len()
    }

    pub fn shows(&self, app: &MarketplaceApp) -> bool {
        !app.delisted && (!self.fit_only || fits(app, self.device))
    }

    pub fn app(&self, id: &str) -> Option<&MarketplaceApp> {
        self.apps.iter().find(|a| a.id == id)
    }

    /// The local file for an app's icon, if it has one yet.
    pub fn icon_path(&self, app: &MarketplaceApp) -> Option<PathBuf> {
        let p = PathBuf::from(app.icon_cached.as_ref()?);
        Some(match (&self.root, p.is_relative()) {
            (Some(root), true) => root.join(p),
            _ => p,
        })
    }

    fn query(&self, cx: &App) -> String {
        self.search.read(cx).text().trim().to_lowercase()
    }

    fn page_key(&self, cx: &App) -> String {
        format!("{:?}|{}", self.view, self.query(cx))
    }

    /// A page: leaves any open app and the search.
    pub fn show(&mut self, view: View, cx: &mut App) {
        self.view = view;
        self.details = None;
        self.list_top = None;
        self.search.update(cx, |s, cx| s.set_text("", cx));
        self.turn();
    }

    pub fn open_details(&mut self, id: String, cx: &App) {
        if self.details.is_none() {
            self.list_top = Some((self.page_key(cx), self.scroll.offset()));
        }
        self.details = Some(id);
        self.turn();
    }

    pub fn close_details(&mut self, cx: &App) {
        self.details = None;
        let back = self.list_top.take().filter(|(k, _)| *k == self.page_key(cx));
        self.turned = Instant::now();
        self.returning = back.is_some();
        self.scroll.set_offset(back.map_or(gpui::Point::default(), |(_, at)| at));
    }

    fn turn(&mut self) {
        self.turned = Instant::now();
        self.returning = false;
        self.scroll.set_offset(gpui::Point::default());
    }

    pub fn set_action(&mut self, id: &str, action: Option<Action>) {
        match action {
            Some(a) => self.actions.insert(id.to_string(), a),
            None => self.actions.remove(id),
        };
    }

    pub fn patch(&mut self, id: &str, f: impl FnOnce(&mut MarketplaceApp)) {
        if let Some(a) = self.apps.iter_mut().find(|a| a.id == id) {
            f(a);
        }
    }

    /// The front page's lead: the newest to play together, topped up with the newest games.
    pub fn spotlight(&self) -> Vec<&MarketplaceApp> {
        let newest = newest_first(self.apps.iter().filter(|a| self.shows(a)));
        let games: Vec<_> = newest.iter().copied().filter(|a| is_game(a)).collect();
        let mut pick: Vec<&MarketplaceApp> = games.iter().copied().filter(|a| is_multiplayer(a)).take(5).collect();
        for g in &games {
            if pick.len() < 5 && !pick.iter().any(|p| p.id == g.id) {
                pick.push(g);
            }
        }
        let d = self.device;
        let best = |a: &MarketplaceApp| (d.pad && controls_of(a).pad) || (d.touch && !d.keys && controls_of(a).touch);
        let (mut a, b): (Vec<_>, Vec<_>) = pick.into_iter().partition(|x| best(x));
        a.extend(b);
        a
    }

    /// Whether anything here moves on its own: a ring, a rising page, the spotlight's turn.
    pub fn animating(&self) -> bool {
        self.turned.elapsed().as_secs_f32() < 0.5
            || self.opened.elapsed().as_secs_f32() < 0.3
            || self.loading
            || self.actions.values().any(|a| matches!(a.kind, Kind::Installing | Kind::Updating))
    }

    pub fn shelf(&mut self, key: &'static str) -> ScrollHandle {
        self.shelves.entry(key).or_default().clone()
    }
}

/// The spotlight's colour for an icon: the mean of its more saturated pixels.
pub async fn wash_of(path: &std::path::Path) -> Option<Hsla> {
    let img = crate::media::decode_bounded(&crate::pic::load(path).await.ok()?)?.thumbnail(24, 24).into_rgb8();
    let (mut r, mut g, mut b, mut n) = (0u32, 0u32, 0u32, 0u32);
    for p in img.pixels() {
        let [pr, pg, pb] = p.0;
        let max = pr.max(pg).max(pb);
        let min = pr.min(pg).min(pb);
        if max > 40 && max - min > 30 {
            r += pr as u32;
            g += pg as u32;
            b += pb as u32;
            n += 1;
        }
    }
    (n > 0).then(|| ca((r / n) as u8, (g / n) as u8, (b / n) as u8, 1.))
}

// ---- pieces ----

fn glyph(name: &str, size: f32, color: Hsla) -> gpui::Svg {
    svg().path(SharedString::from(format!("icons/{name}.svg"))).size(px(size)).flex_shrink_0().text_color(color)
}

/// A glyph this client draws itself (`assets/icons`).
fn ui_glyph(name: &str, size: f32, color: Hsla) -> gpui::Svg {
    svg().path(SharedString::from(format!("ui/{name}.svg"))).size(px(size)).flex_shrink_0().text_color(color)
}

fn rise(id: impl Into<SharedString>, el: impl IntoElement, delay: f32, dur: f32, dy: f32) -> AnyElement {
    let total = delay + dur;
    div()
        .child(el)
        .with_animation(
            id.into(),
            gpui::Animation::new(std::time::Duration::from_secs_f32(total)),
            move |d, t| {
                let k = ((t * total - delay) / dur).clamp(0., 1.);
                let e = crate::kit::bezier(0.22, 1., 0.36, 1.)(k);
                d.opacity(e).relative().top(px(dy * (1. - e)))
            },
        )
        .into_any_element()
}

/// How long a page's rows take to rise, all told. One built later just stands there.
const RISING: f32 = 1.;

/// `AppIcon`: the icon, or its initial on a grey tile.
pub fn app_icon(n: &Nexus, app: &MarketplaceApp, size: f32) -> gpui::Div {
    icon(n, app, size)
}

fn icon(n: &Nexus, app: &MarketplaceApp, size: f32) -> gpui::Div {
    icon_of(n.icon_path(app), &app.name, size)
}

pub(crate) fn icon_of(path: Option<PathBuf>, name: &str, size: f32) -> gpui::Div {
    let radius = size * 0.225;
    let base = div()
        .relative()
        .size(px(size))
        .flex_shrink_0()
        .rounded(px(radius))
        .overflow_hidden()
        .bg(c(0x161616));
    let face = match path {
        Some(p) => crate::pic::img_face(p, size).size_full().rounded(px(radius)).object_fit(ObjectFit::Cover).into_any_element(),
        None => {
            let initial = name
                .chars()
                .find(|c| c.is_alphanumeric())
                .map(|c| c.to_uppercase().collect::<String>())
                .unwrap_or_else(|| "?".into());
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::linear_gradient(
                    150.,
                    gpui::linear_color_stop(c(0x262626), 0.),
                    gpui::linear_color_stop(c(0x121212), 1.),
                ))
                .text_size(px(size * 0.42))
                .line_height(px(size * 0.42))
                .font_weight(FontWeight::BOLD)
                .text_color(c(0x707070))
                .child(initial)
                .into_any_element()
        }
    };
    base.child(face).child(
        div().absolute().inset_0().rounded(px(radius)).border_1().border_color(white_a(0.07)),
    )
}

/// `AppAction`: Install, Update, or Play / Open once it's here; the download's ring meanwhile.
fn app_action(n: &Nexus, app: &MarketplaceApp, lg: bool, on: &OnAct, key: &str) -> AnyElement {
    action_button(n.actions.get(&app.id), app, lg, on, key).into_any_element()
}

fn action_button(action: Option<&Action>, app: &MarketplaceApp, lg: bool, on: &OnAct, key: &str) -> gpui::Stateful<gpui::Div> {
    let downloading = action.is_some_and(|a| matches!(a.kind, Kind::Installing | Kind::Updating));
    let busy = action.is_some_and(|a| a.kind != Kind::Failed);
    let failed = action.is_some_and(|a| a.kind == Kind::Failed);
    let (kind_bg, kind_fg) = if failed {
        (crate::theme::ta(crate::theme::DANGER, 0.15), c(DANGER))
    } else if busy {
        (c(FILL), c(DIM))
    } else if app.update_available || !is_installed(app) {
        (c(CTA), c(0x000000))
    } else {
        (c(FILL), c(PRIMARY))
    };
    let label: SharedString = match action {
        Some(a) if !downloading => a.label.clone(),
        _ if app.update_available => t::store_update(),
        _ if is_installed(app) => action_text(app),
        _ => t::store_install(),
    };
    let id = app.id.clone();
    let play = !busy && !failed && is_installed(app) && !app.update_available;
    div()
        .id(SharedString::from(format!("nx-act-{key}-{}", app.id)))
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .min_w(px(if lg { 108. } else { 78. }))
        .h(px(if lg { 38. } else { 30. }))
        .px(px(if lg { 22. } else { 16. }))
        .rounded_full()
        .bg(kind_bg)
        .text_color(kind_fg)
        .text_size(px(if lg { 15. } else { 13. }))
        .font_weight(FontWeight::SEMIBOLD)
        .when(!busy, |d| {
            d.cursor_pointer().hover(move |s| if play { s.bg(c(FILL_2)) } else { s.opacity(0.94) })
        })
        .on_click({
            let on = on.clone();
            move |_, w, cx| {
                cx.stop_propagation();
                if !busy {
                    on(Act::Card(id.clone()), w, cx);
                }
            }
        })
        .map(|d| {
            if downloading {
                let pct = action.map_or(0., |a| a.pct).max(4.) / 100.;
                d.child(crate::attachments::spinner(
                    if lg { 22. } else { 18. },
                    3.,
                    f32::INFINITY,
                    pct,
                    white_a(0.14),
                    c(PRIMARY),
                ))
            } else {
                d.child(label)
            }
        })
}

fn btn(id: impl Into<SharedString>, label: impl Into<SharedString>, accent: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id.into())
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .h(px(38.))
        .px(px(18.))
        .rounded_full()
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .cursor_pointer()
        .map(|d| {
            if accent {
                d.bg(c(CTA)).text_color(c(0x000000)).hover(|s| s.opacity(0.94))
            } else {
                d.bg(c(FILL)).text_color(c(0xffffff)).hover(|s| s.bg(c(FILL_2)))
            }
        })
        .child(label.into())
}

fn soft(id: impl Into<SharedString>, glyph_name: Option<&str>, label: SharedString, disabled: bool) -> gpui::Stateful<gpui::Div> {
    let mut b = div()
        .id(id.into())
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .h(px(38.))
        .px(px(18.))
        .rounded_full()
        .bg(c(FILL))
        .text_color(c(0xffffff))
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap();
    if disabled {
        b = b.opacity(0.5);
    } else {
        b = b.cursor_pointer().hover(|s| s.bg(c(FILL_2)));
    }
    if let Some(g) = glyph_name {
        b = b.child(glyph(g, 16., c(PRIMARY)));
    }
    b.child(label)
}

fn link(id: impl Into<SharedString>, label: SharedString) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id.into())
        .flex_shrink_0()
        .text_size(px(14.))
        .line_height(px(17.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(c(PRIMARY))
        .cursor_pointer()
        .hover(|s| s.opacity(0.75))
        .child(label)
}

fn chip(id: impl Into<SharedString>, label: String) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id.into())
        .flex()
        .flex_shrink_0()
        .items_center()
        .h(px(32.))
        .px(px(14.))
        .rounded_full()
        .bg(c(FILL))
        .text_color(c(DIM))
        .text_size(px(14.))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(|s| s.bg(c(FILL_2)).text_color(c(0xffffff)))
        .child(label)
}

fn h3(text: impl Into<SharedString>) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .text_size(px(18.))
        .line_height(px(22.))
        .font_weight(FontWeight::BOLD)
        .text_color(c(0xffffff))
        .child(text.into())
}

// ---- the nav column ----

fn nav_row(
    id: String,
    glyph_name: Option<&'static str>,
    label: String,
    n: usize,
    badge: bool,
    active: bool,
    act: impl Fn() -> Act + 'static,
    on: &OnAct,
) -> AnyElement {
    let group = SharedString::from(format!("nx-nav-{id}"));
    let mut row = div()
        .id(SharedString::from(format!("nx-nav-{id}")))
        .group(group.clone())
        .h(px(38.))
        .mb(px(1.))
        .pl(px(if glyph_name.is_some() { 11. } else { 34. }))
        .pr(px(11.))
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(8.))
        .text_size(px(15.))
        .line_height(px(18.))
        .text_color(if active { c(0xffffff) } else { c(0xb2b2b2) })
        .when(active, |d| d.bg(c(0x1b1b1b)))
        .when(!active, |d| d.hover(|d| d.bg(c(0x151515)).text_color(c(0xffffff))))
        .cursor_pointer()
        .on_click(click(on, act));
    if let Some(g) = glyph_name {
        row = row.child(
            glyph(g, 16., if active { c(0xffffff) } else { c(0x5b6060) })
                .group_hover(group.clone(), |s| s.text_color(c(0xffffff))),
        );
    }
    row = row.child(div().flex_1().min_w_0().truncate().child(label));
    if badge {
        row = row.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .min_w(px(20.))
                .h(px(20.))
                .px(px(6.))
                .rounded(px(10.))
                .bg(c(PRIMARY))
                .text_color(c(0x000000))
                .text_size(px(11.))
                .font_weight(FontWeight::BOLD)
                .child(crate::lang::num(n)),
        );
    } else if n > 0 {
        row = row.child(
            div()
                .text_size(px(12.))
                .text_color(if active { c(0x9a9a9a) } else { c(0x5b6060) })
                .group_hover(group, |s| s.text_color(c(0x9a9a9a)))
                .child(crate::lang::num(n)),
        );
    }
    row.into_any_element()
}

fn group_label(text: SharedString) -> gpui::Div {
    div()
        .mt(px(22.))
        .mx(px(8.))
        .mb(px(8.))
        .h(px(14.))
        .flex()
        .items_center()
        .text_size(px(16.))
        .line_height(px(14.))
        .text_color(c(0xffffff))
        .child(text)
}

fn nav(n: &Nexus, on: &OnAct, cx: &App) -> AnyElement {
    let q = n.query(cx);
    let here = |v: &View| q.is_empty() && n.details.is_none() && n.view == *v;
    let fit: Vec<&MarketplaceApp> = n.apps.iter().filter(|a| n.shows(a)).collect();
    let installed = n.library_count();
    let updates = n.apps.iter().filter(|a| a.update_available).count();
    let tools = fit.iter().filter(|a| !is_game(a)).count();
    let cats = genre_counts(fit.iter().copied());
    let mut list = div().flex().flex_col();
    list = list.child(nav_row("discover".into(), Some("globe"), t::store_discover().into(), 0, false, here(&View::Discover), || Act::Show(View::Discover), on));
    list = list.child(nav_row("library".into(), Some("grid"), t::store_library().into(), installed, false, here(&View::Library), || Act::Show(View::Library), on));
    if updates > 0 {
        list = list.child(nav_row("updates".into(), Some("arrow-up"), t::store_updates().into(), updates, true, here(&View::Updates), || Act::Show(View::Updates), on));
    }
    list = list.child(nav_row("all".into(), Some("align-left"), t::store_all_apps().into(), fit.len(), false, here(&View::All), || Act::Show(View::All), on));
    if !cats.is_empty() {
        list = list.child(group_label(t::store_categories()));
        if tools > 0 {
            let v = View::Category("app".into());
            list = list.child(nav_row("cat-app".into(), None, t::store_apps_tools().into(), tools, false, here(&v), move || Act::Show(v.clone()), on));
        }
        let shown = if n.more { cats.len() } else { cats.len().min(FEW) };
        for (tag, count) in &cats[..shown] {
            let v = View::Category(tag.clone());
            list = list.child(nav_row(format!("cat-{tag}"), None, tag_label(tag), *count, false, here(&v), move || Act::Show(v.clone()), on));
        }
        if cats.len() > FEW {
            list = list.child(
                div()
                    .id("nx-nav-more")
                    .group("nx-nav-more")
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .h(px(30.))
                    .pl(px(34.))
                    .pr(px(8.))
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c(0x6f6f6f))
                    .hover(|s| s.text_color(c(0xffffff)))
                    .cursor_pointer()
                    .on_click(click(on, || Act::More))
                    .child(if n.more { t::store_fewer() } else { t::store_more(cats.len() - FEW) })
                    .child(
                        glyph(if n.more { "chevron-up" } else { "chevron-down" }, 12., c(0x6f6f6f))
                            .group_hover("nx-nav-more", |s| s.text_color(c(0xffffff))),
                    ),
            );
        }
    }
    let d = n.device;
    let controls: Vec<SharedString> = [(d.touch, t::store_control_touch as fn() -> SharedString), (d.keys, t::store_control_keys), (d.pad, t::store_control_pad)]
        .into_iter()
        .filter_map(|(on, s)| on.then(s))
        .collect();
    let fit_only = n.fit_only;
    list = list.child(group_label(t::store_this_device())).child(
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .px(px(8.))
            .child(
                div()
                    .flex()
                    .gap(px(10.))
                    .child(glyph("touch", 18., if d.touch { c(PRIMARY) } else { c(0x3d3d3d) }))
                    .child(glyph("keyboard", 18., if d.keys { c(PRIMARY) } else { c(0x3d3d3d) }))
                    .child(glyph("gamepad", 18., if d.pad { c(PRIMARY) } else { c(0x3d3d3d) })),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .line_height(px(24.))
                    .text_color(c(0xb2b2b2))
                    .child(if controls.is_empty() { t::store_no_controls() } else { controls.join(" · ").into() }),
            )
            .when(!d.pad, |e| {
                e.child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(16.8))
                        .text_color(c(0x5b6060))
                        .child(t::store_add_controller()),
                )
            })
            .child(
                div()
                    .mt(px(8.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(14.))
                    .line_height(px(24.))
                    .text_color(c(0xb2b2b2))
                    .child(t::store_fit_only())
                    .child(crate::settings::toggle("nx-fit", fit_only, true, click(on, move || Act::FitOnly(!fit_only)))),
            ),
    );
    let has_query = !q.is_empty();
    div()
        .w(px(crate::ui::list_w()))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .bg(c(LIST_BG))
        .border_r_1()
        .border_color(c(DIVIDER))
        .child(
            div()
                .h(px(50.))
                .flex_shrink_0()
                .px(px(10.))
                .relative()
                .flex()
                .items_center()
                .border_b_1()
                .border_color(c(0x171717))
                .child(
                    div()
                        .w_full()
                        .h(px(34.))
                        .rounded(px(8.))
                        .bg(c(0x1f1f1f))
                        .pl(px(34.))
                        .pr(px(if has_query { 38. } else { 12. }))
                        .flex()
                        .items_center()
                        .child(div().flex_1().min_w_0().child(n.search.clone())),
                )
                .child(glyph("search", 17., c(0xb2b2b2)).absolute().left(px(20.5)).top(px(16.5)))
                .when(has_query, |d| {
                    d.child(
                        div()
                            .id("nx-search-clear")
                            .absolute()
                            .right(px(21.))
                            .top(px(16.))
                            .size(px(18.))
                            .cursor_pointer()
                            .group("nx-clear")
                            .on_click(click(on, || Act::ClearSearch))
                            .child(
                                svg()
                                    .path("ui/search-clear.svg")
                                    .size_full()
                                    .text_color(c(0xb2b2b2))
                                    .group_hover("nx-clear", |d| d.text_color(c(0xffffff))),
                            ),
                    )
                }),
        )
        .child(
            div()
                .id("nx-nav-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .pt(px(18.))
                .px(px(10.))
                .pb(px(24.))
                .child(
                    div()
                        .mx(px(10.))
                        .mb(px(17.))
                        .pb(px(16.))
                        .border_b_1()
                        .border_color(c(0x262626))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(glyph("nexus", 22., c(0xffffff)).ml(px(-2.)))
                        .child(
                            div()
                                .text_size(px(14.))
                                .line_height(px(17.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(c(0xffffff))
                                .child(t::store_title()),
                        ),
                )
                .child(list),
        )
        .into_any_element()
}

// ---- pages ----

/// `AppRow`: icon, name, what it is, a line about it, and its action.
/// A row's height: the icon's 56 and its padding.
const ROW_TALL: f32 = 76.;
/// The most columns [`rows`] lays out in a page's width.
const ROWS_MOST: usize = 4;

/// A row as a keyed subtree: a scroll or a hover elsewhere replays it. Any notify of the page
/// builds it again, so the key only has to tell apart what a move alone could show stale.
fn row(n: &Nexus, app: &MarketplaceApp, i: usize, note: Option<String>, on: &OnAct, key: &'static str) -> AnyElement {
    let place = n.place(key, &app.id);
    let child = place.near(&n.scroll, (i / ROWS_MOST) as f32 * ROW_TALL).then(|| row_held(n, app, note, on, key));
    let slot = gpui::StyleRefinement::default().h(px(ROW_TALL)).mx(px(-10.));
    let el = crate::lazy::lazy_near(slot, child, Some((place, n.scroll.clone())));
    let delay = i.min(14) as f32 * 0.018;
    let id = SharedString::from(format!("nx-rise-{key}-{}-{:?}", app.id, n.turned));
    if n.turned.elapsed().as_secs_f32() > RISING {
        return div().id(id).child(el).into_any_element();
    }
    rise(id, el, delay, 0.4, 8.)
}

fn row_held(n: &Nexus, app: &MarketplaceApp, note: Option<String>, on: &OnAct, key: &'static str) -> AnyElement {
    use std::hash::{Hash, Hasher};
    let action = n.actions.get(&app.id).cloned();
    let path = n.icon_path(app);
    let (device, library) = (n.device, matches!(n.view, View::Library));
    let overlay = library && overlay_switchable() && !crate::overlay::saved().borrow().is_off(&[&app.id, &app.blossom_hash.to_lowercase()]);
    let mut seen = std::hash::DefaultHasher::new();
    (&app.name, &app.description, &app.categories, &app.blossom_hash, &note, &path).hash(&mut seen);
    (library, app.installed, app.update_available, device.touch, device.keys, device.pad, overlay, overlay_switchable()).hash(&mut seen);
    action.as_ref().map(|a| (std::mem::discriminant(&a.kind), &a.label, a.pct.to_bits())).hash(&mut seen);
    let style = gpui::StyleRefinement::default().w_full().h(px(ROW_TALL));
    let held = (app.clone(), on.clone());
    gpui::keyed(SharedString::from(format!("nx-row-{key}-{}", app.id)), seen.finish(), style, move |_, _| {
        let (app, on) = held;
        row_face(&app, note, path, action, device, library, &on, key)
    })
    .pure()
    .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn row_face(app: &MarketplaceApp, note: Option<String>, path: Option<PathBuf>, action: Option<Action>, device: Device, library: bool, on: &OnAct, key: &str) -> AnyElement {
    let id = app.id.clone();
    let menu_id = app.id.clone();
    let mut sub = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .mt(px(1.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(c(MUTE));
    if is_multiplayer(app) {
        sub = sub.child(glyph("users-multi", 13., c(PRIMARY)));
    }
    sub = sub.child(tag_label(&lead_tag(app)));
    let dot = || div().size(px(3.)).rounded_full().bg(c(MUTE)).opacity(0.6);
    if app.update_available {
        sub = sub.child(dot()).child(div().text_color(c(PRIMARY)).child(t::store_update_ready()));
    } else if !fits(app, device) {
        sub = sub.child(dot()).child(div().text_color(c(FAIR)).child(t::store_for(&needs_label(app))));
    }
    let on2 = on.clone();
    let el = div()
        .id(SharedString::from(format!("nx-row-{key}-{}", app.id)))
        .flex()
        .items_center()
        .gap(px(14.))
        .size_full()
        .p(px(10.))
        .rounded(px(14.))
        .cursor_pointer()
        .hover(|s| s.bg(c(RAISE_2)))
        .on_click(click(on, move || Act::Details(id.clone())))
        .on_mouse_down(gpui::MouseButton::Right, move |e, w, cx| on2(Act::Menu(menu_id.clone(), e.position), w, cx))
        .child(icon_of(path, &app.name, 56.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .truncate()
                        .text_size(px(15.))
                        .line_height(px(19.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(c(0xffffff))
                        .child(app.name.clone()),
                )
                .child(sub)
                .child(
                    div()
                        .mt(px(3.))
                        .truncate()
                        .text_size(px(13.))
                        .line_height(px(17.))
                        .text_color(c(DIM))
                        .child(note.unwrap_or_else(|| crate::kit::one_line(&app.description).into_owned())),
                ),
        )
        .children((library && is_installed(app) && overlay_switchable()).then(|| {
            let hash = Some(app.blossom_hash.to_lowercase()).filter(|h| !h.is_empty());
            overlay_switch(app.id.clone(), hash, app.name.clone(), on)
        }))
        .child(action_button(action.as_ref(), app, false, on, key));
    el.into_any_element()
}

/// All, then a chip for each kind of game the Library holds, shown once it holds more than one.
fn lib_filters(n: &Nexus, on: &OnAct) -> AnyElement {
    let lit = |d: gpui::Stateful<gpui::Div>, on: bool| if on { d.bg(c(PRIMARY).opacity(0.16)).text_color(c(PRIMARY)) } else { d };
    let mut strip = div().flex().gap(px(8.)).mb(px(14.));
    let kinds = [
        (LibFilter::All, t::store_filter_all(), true),
        (LibFilter::Vector, t::store_filter_vector(), n.apps.iter().any(is_installed)),
        (LibFilter::Steam, t::store_filter_steam(), n.steam_games().next().is_some()),
        (LibFilter::Programs, t::store_filter_programs(), crate::programs::supported()),
    ];
    for (f, label, _) in kinds.into_iter().filter(|k| k.2) {
        strip = strip.child(
            lit(chip(SharedString::from(format!("nx-lib-{}", f.key())), label.into()), n.lib_kind() == f).on_click(click(on, move || Act::LibFilter(f))),
        );
    }
    strip.into_any_element()
}

/// Whether the Library offers a game its overlay switch: not while the overlay is off altogether.
fn overlay_switchable() -> bool {
    crate::overlay::SUPPORTED && crate::overlay::enabled()
}

/// The overlay over one game: shown struck through once turned off.
fn overlay_switch(key: String, hash: Option<String>, name: String, on: &OnAct) -> AnyElement {
    let shown = !crate::overlay::saved().borrow().is_off(&[&key, hash.as_deref().unwrap_or(&key)]);
    let id = SharedString::from(format!("nx-overlay-{key}"));
    div()
        .id(id)
        .size(px(32.))
        .flex_shrink_0()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|d| d.bg(c(FILL_2)))
        .child(ui_glyph(if shown { "game-overlay" } else { "game-overlay-off" }, 17., if shown { c(DIM) } else { c(MUTE) }))
        .tip(if shown { t::store_overlay_shown() } else { t::store_overlay_hidden() })
        .on_click(click(on, move || Act::Overlay { key: key.clone(), hash: hash.clone(), name: name.clone(), on: !shown }))
        .into_any_element()
}

/// A program picked for the overlay: its name and where it lives, Play, and taking it off.
fn program_row(p: &crate::programs::Program, running: bool, i: usize, on: &OnAct) -> AnyElement {
    let key = p.label();
    let (path, path2, path3) = (p.path.clone(), p.path.clone(), p.path.clone());
    let el = div()
        .id(SharedString::from(format!("nx-prog-{key}")))
        .flex()
        .items_center()
        .gap(px(14.))
        .min_w_0()
        .mx(px(-10.))
        .p(px(10.))
        .rounded(px(14.))
        .hover(|d| d.bg(c(RAISE_2)))
        .child(div().size(px(56.)).flex_shrink_0().rounded(px(13.)).bg(c(FILL)).flex().items_center().justify_center().child(ui_glyph("device-desktop", 24., c(MUTE))))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().truncate().text_size(px(15.)).line_height(px(19.)).font_weight(FontWeight::MEDIUM).text_color(c(0xffffff)).child(p.name.clone()))
                .child(div().mt(px(1.)).text_size(px(12.)).line_height(px(16.)).text_color(c(MUTE)).child(t::store_filter_programs()))
                .child(div().mt(px(3.)).truncate().text_size(px(13.)).line_height(px(17.)).text_color(c(DIM)).child(p.path.clone())),
        )
        .children(overlay_switchable().then(|| overlay_switch(p.label(), None, p.name.clone(), on)))
        .child(
            div()
                .id(SharedString::from(format!("nx-prog-rename-{key}")))
                .size(px(32.))
                .flex_shrink_0()
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|d| d.bg(c(FILL_2)))
                .child(svg().path("icons/edit.svg").size(px(16.)).flex_shrink_0().text_color(c(DIM)))
                .tip(t::dialog_rename())
                .on_click(click(on, move || Act::RenameProgram(path3.clone()))),
        )
        .child(
            div()
                .id(SharedString::from(format!("nx-prog-remove-{key}")))
                .size(px(32.))
                .flex_shrink_0()
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|d| d.bg(c(FILL_2)))
                .child(ui_glyph("switcher-trash", 16., c(DIM)))
                .tip(t::store_program_remove())
                .on_click(click(on, move || Act::RemoveProgram(path.clone()))),
        )
        .children((!crate::flatpak::sandboxed() || running).then(|| if running {
            btn(SharedString::from(format!("nx-prog-playing-{key}")), t::store_steam_playing(), true).h(px(32.)).px(px(16.)).text_size(px(13.)).cursor_default()
        } else {
            btn(SharedString::from(format!("nx-prog-play-{key}")), t::store_play(), false).h(px(32.)).px(px(16.)).text_size(px(13.)).on_click(click(on, move || Act::PlayProgram(path2.clone())))
        }));
    let delay = i.min(14) as f32 * 0.018;
    rise(SharedString::from(format!("nx-rise-prog-{key}")), el, delay, 0.4, 8.)
}

fn add_program_hint() -> gpui::SharedString {
    if cfg!(target_os = "linux") {
        t::store_add_program_hint_linux().into()
    } else if cfg!(target_os = "macos") {
        t::store_add_program_hint_mac().into()
    } else {
        t::store_add_program_hint().into()
    }
}

/// The Library's last row on a computer that can hold programs: pick one.
fn add_program_row(on: &OnAct) -> AnyElement {
    div()
        .id("nx-add-program")
        .flex()
        .items_center()
        .gap(px(14.))
        .min_w_0()
        .mx(px(-10.))
        .p(px(10.))
        .rounded(px(14.))
        .cursor_pointer()
        .hover(|d| d.bg(c(RAISE_2)))
        .child(div().size(px(56.)).flex_shrink_0().rounded(px(13.)).border_1().border_color(c(FILL_2)).flex().items_center().justify_center().child(ui_glyph("plus-thin", 22., c(DIM))))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().text_size(px(15.)).line_height(px(19.)).font_weight(FontWeight::MEDIUM).text_color(c(0xffffff)).child(t::store_add_program()))
                .child(div().mt(px(3.)).text_size(px(13.)).line_height(px(17.)).text_color(c(DIM)).child(add_program_hint())),
        )
        .on_click(click(on, || Act::AddProgram))
        .into_any_element()
}

/// A Steam game in the Library: its art, Play through Steam, and whether it shows as Playing.
fn steam_row(n: &Nexus, s: &SteamApp, i: usize, on: &OnAct) -> AnyElement {
    let app = s.app;
    let shared = !n.steam_private.contains(&app);
    let art: AnyElement = match s.art.clone() {
        Some(p) => gpui::StyledImage::object_fit(crate::pic::img_face(p, 56.).size_full(), ObjectFit::Cover).into_any_element(),
        None => glyph("gamepad", 26., c(MUTE)).into_any_element(),
    };
    let note: SharedString = if s.last_played > 0 {
        t::store_played(played_ago(s.last_played as i64 * 1000, n.now_ms)).into()
    } else {
        t::store_not_played().into()
    };
    let el = div()
        .id(SharedString::from(format!("nx-steam-{app}")))
        .flex()
        .items_center()
        .gap(px(14.))
        .min_w_0()
        .mx(px(-10.))
        .p(px(10.))
        .rounded(px(14.))
        .hover(|d| d.bg(c(RAISE_2)))
        .child(
            div()
                .relative()
                .size(px(56.))
                .flex_shrink_0()
                .child(div().size_full().rounded(px(13.)).overflow_hidden().bg(c(FILL)).flex().items_center().justify_center().child(art))
                .child(
                    div()
                        .absolute()
                        .right(px(-4.))
                        .bottom(px(-4.))
                        .size(px(20.))
                        .rounded_full()
                        .bg(c(BG))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(svg().path("ui/steam.svg").size(px(15.)).text_color(c(0xffffff))),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().truncate().text_size(px(15.)).line_height(px(19.)).font_weight(FontWeight::MEDIUM).text_color(c(0xffffff)).child(s.name.clone()))
                .child(div().mt(px(1.)).text_size(px(12.)).line_height(px(16.)).text_color(c(MUTE)).child(t::store_filter_steam()))
                .child(div().mt(px(3.)).truncate().text_size(px(13.)).line_height(px(17.)).text_color(c(DIM)).child(note)),
        )
        .children(overlay_switchable().then(|| overlay_switch(vector_core::presence::steam::game_id(app), None, s.name.clone(), on)))
        .child(
            div()
                .id(SharedString::from(format!("nx-steam-share-{app}")))
                .size(px(32.))
                .flex_shrink_0()
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|d| d.bg(c(FILL_2)))
                .child(glyph(if shared { "eye" } else { "eye-off" }, 17., if shared { c(DIM) } else { c(MUTE) }))
                .tip(if shared { t::store_steam_activity_shown() } else { t::store_steam_activity_hidden() })
                .on_click(click(on, move || Act::SteamShare(app, !shared))),
        )
        .child(if crate::steam::running() == Some(app) {
            btn(SharedString::from(format!("nx-steam-playing-{app}")), t::store_steam_playing(), true).h(px(32.)).px(px(16.)).text_size(px(13.)).cursor_default()
        } else {
            btn(SharedString::from(format!("nx-steam-play-{app}")), t::store_play(), false).h(px(32.)).px(px(16.)).text_size(px(13.)).on_click(click(on, move || Act::SteamPlay(app)))
        });
    let delay = i.min(14) as f32 * 0.018;
    rise(SharedString::from(format!("nx-rise-steam-{app}-{:?}", n.turned)), el, delay, 0.4, 8.)
}

/// The narrowest column an app's row takes.
const COLUMN: f32 = 320.;
/// A program's row also fits a path and three buttons beside its name.
const PROGRAM_COLUMN: f32 = 460.;

fn columns(width: f32) -> usize {
    columns_of(width, COLUMN)
}

fn columns_of(width: f32, narrowest: f32) -> usize {
    (((width + 18.) / (narrowest + 18.)).floor() as usize).max(1)
}

/// `.nx-rows`: as many 320px-or-wider columns as fit, 18px apart.
fn rows(items: Vec<AnyElement>, width: f32) -> AnyElement {
    rows_of(items, width, COLUMN)
}

fn rows_of(items: Vec<AnyElement>, width: f32, narrowest: f32) -> AnyElement {
    let cols = columns_of(width, narrowest);
    let mut grid = div().flex().flex_col().gap(px(2.));
    let mut it = items.into_iter().peekable();
    while it.peek().is_some() {
        let mut line = div().flex().gap(px(18.));
        for _ in 0..cols {
            line = line.child(div().flex_1().min_w_0().children(it.next()));
        }
        grid = grid.child(line);
    }
    grid.into_any_element()
}

/// [`rows`] of `apps` alone, however many: only the lines near the screen are laid out.
fn app_rows(n: &Nexus, apps: &[&MarketplaceApp], note: &dyn Fn(&MarketplaceApp) -> Option<String>, width: f32, on: &OnAct, key: &'static str) -> AnyElement {
    const GAP: f32 = 2.;
    let cols = columns(width);
    let (lines, pitch) = (apps.len().div_ceil(cols), ROW_TALL + GAP);
    let place = n.place("rows", key);
    // The page's first lines stay while they rise: built again, they would rise again.
    let opening = 2000.;
    let mut near = place.lines(&n.scroll, lines, pitch, opening);
    if n.turned.elapsed().as_secs_f32() <= RISING {
        near = 0..near.end.max((opening / pitch) as usize).min(lines);
    }
    let mut grid = div().w_full().pt(px(near.start as f32 * pitch)).flex().flex_col().gap(px(GAP));
    for line in near {
        let mut el = div().flex().flex_shrink_0().h(px(ROW_TALL)).gap(px(18.));
        for i in line * cols..(line + 1) * cols {
            el = el.child(div().flex_1().min_w_0().children(apps.get(i).map(|a| row(n, a, i, note(a), on, key))));
        }
        grid = grid.child(el);
    }
    let slot = gpui::StyleRefinement::default().w_full().h(px((lines as f32 * pitch - GAP).max(0.)));
    crate::lazy::lazy_near(slot, Some(grid.into_any_element()), Some((place, n.scroll.clone()))).into_any_element()
}

/// What a tile shows, owned.
#[derive(Hash)]
struct TileFace {
    id: String,
    name: String,
    sub: String,
    path: Option<PathBuf>,
}

fn tile_of(n: &Nexus, app: &MarketplaceApp, sub: Option<String>) -> TileFace {
    TileFace {
        id: app.id.clone(),
        name: app.name.clone(),
        sub: sub.unwrap_or_else(|| tag_label(&lead_tag(app))),
        path: n.icon_path(app),
    }
}

/// A tile as a keyed subtree, as [`row`].
fn tile(face: TileFace, narrow: bool, on: &OnAct, key: &'static str) -> AnyElement {
    use std::hash::{Hash, Hasher};
    let mut seen = std::hash::DefaultHasher::new();
    face.hash(&mut seen);
    let TileFace { id, name, sub, path } = face;
    let on = on.clone();
    gpui::keyed(SharedString::from(format!("nx-tile-{key}-{id}")), seen.finish(), tile_style(narrow), move |_, _| tile_face(id, name, sub, path, narrow, &on, key))
        .pure()
        .into_any_element()
}

/// A tile's width and height, and the gap between two.
fn tile_size(narrow: bool) -> (f32, f32) {
    if narrow { (84., 113.) } else { (100., 125.) }
}
const TILE_GAP: f32 = 18.;

fn tile_style(narrow: bool) -> gpui::StyleRefinement {
    let (w, h) = tile_size(narrow);
    gpui::StyleRefinement::default().w(px(w)).h(px(h)).flex_shrink_0()
}

fn tile_face(id: String, name: String, sub: String, path: Option<PathBuf>, narrow: bool, on: &OnAct, key: &str) -> AnyElement {
    let menu_id = id.clone();
    let group = SharedString::from(format!("nx-tile-{key}-{id}"));
    let on2 = on.clone();
    div()
        .id(group.clone())
        .group(group.clone())
        .flex()
        .flex_col()
        .items_start()
        .size_full()
        .cursor_pointer()
        .on_click(click(on, move || Act::Details(id.clone())))
        .on_mouse_down(gpui::MouseButton::Right, move |e, w, cx| on2(Act::Menu(menu_id.clone(), e.position), w, cx))
        .child(icon_of(path, &name, if narrow { 72. } else { 84. }).group_hover(group, |s| {
            s.top(px(-3.)).shadow(vec![gpui::BoxShadow {
                color: ca(0, 0, 0, 0.55),
                offset: gpui::point(px(0.), px(10.)),
                blur_radius: px(22.),
                spread_radius: px(0.),
                inset: false,
            }])
        }))
        .child(
            div()
                .w_full()
                .mt(px(9.))
                .truncate()
                .text_size(px(13.))
                .line_height(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(c(0xffffff))
                .child(name.clone()),
        )
        .child(
            div()
                .w_full()
                .truncate()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(c(MUTE))
                .child(sub),
        )
        .into_any_element()
}

/// `Shelf`: a titled row that scrolls sideways, with See All and arrows.
/// A shelf of `apps`, each with when it was last played where its tile says so. Built only near
/// the screen, as each of its tiles is; `above` it stand that many blocks, none shorter.
fn shelf(
    n: &Nexus,
    above: usize,
    key: &'static str,
    title: &str,
    glyph_name: Option<&str>,
    more: Option<Act>,
    apps: Vec<(&MarketplaceApp, Option<i64>)>,
    on: &OnAct,
) -> AnyElement {
    let place = n.place("shelf", key);
    let child = place.near(&n.scroll, above as f32 * (28. + 12. + 113. + 30.)).then(|| shelf_held(n, key, title, glyph_name, more, apps, on));
    let slot = gpui::StyleRefinement::default().w_full().h(px(28. + 12. + tile_size(n.narrow).1)).mt(px(if n.narrow { 30. } else { 36. }));
    crate::lazy::lazy_near(slot, child, Some((place, n.scroll.clone()))).into_any_element()
}

fn shelf_held(
    n: &Nexus,
    key: &'static str,
    title: &str,
    glyph_name: Option<&str>,
    more: Option<Act>,
    apps: Vec<(&MarketplaceApp, Option<i64>)>,
    on: &OnAct,
) -> AnyElement {
    use std::hash::{Hash, Hasher};
    let handle = n.shelves.get(key).cloned().unwrap_or_default();
    let narrow = n.narrow;
    let (wide, tall) = tile_size(narrow);
    let faces: Vec<Option<TileFace>> = apps
        .into_iter()
        .enumerate()
        .map(|(i, (app, played))| {
            let near = crate::lazy::near_across(&handle, i as f32 * (wide + TILE_GAP), wide, crate::lazy::UNSEEN);
            near.then(|| tile_of(n, app, played.map(|at| played_ago(at, n.now_ms))))
        })
        .collect();
    let at = crate::kit::scrolled(&handle);
    let max = f32::from(handle.max_offset().x);
    let (at_start, at_end) = (at <= 2., at >= max - 2.);
    let mut seen = std::hash::DefaultHasher::new();
    (&faces, title, narrow, more.is_some(), at_start, at_end, f32::from(handle.offset().x).to_bits()).hash(&mut seen);
    let style = gpui::StyleRefinement::default().w_full().h(px(28. + 12. + tall));
    let (title, glyph_name, on) = (title.to_string(), glyph_name.map(str::to_string), on.clone());
    gpui::keyed(SharedString::from(format!("nx-shelf-{key}")), seen.finish(), style, move |_, _| {
        shelf_face(key, title, glyph_name.as_deref(), more, faces, narrow, at_start, at_end, &handle, &on)
    })
    .pure()
    .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn shelf_face(
    key: &'static str,
    title: String,
    glyph_name: Option<&str>,
    more: Option<Act>,
    faces: Vec<Option<TileFace>>,
    narrow: bool,
    at_start: bool,
    at_end: bool,
    handle: &ScrollHandle,
    on: &OnAct,
) -> AnyElement {
    let (wide, tall) = tile_size(narrow);
    let tiles = faces.into_iter().map(|f| match f {
        Some(f) => tile(f, narrow, on, key),
        None => div().w(px(wide)).h(px(tall)).flex_shrink_0().into_any_element(),
    });
    let arrow = |dir: f32, disabled: bool| {
        div()
            .id(SharedString::from(format!("nx-arrow-{key}-{dir}")))
            .flex()
            .items_center()
            .justify_center()
            .size(px(28.))
            .rounded_full()
            .bg(c(FILL))
            .when(disabled, |d| d.opacity(0.3))
            .when(!disabled, |d| {
                d.cursor_pointer()
                    .hover(|s| s.bg(c(FILL_2)))
                    .on_click(click(on, move || Act::Shelf(key, dir)))
            })
            .child(glyph(if dir < 0. { "chevron-left" } else { "chevron-right" }, 14., c(0xffffff)))
    };
    let mut head = div().flex().items_center().gap(px(14.)).mb(px(12.)).h(px(28.));
    let mut title_el = h3(title);
    if let Some(g) = glyph_name {
        title_el = div().flex().items_center().child(glyph(g, 18., c(PRIMARY)).mr(px(8.))).child(title_el);
    }
    head = head.child(title_el).child(div().flex_1());
    if let Some(more) = more {
        let more = Rc::new(std::cell::RefCell::new(Some(more)));
        let on = on.clone();
        head = head.child(link(SharedString::from(format!("nx-more-{key}")), t::store_see_all()).on_click(move |_, w, cx| {
            if let Some(a) = more.borrow().as_ref().map(clone_act) {
                on(a, w, cx);
            }
        }));
    }
    head = head.child(div().flex().gap(px(6.)).child(arrow(-1., at_start)).child(arrow(1., at_end)));
    div()
        .child(head)
        .child(
            div()
                .relative()
                .mt(px(-6.))
                .mb(px(-10.))
                .child(
                    div()
                        .id(SharedString::from(format!("nx-track-{key}")))
                        .flex()
                        .gap(px(TILE_GAP))
                        .pt(px(6.))
                        .pb(px(10.))
                        .overflow_x_scroll()
                        .edge_fades(gpui::Edges { left: px(32.), right: px(32.), ..Default::default() })
                        .track_scroll(handle)
                        .children(tiles),
                ),
        )
        .into_any_element()
}

fn clone_act(a: &Act) -> Act {
    match a {
        Act::Show(v) => Act::Show(v.clone()),
        _ => Act::Show(View::All),
    }
}

fn spot_card(n: &Nexus, shown: &MarketplaceApp, enter: bool, on: &OnAct) -> AnyElement {
    let wash = n.wash.get(&shown.id).copied().unwrap_or(c(PRIMARY));
    let mut tags = div().flex().flex_wrap().gap(px(6.)).mt(px(14.));
    for t in tags_of(shown).take(3) {
        tags = tags.child(
            div()
                .flex()
                .items_center()
                .h(px(24.))
                .px(px(10.))
                .rounded_full()
                .bg(white_a(0.09))
                .text_color(white_a(0.82))
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .child(tag_label(t)),
        );
    }
    let id = shown.id.clone();
    let second = if is_multiplayer(shown) && is_installed(shown) {
        let id = id.clone();
        soft("nx-spot-friends", Some("users-multi"), t::store_play_with_friends(), false)
            .on_click(click(on, move || Act::PlayWith(id.clone())))
    } else {
        let id = id.clone();
        soft("nx-spot-details", None, t::store_details(), false).on_click(click(on, move || Act::Details(id.clone())))
    };
    let narrow = n.narrow;
    let art_size = if narrow { 76. } else { 132. };
    let art = || {
        div()
        .flex_shrink_0()
        .shadow(vec![gpui::BoxShadow {
            color: ca(0, 0, 0, 0.6),
            offset: gpui::point(px(0.), px(20.)),
            blur_radius: px(40.),
            spread_radius: px(0.),
            inset: false,
        }])
        .rounded(px(art_size * 0.225))
        .child(icon(n, shown, art_size))
    };
    let body = div()
        .flex()
        .when(narrow, |d| d.flex_col().items_start().gap(px(14.)).pt(px(20.)).px(px(18.)).pb(px(40.)).child(art()))
        .when(!narrow, |d| d.items_center().gap(px(28.)).pt(px(32.)).px(px(36.)).pb(px(44.)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .h(px(13.))
                        .mt(px(if narrow { 14. } else { 7. }))
                        .flex()
                        .text_size(px(11.))
                        .line_height(px(13.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c(PRIMARY))
                        .child(crate::kit::spaced(
                            if is_multiplayer(shown) { t::store_spotlight_together() } else { t::store_spotlight_new() }.to_uppercase(),
                            11. * 0.14,
                        )),
                )
                .child(
                    div()
                        .mt(px(if narrow { 12. } else { 14. }))
                        .mb(px(6.))
                        .text_size(px(if narrow { 25. } else { 34. }))
                        .line_height(px(if narrow { 29. } else { 38. }))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c(0xffffff))
                        .when(narrow, |d| d.truncate())
                        .child(shown.name.clone()),
                )
                .child(
                    div()
                        .max_w(px(470.))
                        // Slides of one height, so a swipe doesn't shift the page under it.
                        .when(narrow, |d| d.h(px(42.)))
                        .text_size(px(14.))
                        .line_height(px(21.))
                        .text_color(white_a(0.74))
                        .line_clamp(2)
                        .text_ellipsis()
                        .child(shown.description.clone()),
                )
                .child(tags)
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(10.))
                        .mt(px(20.))
                        .child(app_action(n, shown, true, on, "spot"))
                        .child(second),
                ),
        )
        .when(!narrow, |d| d.child(art()));
    let body = if enter { rise(SharedString::from(format!("nx-spot-{}", shown.id)), body, 0., 0.5, 8.) } else { body.into_any_element() };
    let radius = if narrow { 18. } else { 20. };
    let menu_id = shown.id.clone();
    let on_menu = on.clone();
    div()
        .id("nx-spot")
        .flex_1()
        .relative()
        .overflow_hidden()
        .when(!narrow, |d| d.min_h(px(250.)))
        .rounded(px(radius))
        .bg(c(0x0b0b0b))
        .cursor_pointer()
        .on_click(click(on, move || Act::Details(id.clone())))
        .on_mouse_down(gpui::MouseButton::Right, move |e, w, cx| on_menu(Act::Menu(menu_id.clone(), e.position), w, cx))
        .child(div().absolute().inset_0().rounded(px(radius)).bg(if narrow {
            gpui::linear_gradient(
                180.,
                gpui::linear_color_stop(wash.opacity(0.6), 0.),
                gpui::linear_color_stop(ca(3, 3, 3, 0.), 0.7),
            )
        } else {
            gpui::linear_gradient(
                90.,
                gpui::linear_color_stop(ca(3, 3, 3, 0.), 0.3),
                gpui::linear_color_stop(wash.opacity(0.6), 0.85),
            )
        }))
        .child(div().absolute().inset_0().rounded(px(radius)).bg(if narrow {
            gpui::linear_gradient(
                180.,
                gpui::linear_color_stop(ca(3, 3, 3, 0.3), 0.),
                gpui::linear_color_stop(ca(3, 3, 3, 0.9), 0.65),
            )
        } else {
            gpui::linear_gradient(
                90.,
                gpui::linear_color_stop(ca(3, 3, 3, 0.94), 0.),
                gpui::linear_color_stop(ca(3, 3, 3, 0.2), 1.),
            )
        }))
        .child(body)
        .child(div().absolute().inset_0().rounded(px(radius)).border_1().border_color(c(LINE_2)))
        .into_any_element()
}

fn spotlight(n: &Nexus, apps: &[&MarketplaceApp], on: &OnAct) -> Option<AnyElement> {
    let count = apps.len();
    let at = n.spot.min(count.checked_sub(1)?);
    let narrow = n.narrow;
    let mut dots = div()
        .absolute()
        .left(px(if narrow { 18. } else { 36. }))
        .bottom(px(if narrow { 16. } else { 18. }))
        .flex()
        .gap(px(6.));
    if count > 1 {
        for i in 0..count {
            dots = dots.child(
                div()
                    .id(SharedString::from(format!("nx-dot-{i}")))
                    .h(px(6.))
                    .w(px(if i == at { 20. } else { 6. }))
                    .rounded(px(3.))
                    .bg(if i == at { c(0xffffff) } else { white_a(0.28) })
                    .cursor_pointer()
                    .on_click({
                        let on = on.clone();
                        move |_, w, cx| {
                            cx.stop_propagation();
                            on(Act::Spot(i), w, cx)
                        }
                    }),
            );
        }
    }
    // A touch leaves the pointer behind, which is no hover to hold the turn for.
    let (on_in, on_out, on_swipe) = (on.clone(), on.clone(), on.clone());
    Some(
        n.swipe
            .frame("nx-spot-pane", |beside| {
                let i = match beside {
                    None => at,
                    Some(true) => (at + 1) % count,
                    Some(false) => (at + count - 1) % count,
                };
                spot_card(n, apps[i], beside.is_none() && !n.swipe.arrived, on)
            })
            .on_hover(move |hovered, w, cx| {
                if *hovered { on_in(Act::SpotHold(!w.last_input_was_touch()), w, cx) } else { on_out(Act::SpotHold(false), w, cx) }
            })
            .on_scroll(move |e, w, cx| on_swipe(Act::SpotSwipe(e.clone()), w, cx))
            .child(dots)
            .into_any_element(),
    )
}

fn unplayed<'a>(apps: &[&'a MarketplaceApp]) -> Vec<(&'a MarketplaceApp, Option<i64>)> {
    apps.iter().map(|a| (*a, None)).collect()
}

fn discover(n: &Nexus, width: f32, on: &OnAct) -> Vec<AnyElement> {
    let fit: Vec<&MarketplaceApp> = n.apps.iter().filter(|a| n.shows(a)).collect();
    let newest = newest_first(fit.iter().copied());
    let games: Vec<&MarketplaceApp> = newest.iter().copied().filter(|a| is_game(a)).collect();
    let together: Vec<&MarketplaceApp> = games.iter().copied().filter(|a| is_multiplayer(a)).collect();
    let tools: Vec<&MarketplaceApp> = newest.iter().copied().filter(|a| !is_game(a)).collect();
    let d = n.device;
    let mut out = Vec::new();
    out.push(tall_block(n, "spot", 0., || spotlight(n, &n.spotlight(), on)));
    let mut picks: Vec<(&'static str, SharedString, &str, &str, Vec<&MarketplaceApp>)> = Vec::new();
    if d.pad {
        picks.push(("pad", t::store_shelf_controller(), "gamepad", "controller", games.iter().copied().filter(|a| controls_of(a).pad).collect()));
    }
    if d.touch && !d.keys {
        picks.push(("touch", t::store_shelf_touch(), "touch", "mobile", newest.iter().copied().filter(|a| controls_of(a).touch).collect()));
    } else if d.keys {
        picks.push(("keys", t::store_shelf_keys(), "keyboard", "keyboard", newest.iter().copied().filter(|a| controls_of(a).keys).collect()));
    }
    for (key, title, g, tag, apps) in picks.into_iter().filter(|p| !p.4.is_empty()) {
        out.push(shelf(n, out.len(), key, &title, Some(g), Some(Act::Show(View::Category(tag.into()))), unplayed(&apps), on));
    }
    let recent: Vec<(&MarketplaceApp, Option<i64>)> = n
        .played
        .iter()
        .filter_map(|(id, at, _)| n.app(id).filter(|a| is_installed(a)).map(|a| (a, Some(*at))))
        .take(12)
        .collect();
    if !recent.is_empty() {
        out.push(shelf(n, out.len(), "recent", &t::store_shelf_recent(), None, Some(Act::Show(View::Library)), recent, on));
    }
    if !together.is_empty() {
        out.push(shelf(n, out.len(), "together", &t::store_shelf_together(), None, Some(Act::Show(View::Category("multiplayer".into()))), unplayed(&together), on));
    }
    let gap = if n.narrow { 30. } else { 36. };
    out.push(tall_block(n, "arrivals", gap, || {
        let arrivals: Vec<AnyElement> = newest.iter().take(6).enumerate().map(|(i, a)| row(n, a, i, None, on, "new")).collect();
        let block = div()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .mb(px(12.))
                    .child(h3(t::store_new_arrivals()))
                    .child(div().flex_1())
                    .child(link("nx-new-all", t::store_see_all()).on_click(click(on, || Act::Show(View::All)))),
            )
            .child(rows(arrivals, width))
            .into_any_element();
        Some(block)
    }));
    if !tools.is_empty() {
        let more = (tools.len() > 6).then(|| Act::Show(View::Category("app".into())));
        out.push(shelf(n, out.len(), "tools", &t::store_apps_tools(), None, more, unplayed(&tools), on));
    }
    out.push(tall_block(n, "cats", gap, || categories(n, &fit, &newest, width, on)));
    out
}

/// A block of the page whose height only its drawing tells, built near the screen.
fn tall_block(n: &Nexus, key: &str, gap: f32, build: impl FnOnce() -> Option<AnyElement>) -> AnyElement {
    let place = n.place("block", key);
    let child = place.near(&n.scroll, 0.).then(build);
    if matches!(child, Some(None)) {
        return div().into_any_element();
    }
    let child = child.flatten();
    crate::lazy::lazy_tall(gpui::StyleRefinement::default().w_full().mt(px(gap)), place, n.scroll.clone(), child).into_any_element()
}

fn categories(n: &Nexus, fit: &[&MarketplaceApp], newest: &[&MarketplaceApp], width: f32, on: &OnAct) -> Option<AnyElement> {
    let cats: Vec<(String, usize)> = genre_counts(fit.iter().copied()).into_iter().filter(|(_, c)| *c > 1).take(8).collect();
    if !cats.is_empty() {
        let narrow = n.narrow;
        let (cols, cat_gap, face) = if narrow { (2, 8., 28.) } else { ((((width + 10.) / (210. + 10.)).floor() as usize).max(1), 10., 34.) };
        let mut grid = div().flex().flex_col().gap(px(cat_gap));
        let mut it = cats.iter().peekable();
        while it.peek().is_some() {
            let mut line = div().flex().gap(px(cat_gap));
            for _ in 0..cols {
                let cell = it.next().map(|(tag, count)| {
                    let group = SharedString::from(format!("nx-cat-{tag}"));
                    let v = View::Category(tag.clone());
                    let mut faces = div().flex().flex_shrink_0();
                    for (k, a) in newest.iter().filter(|a| in_category(a, tag)).take(if narrow { 2 } else { 3 }).enumerate() {
                        let (dx, dy) = [(-4., 0.), (0., -3.), (4., 0.)][k];
                        faces = faces.child(
                            div()
                                .relative()
                                .when(k > 0, |d| d.ml(px(-10.)))
                                .rounded(px(face * 0.225 + 2.))
                                .border_2()
                                .border_color(c(RAISE))
                                .group_hover(group.clone(), move |s| s.left(px(dx)).top(px(dy)).border_color(c(RAISE_2)))
                                .child(icon(n, a, face)),
                        );
                    }
                    div()
                        .id(group.clone())
                        .group(group.clone())
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.))
                        .h(px(if narrow { 62. } else { 68. }))
                        .pl(px(if narrow { 12. } else { 16. }))
                        .pr(px(if narrow { 10. } else { 14. }))
                        .rounded(px(14.))
                        .bg(c(RAISE))
                        .border_1()
                        .border_color(c(LINE))
                        .cursor_pointer()
                        .hover(|s| s.bg(c(RAISE_2)))
                        .on_click(click(on, move || Act::Show(v.clone())))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .min_w_0()
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(15.))
                                        .line_height(px(19.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(c(0xffffff))
                                        .child(tag_label(tag)),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .line_height(px(16.))
                                        .text_color(c(MUTE))
                                        .child(t::store_app_count(*count)),
                                ),
                        )
                        .child(faces)
                });
                line = line.child(div().flex_1().min_w_0().children(cell));
            }
            grid = grid.child(line);
        }
        return Some(div().child(div().flex().items_center().mb(px(12.)).child(h3(t::store_browse()))).child(grid).into_any_element());
    }
    None
}

fn empty(g: &str, title: SharedString, hint: SharedString, button: Option<(SharedString, Act)>, on: &OnAct, pulse: bool) -> AnyElement {
    let mut col = div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(6.))
        .py(px(72.))
        .px(px(20.))
        .child({
            let g = glyph(g, 40., if pulse { c(PRIMARY) } else { c(0x3a3a3a) }).mb(px(10.));
            if pulse {
                g.with_animation(
                    "nx-pulse",
                    gpui::Animation::new(std::time::Duration::from_millis(1400)).repeat(),
                    |s, t| s.opacity(1. - 0.65 * (t * std::f32::consts::PI).sin()),
                )
                .into_any_element()
            } else {
                g.into_any_element()
            }
        })
        .child(
            div()
                .text_size(px(17.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(0xffffff))
                .child(title),
        );
    if !hint.is_empty() {
        col = col.child(
            div()
                .max_w(px(340.))
                .mb(px(12.))
                .text_center()
                .text_size(px(14.))
                .text_color(c(MUTE))
                .child(hint),
        );
    }
    if let Some((label, act)) = button {
        let act = Rc::new(std::cell::RefCell::new(Some(act)));
        let on = on.clone();
        col = col.child(btn("nx-empty-btn", label, true).on_click(move |_, w, cx| {
            let a = act.borrow_mut().take();
            if let Some(a) = a {
                on(a, w, cx);
            }
        }));
    }
    col.into_any_element()
}

fn browse(n: &Nexus, q: &str, width: f32, on: &OnAct) -> Vec<AnyElement> {
    let yours = q.is_empty() && matches!(n.view, View::Library | View::Updates);
    let played: HashMap<&str, i64> = n.played.iter().map(|(id, at, _)| (id.as_str(), *at)).collect();
    let mut all: Vec<&MarketplaceApp> = if !q.is_empty() {
        let mut v: Vec<_> = n.apps.iter().filter(|a| matches(a, q)).collect();
        v.sort_by(|a, b| search_rank(a, q).cmp(&search_rank(b, q)).then(b.published_at.cmp(&a.published_at)));
        v
    } else {
        match &n.view {
            View::Library if matches!(n.lib_kind(), LibFilter::Steam | LibFilter::Programs) => Vec::new(),
            View::Library => {
                let mut v: Vec<_> = n.apps.iter().filter(|a| is_installed(a)).collect();
                v.sort_by(|a, b| {
                    played.get(b.id.as_str()).unwrap_or(&0).cmp(played.get(a.id.as_str()).unwrap_or(&0)).then(a.name.cmp(&b.name))
                });
                v
            }
            View::Updates => n.apps.iter().filter(|a| a.update_available).collect(),
            View::Category(cat) => newest_first(n.apps.iter().filter(|a| in_category(a, cat))),
            _ => newest_first(n.apps.iter()),
        }
    };
    let unfit = if yours { 0 } else { all.iter().filter(|a| !a.delisted && !fits(a, n.device)).count() };
    if !yours {
        all.retain(|a| n.shows(a));
    }
    let updates: Vec<&MarketplaceApp> = n.apps.iter().filter(|a| a.update_available).collect();
    let updating = updates.iter().any(|a| n.actions.contains_key(&a.id));
    let mut out = Vec::new();
    if q.is_empty() && matches!(n.view, View::Library | View::Updates) && !updates.is_empty() {
        out.push(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .mb(px(14.))
                .pl(px(16.))
                .pr(px(10.))
                .py(px(10.))
                .rounded(px(14.))
                .bg(crate::theme::ta(crate::theme::PRIMARY, 0.09))
                .border_1()
                .border_color(crate::theme::ta(crate::theme::PRIMARY, 0.22))
                .child(glyph("arrow-up", 18., c(PRIMARY)))
                .child(
                    div()
                        .flex_1()
                        .text_size(px(14.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(c(0xffffff))
                        .child(t::store_updates_ready(updates.len())),
                )
                .child(
                    btn("nx-update-all", if updating { t::store_updating() } else { t::store_update_all() }, true)
                        .h(px(30.))
                        .px(px(14.))
                        .text_size(px(13.))
                        .when(updating, |d| d.opacity(0.5))
                        .when(!updating, |d| d.on_click(click(on, || Act::UpdateAll))),
                )
                .into_any_element(),
        );
    }
    let g = if n.device.touch && !n.device.keys { "touch" } else { "keyboard" };
    let library = matches!(n.view, View::Library);
    let steam: Vec<&SteamApp> = if library && matches!(n.lib_kind(), LibFilter::All | LibFilter::Steam) {
        n.steam_games().filter(|s| q.is_empty() || s.name.to_lowercase().contains(q)).collect()
    } else {
        Vec::new()
    };
    let kind = n.lib_kind();
    let programs: Vec<&crate::programs::Program> = if library && matches!(kind, LibFilter::All | LibFilter::Programs) {
        n.programs.iter().filter(|p| q.is_empty() || p.name.to_lowercase().contains(q)).collect()
    } else {
        Vec::new()
    };
    let can_add = library && q.is_empty() && crate::programs::supported() && matches!(kind, LibFilter::All | LibFilter::Programs);
    if library && q.is_empty() && n.lib_kinds() > 1 {
        out.push(lib_filters(n, on));
    }
    if !steam.is_empty() || !programs.is_empty() {
        let mut items: Vec<AnyElement> = all
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let note = q.is_empty().then(|| match played.get(a.id.as_str()) {
                    Some(at) => t::store_played(played_ago(*at, n.now_ms)).into(),
                    None => t::store_not_played().into(),
                });
                row(n, a, i, note, on, "list")
            })
            .collect();
        let base = items.len();
        items.extend(steam.iter().enumerate().map(|(i, s)| steam_row(n, s, base + i, on)));
        if programs.is_empty() {
            if can_add {
                items.push(add_program_row(on));
            }
            out.push(rows(items, width));
        } else {
            let base = items.len();
            if !items.is_empty() {
                out.push(rows(items, width));
            }
            let running = crate::programs::running();
            let mut own: Vec<AnyElement> = programs.iter().enumerate().map(|(i, p)| program_row(p, running.contains(&p.label()), base + i, on)).collect();
            if can_add {
                own.push(add_program_row(on));
            }
            out.push(rows_of(own, width, PROGRAM_COLUMN));
        }
    } else if !all.is_empty() {
        let note = |a: &MarketplaceApp| {
            (matches!(n.view, View::Library) && q.is_empty()).then(|| match played.get(a.id.as_str()) {
                Some(at) => t::store_played(played_ago(*at, n.now_ms)).into(),
                None => t::store_not_played().into(),
            })
        };
        if can_add {
            let mut items: Vec<_> = all.iter().enumerate().map(|(i, a)| row(n, a, i, note(a), on, "list")).collect();
            items.push(add_program_row(on));
            out.push(rows(items, width));
        } else {
            out.push(app_rows(n, &all, &note, width, on, "list"));
        }
    } else if !q.is_empty() && unfit == 0 {
        out.push(empty("search", t::store_no_results(q), t::store_no_results_hint(), None, on, false));
    } else if can_add && kind == LibFilter::Programs {
        out.push(empty("gamepad", t::store_programs_empty(), add_program_hint(), Some((t::store_add_program(), Act::AddProgram)), on, false));
    } else if library && q.is_empty() {
        out.push(empty("grid", t::store_library_empty(), t::store_library_empty_hint(), Some((t::store_discover_apps(), Act::Show(View::Discover))), on, false));
        if can_add {
            out.push(rows(vec![add_program_row(on)], width));
        }
    } else if matches!(n.view, View::Updates) && q.is_empty() {
        out.push(empty("check-circle", t::store_up_to_date(), t::store_up_to_date_hint(), None, on, false));
    } else {
        out.push(empty(g, t::store_nothing_fits(), t::store_nothing_fits_hint(), None, on, false));
    }
    if unfit > 0 {
        let fit_only = n.fit_only;
        out.push(
            div()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .mt(px(22.))
                .text_size(px(13.))
                .text_color(c(MUTE))
                .child(glyph(g, 15., c(MUTE)))
                .child(if fit_only { t::store_unfit(unfit) } else { t::store_showing_unfit() })
                .child(
                    link("nx-fit-link", if fit_only { t::store_show() } else { t::store_hide() })
                        .text_size(px(13.))
                        .on_click(click(on, move || Act::FitOnly(!fit_only))),
                )
                .into_any_element(),
        );
    }
    out
}

fn details(n: &Nexus, app: &MarketplaceApp, publisher: Option<&(SharedString, Option<PathBuf>)>, on: &OnAct) -> AnyElement {
    let action = n.actions.get(&app.id);
    let busy = action.is_some_and(|a| a.kind != Kind::Failed);
    let installed = is_installed(app);
    let npub_short = if app.publisher.len() > 20 {
        format!("{}…{}", &app.publisher[..12], &app.publisher[app.publisher.len() - 8..])
    } else {
        app.publisher.clone()
    };
    let maker = app
        .developer
        .clone()
        .or_else(|| publisher.map(|p| p.0.to_string()))
        .unwrap_or_else(|| t::store_unknown_maker().into());
    let narrow = n.narrow;
    let fill = |d: gpui::Stateful<gpui::Div>| d.when(narrow, |d| d.flex_1().min_w_0());
    let mut actions = div()
        .flex()
        .flex_wrap()
        .gap(px(10.))
        .mt(px(if narrow { 18. } else { 16. }))
        .child(fill(action_button(n.actions.get(&app.id), app, true, on, "detail")));
    if is_multiplayer(app) {
        let id = app.id.clone();
        let b = fill(soft("nx-d-friends", Some("users-multi"), t::store_play_with_friends(), busy));
        actions = actions.child(if busy { b } else { b.on_click(click(on, move || Act::PlayWith(id.clone()))) });
    }
    let mine = !n.me.is_empty() && app.publisher == n.me && !app.delisted;
    if mine {
        let id = app.id.clone();
        actions = actions.child(
            fill(soft("nx-d-edit", Some("edit"), t::store_edit_listing(), false))
                .when(narrow, |d| d.flex_basis(gpui::relative(1.)))
                .on_click(click(on, move || Act::EditListing(id.clone()))),
        );
    }
    let copy_id = app.id.clone();
    let id_block = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .text_size(px(if narrow { 23. } else { 30. }))
                        .line_height(px(if narrow { 28. } else { 34. }))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c(0xffffff))
                        .child(app.name.clone())
                        .child(
                            div()
                                .id("nx-copy-link")
                                .tip(t::store_copy_link())
                                .cursor_pointer()
                                .opacity(0.)
                                .hover(|s| s.opacity(1.))
                                .on_click(click(on, move || Act::CopyLink(copy_id.clone())))
                                .child(glyph("share", 16., c(DIM))),
                        ),
                )
                .child(div().mt(px(4.)).text_size(px(14.)).text_color(c(PRIMARY)).child(maker));
    let head = if narrow {
        div()
            .pt(px(6.))
            .pb(px(20.))
            .child(div().flex().items_center().gap(px(16.)).child(icon(n, app, 88.)).child(id_block))
            .child(actions)
    } else {
        div()
            .flex()
            .items_center()
            .gap(px(24.))
            .pt(px(6.))
            .pb(px(24.))
            .child(icon(n, app, 112.))
            .child(id_block.child(actions))
    };
    let fact = |k: SharedString, v: String, s: Option<String>, first: bool| {
        div()
            .when(narrow, |d| d.w_1_2())
            .when(!narrow, |d| d.flex_1())
            .min_w_0()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(3.))
            .px(px(8.))
            .when(!first, |d| d.border_l_1().border_color(c(LINE_2)))
            .child(
                div()
                    .h(px(24.))
                    .flex()
                    .items_center()
                    .text_size(px(11.))
                    .line_height(px(24.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(c(MUTE))
                    .child(crate::kit::spaced(k.to_uppercase(), 11. * 0.12)),
            )
            .child(
                div()
                    .max_w_full()
                    .truncate()
                    .text_size(px(16.))
                    .line_height(px(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c(0xffffff))
                    .child(v),
            )
            .children(s.map(|s| div().text_size(px(11.)).text_color(c(PRIMARY)).child(s)))
    };
    let game = is_game(app);
    let facts = div()
        .flex()
        .when(narrow, |d| d.flex_wrap().gap_y(px(14.)))
        .py(px(14.))
        .border_t_1()
        .border_b_1()
        .border_color(c(LINE_2))
        .child(fact(
            t::store_version(),
            app.version.clone(),
            app.update_available.then(|| app.installed_version.clone()).flatten().map(|v| t::store_you_have(v).into()),
            true,
        ))
        .child(fact(t::store_size(), crate::media::format_bytes_with(app.size as f64, 1, false), None, false))
        .child(fact(t::store_released(), publish_date(app.published_at), None, narrow))
        .child(fact(
            if game { t::store_players() } else { t::store_kind() },
            if game { if is_multiplayer(app) { t::store_multiplayer() } else { t::store_solo() } } else { t::store_app() }.into(),
            None,
            false,
        ));
    let ctl = controls_of(app);
    let d = n.device;
    let mut page = div().max_w(px(760.)).w_full().mx_auto().child(head).child(facts);
    if ctl.touch || ctl.pad || ctl.keys {
        let play = |g: &str, label: SharedString, have: bool| {
            div()
                .flex()
                .items_center()
                .gap(px(7.))
                .text_size(px(14.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if have { c(PRIMARY) } else { c(MUTE) })
                .child(glyph(g, 17., if have { c(PRIMARY) } else { c(MUTE) }))
                .child(label)
        };
        let mut plays = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(14.))
            .gap_y(px(8.))
            .py(px(14.))
            .border_b_1()
            .border_color(c(LINE_2))
            .child(
                div()
                    .mr(px(4.))
                    .h(px(24.))
                    .flex()
                    .items_center()
                    .text_size(px(11.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(c(MUTE))
                    .child(crate::kit::spaced(t::store_plays_with().to_uppercase(), 11. * 0.12)),
            );
        if ctl.touch {
            plays = plays.child(play("touch", t::store_control_touch(), d.touch));
        }
        if ctl.pad {
            plays = plays.child(play("gamepad", t::store_control_pad(), d.pad));
        }
        if ctl.keys {
            plays = plays.child(play("keyboard", t::store_control_keys(), d.keys));
        }
        page = page.child(plays);
    }
    if !fits(app, d) {
        page = page.child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .mt(px(14.))
                .px(px(14.))
                .py(px(10.))
                .rounded(px(12.))
                .bg(ca(252, 165, 89, 0.1))
                .text_color(c(FAIR))
                .text_size(px(13.))
                .line_height(px(18.2))
                .child(glyph("info", 16., c(FAIR)))
                .child(t::store_made_for(&needs_label(app))),
        );
    }
    let tags: Vec<&String> = tags_of(app).collect();
    if !tags.is_empty() {
        let mut chips = div().flex().flex_wrap().gap(px(8.)).mt(px(20.));
        for t in tags {
            let v = View::Category(t.clone());
            chips = chips.child(chip(SharedString::from(format!("nx-tag-{t}")), tag_label(t)).on_click(click(on, move || Act::Show(v.clone()))));
        }
        page = page.child(chips);
    }
    let prose = |text: String| {
        div()
            .text_size(px(15.))
            .line_height(px(24.))
            .text_color(white_a(0.78))
            .whitespace_normal()
            .child(text)
    };
    if !app.description.is_empty() {
        page = page.child(div().mt(px(32.)).child(h3(t::store_about()).mb(px(10.))).child(prose(app.description.clone())));
    }
    if let Some(log) = app.changelog.as_ref().filter(|l| !l.is_empty()) {
        page = page.child(
            div()
                .mt(px(32.))
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .justify_between()
                        .gap(px(12.))
                        .mb(px(10.))
                        .child(h3(t::store_whats_new()))
                        .child(div().text_size(px(13.)).text_color(c(MUTE)).child(t::store_version_number(app.version.as_str()))),
                )
                .child(prose(log.clone())),
        );
    }
    if installed && (!app.requested_permissions.trim().is_empty() || n.perms.as_ref().is_some_and(|p| p.0 == app.id)) {
        page = page.child(permissions(n, app, on));
    }
    let pub_npub = app.publisher.clone();
    let avatar = match publisher.and_then(|p| p.1.clone()) {
        Some(p) => crate::pic::img_face(p, 40.).size_full().object_fit(ObjectFit::Cover).into_any_element(),
        None => glyph("user-circle", 22., c(0x6f6f6f)).into_any_element(),
    };
    page = page.child(
        div()
            .mt(px(32.))
            .child(h3(t::store_publisher()).mb(px(10.)))
            .child(
                div()
                    .id("nx-pub")
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .w_full()
                    .px(px(16.))
                    .py(px(12.))
                    .rounded(px(14.))
                    .bg(c(RAISE))
                    .border_1()
                    .border_color(c(LINE))
                    .cursor_pointer()
                    .hover(|s| s.bg(c(RAISE_2)))
                    .on_click(click(on, move || Act::Publisher(pub_npub.clone())))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_shrink_0()
                            .size(px(40.))
                            .rounded_full()
                            .overflow_hidden()
                            .bg(c(FILL))
                            .child(avatar),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(15.))
                                    .line_height(px(19.))
                                    .text_color(c(0xffffff))
                                    .child(publisher.map(|p| p.0.to_string()).unwrap_or_else(|| npub_short.clone())),
                            )
                            .when(publisher.is_some(), |d| {
                                d.child(div().text_size(px(12.)).line_height(px(16.)).text_color(c(MUTE)).child(npub_short.clone()))
                            }),
                    )
                    .child(glyph("chevron-right", 16., c(MUTE))),
            ),
    );
    let info_row = |k: SharedString, v: AnyElement, first: bool| {
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .min_h(px(52.))
            .px(px(16.))
            .py(px(10.))
            .when(!first, |d| d.border_t_1().border_color(c(LINE_2)))
            .child(div().flex_shrink_0().w(px(110.)).text_size(px(14.)).text_color(c(MUTE)).child(k))
            .child(v)
    };
    let value = |s: String| {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .justify_end()
            .child(div().truncate().text_size(px(14.)).text_color(c(0xffffff)).child(s))
            .into_any_element()
    };
    let mut info = div()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(14.))
        .bg(c(RAISE))
        .border_1()
        .border_color(c(LINE));
    let mut first = true;
    if let Some(dev) = &app.developer {
        info = info.child(info_row(t::store_developer(), value(dev.clone()), true));
        first = false;
    }
    info = info.child(info_row(t::store_category(), value(if game { t::store_game() } else { t::store_app() }.into()), first));
    if installed && let Some(v) = &app.installed_version {
        info = info.child(info_row(t::store_installed(), value(t::store_version_number(v.as_str()).into()), false));
    }
    if let Some(url) = &app.source_url {
        let u = url.clone();
        info = info.child(info_row(
            t::store_source(),
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .justify_end()
                .child(
                    div()
                        .id("nx-source")
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .min_w_0()
                        .text_size(px(14.))
                        .text_color(c(PRIMARY))
                        .cursor_pointer()
                        .on_click(click(on, move || Act::OpenUrl(u.clone())))
                        .child(div().truncate().child(source_url(url)))
                        .child(glyph("external", 12., c(PRIMARY))),
                )
                .into_any_element(),
            false,
        ));
    }
    info = info.child(info_row(
        t::store_app_id(),
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .justify_end()
            .child(div().truncate().font_family(MONO).text_size(px(12.)).text_color(c(0xffffff)).child(app.id.clone()))
            .into_any_element(),
        false,
    ));
    let mut sec = div().mt(px(32.)).child(h3(t::store_information()).mb(px(10.))).child(info);
    if app.delisted {
        sec = sec.child(div().mt(px(10.)).text_size(px(13.)).text_color(c(MUTE)).child(t::store_delisted_note()));
    }
    if installed {
        let (id, label) = (
            app.id.clone(),
            match action {
                Some(a) if a.kind == Kind::Uninstalling => a.label.to_string(),
                _ => t::store_uninstall(app.name.as_str()).into(),
            },
        );
        sec = sec.child(
            div()
                .id("nx-uninstall")
                .flex()
                .items_center()
                .justify_center()
                .w_full()
                .h(px(44.))
                .mt(px(14.))
                .rounded(px(12.))
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(DANGER))
                .when(busy, |d| d.opacity(0.5))
                .when(!busy, |d| {
                    d.cursor_pointer()
                        .hover(|s| s.bg(crate::theme::ta(crate::theme::DANGER, 0.12)))
                        .on_click(click(on, move || Act::Uninstall(id.clone())))
                })
                .child(label),
        );
    }
    if mine {
        let (id, label) = (
            app.id.clone(),
            match action {
                Some(a) if a.kind == Kind::Delisting => a.label.clone(),
                _ => t::store_delist(),
            },
        );
        sec = sec.child(
            div()
                .id("nx-delist")
                .flex()
                .items_center()
                .justify_center()
                .w_full()
                .h(px(44.))
                .mt(px(if installed { 4. } else { 14. }))
                .rounded(px(12.))
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(DANGER))
                .when(busy, |d| d.opacity(0.5))
                .when(!busy, |d| {
                    d.cursor_pointer()
                        .hover(|s| s.bg(crate::theme::ta(crate::theme::DANGER, 0.12)))
                        .on_click(click(on, move || Act::Delist(id.clone())))
                })
                .child(label),
        );
    }
    page.child(sec).into_any_element()
}

/// The whole Nexus, `width` wide beside the rail.
pub fn view(
    n: &Nexus,
    publisher: Option<&(SharedString, Option<PathBuf>)>,
    width: f32,
    on: &OnAct,
    cx: &App,
) -> AnyElement {
    let q = n.query(cx);
    let searching = !q.is_empty();
    let app = n.details.as_deref().and_then(|id| n.app(id));
    let title: String = match (app, searching, &n.view) {
        (Some(a), _, _) => a.name.clone(),
        (_, true, _) => t::store_search().into(),
        (_, _, View::Library) => t::store_library().into(),
        (_, _, View::Updates) => t::store_updates().into(),
        (_, _, View::All) => t::store_all_apps().into(),
        (_, _, View::Category(c)) if c == "app" => t::store_apps_tools().into(),
        (_, _, View::Category(c)) => tag_label(c),
        _ => t::store_discover().into(),
    };
    let count = |n: usize| String::from(t::store_app_count(n));
    let fit: Vec<&MarketplaceApp> = n.apps.iter().filter(|a| n.shows(a)).collect();
    let heading: Option<(String, String)> = if searching {
        Some((t::store_results().into(), count(fit.iter().filter(|a| matches(a, &q)).count())))
    } else {
        match &n.view {
            View::Library => Some((t::store_library().into(), count(n.library_count()))),
            View::Updates => Some((t::store_updates().into(), String::new())),
            View::All => Some((t::store_all_apps().into(), count(fit.len()))),
            View::Category(c) => Some((title.clone(), count(fit.iter().filter(|a| in_category(a, c)).count()))),
            View::Discover => None,
        }
    };
    let main_w = if n.slim { width } else { width - crate::ui::list_w() };
    let pad = if n.narrow { 16. } else { 32. };
    let inner = main_w.min(PAGE_MAX) - pad * 2.;
    let mut page = div()
        .w_full()
        .max_w(px(PAGE_MAX))
        .mx_auto()
        .pt(px(if n.narrow { 16. } else { 24. }))
        .px(px(pad))
        .pb(px(if n.narrow { 56. } else { 72. }));
    if n.loading && n.apps.is_empty() {
        page = page.child(empty("nexus", t::store_loading(), SharedString::default(), None, on, true));
    } else if !n.error.is_empty() && n.apps.is_empty() {
        page = page.child(empty("info", t::store_failed(), n.error.clone().into(), Some((t::store_try_again(), Act::Retry)), on, false));
    } else if let Some(app) = app {
        page = page.child(details(n, app, publisher, on));
    } else {
        if let Some((t, sub)) = heading {
            page = page.child(
                div()
                    .flex()
                    .items_baseline()
                    .gap(px(12.))
                    .mt(px(2.))
                    .mb(px(18.))
                    .child(
                        div()
                            .text_size(px(if n.narrow { 24. } else { 28. }))
                            .line_height(px(if n.narrow { 28. } else { 32. }))
                            .font_weight(FontWeight::BOLD)
                            .text_color(c(0xffffff))
                            .child(t),
                    )
                    .when(!sub.is_empty(), |d| d.child(div().text_size(px(14.)).text_color(c(MUTE)).child(sub))),
            );
        }
        page = page.children(if matches!(n.view, View::Discover) && !searching {
            discover(n, inner, on)
        } else {
            browse(n, &q, inner, on)
        });
    }
    let page = page.with_animation(
        SharedString::from(format!("nx-page-{:?}", n.turned)),
        gpui::Animation::new(std::time::Duration::from_millis(if app.is_some() { 340 } else if n.slim && n.returning { 300 } else { 320 })),
        {
            let push = n.slim && app.is_some();
            let pop = n.slim && app.is_none() && n.returning;
            move |d, t| {
                let e = crate::kit::bezier(0.22, 1., 0.36, 1.)(t);
                if push {
                    d.opacity(e).ml(px(32. * (1. - e)))
                } else if pop {
                    d.opacity(e).ml(px(-20. * (1. - e)))
                } else {
                    d.opacity(e).mt(px(8. * (1. - e)))
                }
            }
        },
    );
    let back = app.is_some() || n.slim;
    let title = if n.slim { app.map(|a| a.name.clone()).unwrap_or_else(|| t::store_title().into()) } else { title };
    let closes = app.is_none();
    let top = div()
        .h(px(if n.slim { 56. } else { 50. }))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(6.))
        .pl(px(if n.slim { 10. } else if back { 12. } else { 28. }))
        .pr(px(if n.slim { 10. } else { 14. }))
        .border_b_1()
        .border_color(c(if n.slim { 0x191919 } else { 0x171717 }))
        .when(back, |d| {
            d.child(
                div()
                    .id("nx-top-back")
                    .group("nx-top-back")
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(36.))
                    .rounded_full()
                    .cursor_pointer()
                    .hover(|s| s.bg(c(0x151515)))
                    .on_click(click(on, move || if closes { Act::Close } else { Act::CloseDetails }))
                    .child(glyph("chevron-left", 20., c(0xb2b2b2)).group_hover("nx-top-back", |s| s.text_color(c(0xffffff)))),
            )
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(if n.slim { 17. } else { 16. }))
                .line_height(px(19.))
                .when(n.slim, |d| d.text_center().font_weight(FontWeight::BOLD))
                .text_color(c(0xffffff))
                .child(title),
        )
        .child(
            div()
                .id("nx-refresh")
                .aria_label(t::store_refresh())
                .group("nx-refresh")
                .flex()
                .items_center()
                .justify_center()
                .size(px(36.))
                .rounded_full()
                .when(!n.loading, |d| {
                    d.cursor_pointer().hover(|s| s.bg(c(0x151515))).on_click(click(on, || Act::Retry))
                })
                .child({
                    let g = glyph("refresh", 17., c(0xb2b2b2)).group_hover("nx-refresh", |s| s.text_color(c(0xffffff)));
                    if n.loading {
                        g.with_animation(
                            "nx-spin",
                            gpui::Animation::new(std::time::Duration::from_millis(900)).repeat(),
                            |s, t| s.with_transformation(gpui::Transformation::rotate(gpui::radians(t * std::f32::consts::TAU))),
                        )
                        .into_any_element()
                    } else {
                        g.into_any_element()
                    }
                }),
        );
    let main = div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .child(top)
        .children((n.slim && app.is_none()).then(|| slim_head(n, &q, on)))
        .child(
            div()
                .id("nx-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&n.scroll)
                .child(page),
        );
    let root = div()
        .size_full()
        .flex()
        .bg(c(BG))
        .font_family(RUBIK)
        .when(!n.slim, |d| d.child(nav(n, on, cx)))
        .child(main);
    // `nx-open`, from the clock so the closing copy never replays it.
    let e = crate::kit::bezier(0.22, 1., 0.36, 1.)((n.opened.elapsed().as_secs_f32() / 0.24).min(1.));
    gpui::zoom(root).shift(0., 10. * (1. - e)).opacity(e).into_any_element()
}

/// `.nx-mhead`: on a phone, the search, then the pages and busiest categories as one strip.
fn slim_head(n: &Nexus, q: &str, on: &OnAct) -> AnyElement {
    use std::hash::{Hash, Hasher};
    let searching = !q.is_empty();
    let fit: Vec<&MarketplaceApp> = n.apps.iter().filter(|a| n.shows(a)).collect();
    let updates = n.apps.iter().filter(|a| a.update_available).count();
    let mut chips: Vec<(View, String, usize)> = vec![(View::Discover, t::store_discover().into(), 0), (View::Library, t::store_library().into(), 0)];
    if updates > 0 {
        chips.push((View::Updates, t::store_updates().into(), updates));
    }
    chips.push((View::All, t::store_all().into(), 0));
    if n.apps.iter().any(|a| !is_game(a)) {
        chips.push((View::Category("app".into()), t::store_apps_tools().into(), 0));
    }
    for (tag, _) in genre_counts(fit.iter().copied()).into_iter().filter(|(_, c)| *c > 1).take(10) {
        let label = tag_label(&tag);
        chips.push((View::Category(tag), label, 0));
    }
    let lit = |d: gpui::Stateful<gpui::Div>, on: bool| {
        if on { d.bg(c(PRIMARY).opacity(0.16)).text_color(c(PRIMARY)) } else { d }
    };
    let fit_only = n.fit_only;
    let fit_glyph = if n.device.touch && !n.device.keys { "touch" } else { "keyboard" };
    let here = chips.iter().position(|(v, ..)| !searching && n.view == *v);
    let mut seen = std::hash::DefaultHasher::new();
    chips.iter().for_each(|(_, label, count)| (label, count).hash(&mut seen));
    (here, fit_only, fit_glyph, f32::from(n.chips.offset().x).to_bits()).hash(&mut seen);
    let strip_style = gpui::StyleRefinement::default().w_full().h(px(57.)).flex_shrink_0();
    let (on_strip, scroll) = (on.clone(), n.chips.clone());
    let strip = gpui::keyed("nx-mchips-kept", seen.finish(), strip_style, move |_, _| {
        let on = &on_strip;
        let mut strip = div()
            .id("nx-mchips")
            .flex()
            .gap(px(8.))
            .py(px(12.))
            .px(px(16.))
            .overflow_x_scroll()
            .track_scroll(&scroll)
            .border_b_1()
            .border_color(c(0x191919))
            .child(
                lit(chip("nx-chip-fit", t::store_fits().into()), fit_only)
                    .gap(px(6.))
                    .child(glyph(fit_glyph, 15., if fit_only { c(PRIMARY) } else { c(DIM) }))
                    .on_click(click(on, move || Act::FitOnly(!fit_only))),
            )
            .child(div().flex_shrink_0().w(px(1.)).my(px(6.)).mx(px(2.)).bg(c(LINE_2)));
        for (i, (v, label, count)) in chips.into_iter().enumerate() {
            let here = here == Some(i);
            let mut el = lit(chip(SharedString::from(format!("nx-mchip-{i}")), label), here).gap(px(6.));
            if count > 0 {
                el = el.child(
                    div()
                        .h(px(18.))
                        .min_w(px(18.))
                        .px(px(5.))
                        .rounded(px(10.))
                        .bg(c(PRIMARY))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(11.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c(0x000000))
                        .child(crate::lang::num(count)),
                );
            }
            strip = strip.child(el.on_click(click(on, move || Act::Show(v.clone()))));
        }
        strip.into_any_element()
    })
    .pure();
    let clear = on.clone();
    let search = div()
        .relative()
        .mt(px(12.))
        .mx(px(16.))
        .h(px(44.))
        .rounded(px(10.))
        .border_1()
        .border_color(c(0x2c2c2c))
        .bg(c(0x0e0e0e))
        .pl(px(41.))
        .pr(px(if searching { 43. } else { 13. }))
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(n.search.clone()))
        .child(glyph("search", 19., c(0x8a8a8a)).absolute().left(px(12.)).top(px(11.5)))
        .when(searching, |d| {
            d.child(
                div()
                    .id("nx-msearch-clear")
                    .absolute()
                    .right(px(9.))
                    .top(px(9.))
                    .size(px(24.))
                    .cursor_pointer()
                    .on_click(move |_, w, cx| clear(Act::ClearSearch, w, cx))
                    .child(svg().path("ui/search-clear.svg").size_full().text_color(c(0x8a8a8a))),
            )
        });
    div().flex_shrink_0().flex().flex_col().child(search).child(strip).into_any_element()
}

/// The details page's Permissions section: what the app may use, switchable any time.
fn permissions(n: &Nexus, app: &MarketplaceApp, on: &OnAct) -> gpui::Div {
    let hint = |t: String| div().text_size(px(13.)).line_height(px(18.85)).text_color(c(MUTE)).child(t);
    let row = || div().flex().items_center().gap(px(12.)).min_h(px(52.)).px(px(16.)).py(px(10.));
    let mut list = div()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(14.))
        .bg(c(RAISE))
        .border_1()
        .border_color(c(LINE));
    let mut any = false;
    match n.perms.as_ref().filter(|p| p.0 == app.id).map(|p| &p.1) {
        None => list = list.child(row().child(hint(t::store_permissions_loading().into()))),
        Some(Err(e)) => list = list.child(row().child(hint(e.clone()))),
        Some(Ok(items)) => {
            any = !items.is_empty();
            for (i, (id, label, sub, granted)) in items.iter().enumerate() {
                let (pid, on_now) = (id.clone(), *granted);
                let on = on.clone();
                list = list.child(
                    row()
                        .when(i > 0, |d| d.border_t_1().border_color(c(LINE_2)))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .child(div().truncate().text_size(px(15.)).line_height(px(19.)).text_color(c(0xffffff)).child(label.clone()))
                                .child(div().text_size(px(12.)).line_height(px(16.)).text_color(c(MUTE)).child(sub.clone())),
                        )
                        .child(crate::settings::toggle(
                            SharedString::from(format!("nx-perm-{id}")),
                            *granted,
                            false,
                            move |_, w, cx| on(Act::Perm(pid.clone(), !on_now), w, cx),
                        )),
                );
            }
        }
    }
    div()
        .mt(px(32.))
        .flex()
        .flex_col()
        .child(h3(t::store_permissions()).mb(px(10.)))
        .child(hint(t::store_permissions_hint(app.name.as_str()).into()).mt(px(-4.)).mb(px(12.)))
        .child(list)
        .when(any, |d| {
            d.child(
                div()
                    .id("nx-perm-reset")
                    .mt(px(12.))
                    .self_start()
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c(DANGER))
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.75))
                    .on_click(click(on, || Act::ResetPerms))
                    .child(t::store_permissions_reset()),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::is_genre;

    #[test]
    fn controls_modes_and_dimensions_are_not_genres() {
        for t in ["keyboard", "mouse", "mobile", "touch-only", "controller", "gamepad", "multiplayer", "pvp", "2d", "3d"] {
            assert!(!is_genre(t), "{t}");
        }
        for t in ["casual", "puzzle", "arcade", "shooter", "tower defence", "audio"] {
            assert!(is_genre(t), "{t}");
        }
    }
}
