//! The widescreen shell: window chrome, rail, chat list and the open chat. Every size and
//! offset is the Tauri layout's own (measured from `reference/` renders); the comment on a
//! block names the CSS selector it reproduces.

use crate::kit::Tipped as _;
use crate::lang::LangFonts as _;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use gpui::AnimationExt;
use gpui::{AnyElement, Context, Entity, Focusable, FontWeight, IntoElement, ListAlignment, ListState, MouseButton, ParentElement, Render, SharedString, Styled, Window, WindowControlArea, div, linear_color_stop, linear_gradient, list, prelude::*, px, svg};
use crate::pic::img;
use vector_core::chat::SerializableChat;
use vector_core::types::Message;

use futures::StreamExt;
use futures::channel::mpsc::UnboundedReceiver;
use serde_json::Value;
use vector_core::profile::SlimProfile;

use crate::backend::{self, UiEvent, account, messaging, sync};
use crate::composer::{CancelInput, SendText, TextInput};
use crate::data::{self, Row, Store};
use crate::inline::Target;
use crate::kit;
use crate::login::{LoggedIn, LoginView, ReauthClosed};
use crate::t;
use crate::theme::*;
use crate::timeline;
use chrono::TimeZone;

/// The title strip; Android has none, so what hangs under it starts at the top.
pub(crate) const CHROME_H: f32 = if cfg!(any(target_os = "android", target_family = "wasm")) { 0. } else { 32. };
pub(crate) const RAIL_W: f32 = 201.;
/// The collapsed rail, its border included.
pub(crate) const RAIL_SLIM_W: f32 = 73.;
/// Narrower than this, the rail can't afford its labels.
const RAIL_AUTO_COLLAPSE_W: f32 = 1080.;
/// How long opening a page may wait for what it shows from disk: its first frame shows whole.
const OPEN_HOLD: std::time::Duration = std::time::Duration::from_millis(100);
/// Backend events redraw only what they changed; `VECTOR_QUIET_EVENTS=0` redraws the window for each.
static QUIET_REFRESH: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("VECTOR_QUIET_EVENTS").as_deref() != Ok("0"));
/// The longest the login screen waits for the account's first read before fading out.
const BOOT_WAIT: std::time::Duration = std::time::Duration::from_millis(1500);
/// The list pane's default width, its border included.
const LIST_W_DEFAULT: f32 = 240.;
static LIST_W_BITS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new((LIST_W_DEFAULT - 1.).to_bits());
/// The list pane's live width less its border, as the last frame laid it out.
pub(crate) fn list_w() -> f32 {
    f32::from_bits(LIST_W_BITS.load(std::sync::atomic::Ordering::Relaxed))
}
/// `wsClampListWidth`: a width restored from a bigger monitor can't crush the conversation.
fn clamp_list_w(want: f32, vw: f32, rail: f32) -> f32 {
    want.min(300.).min((vw - rail - 380.).max(200.)).max(200.).round()
}
const ROW_PITCH: f32 = 54.;
/// The file a paste too long for one message travels as, and the one for typed words.
const PASTED_TEXT: &str = "pasted_text.txt";
const TYPED_TEXT: &str = "message.txt";

type Shared = Rc<RefCell<Store>>;

#[derive(Default)]
struct Fades {
    status: kit::Linger<Entity<TextInput>>,
    qr: kit::Linger<(std::sync::Arc<gpui::RenderImage>, gpui::FocusHandle)>,
    ccm: kit::Linger<crate::createchannel::CreateChannel>,
    poll: kit::Linger<crate::pollcompose::PollCompose>,
    moderation: kit::Linger<crate::moderation::Moderation>,
    comm_settings: kit::Linger<crate::commsettings::CommSettings>,
    invite_details: kit::Linger<String>,
    popup: kit::Linger<()>,
    pins: kit::Linger<SharedString>,
}

enum Screen {
    /// Finding the account on disk, since then.
    Booting(web_time::Instant),
    Login(Entity<LoginView>),
    Main,
}

/// `.unread-jump-pill`: the first unread sits above the opened page; a tap pages back to it.
struct UnreadJump {
    chat: SharedString,
    /// The message the unread run starts after (`last_read`), or at (`unread_from`).
    anchor: String,
    count: usize,
    /// While paging back: what it's doing. Then a tap does nothing.
    status: Option<String>,
    /// The walk stopped at its budget; a tap carries on from where it left off.
    paused: bool,
}

pub struct VectorApp {
    unread_jump: Option<UnreadJump>,
    screen: Screen,
    pub(crate) panes: crate::pane::Panes,
    /// This build is older than the account's database: (this build, the one it needs).
    downgrade: Option<(String, String)>,
    /// Re-pairing the remote signer from Settings: the signer form over everything.
    reauth: Option<Entity<LoginView>>,
    /// The transport's view, as the backend last reported it.
    net_view: Option<Value>,
    net_seq: Option<u64>,
    /// I2P's settings, where this build has I2P.
    net_config: Option<Value>,
    /// I2P-Only with none of the account's relays inside I2P.
    net_stranded: bool,
    net_polling: bool,
    /// A new I2P address was asked for: its toast waits until it is in use.
    net_renewed: Option<web_time::Instant>,
    /// The Tor or I2P explainer, while open.
    net_info: Option<&'static str>,
    /// Backed by a live account (else fixtures, for parity renders).
    live: bool,
    autolock: crate::autolock::Config,
    /// Since the window went out of sight, while it is.
    hidden_at: Option<web_time::Instant>,
    /// The last input before the window lost focus, which focusing it again counts as input.
    away_input: Option<web_time::Instant>,
    /// Wakes the auto-lock clock after a change; dropped with the session it watches.
    autolock_poke: Option<futures::channel::mpsc::UnboundedSender<()>>,
    locking: bool,
    store: Shared,
    open: Option<SharedString>,
    /// The chat whose media was last in view: leaving it, however, floats what plays.
    media_chat: Option<SharedString>,
    timeline: ListState,
    /// The open chat's rows, rebuilt when it changes rather than per frame.
    rows: Rc<Vec<Row>>,
    /// Per row: what it shows, by message id rather than index.
    row_keys: Vec<u64>,
    /// The open chat's message positions by id, built with `rows`.
    msg_index: Rc<HashMap<String, usize>>,
    read_anchor: Option<data::Unread>,
    input: Entity<TextInput>,
    /// The message the keyboard is on in the timeline, once it has moved.
    msg_cursor: Option<String>,
    timeline_focus: gpui::FocusHandle,
    timeline_focused: bool,
    /// The cursor ring shows only once the keyboard drives the timeline (`:focus-visible`).
    timeline_ring: bool,
    syncing: bool,
    /// Spoilers revealed, by message.
    revealed: Rc<RefCell<HashMap<String, HashSet<u32>>>>,
    /// Reads Timeouts again as the soonest one ends.
    timeout_expiry: Option<gpui::Task<()>>,
    /// A pending read of who can't react in the open channel.
    react_recheck: Option<gpui::Task<()>>,
    /// Set by an event handler that notified just the panes its change shows in.
    scoped: bool,
    /// With the census on: the backend events that redrew the whole window, by name.
    full_redraw_events: std::collections::HashMap<String, u32>,
    /// Fetches the open profile again every 30 s while the window has focus.
    profile_poll: Option<gpui::Task<()>>,
    started: web_time::Instant,
    /// What the composer is doing beyond a fresh message.
    mode: Mode,
    /// The row carrying the hover toolbar.
    hovered: Option<String>,
    /// The row mid swipe-to-reply.
    reply_swipe: Option<timeline::ReplySwipe>,
    /// The message whose reaction menu is open.
    picker: Option<String>,
    popup: Option<(kit::Popup, PopupAct)>,
    /// Test builds: Settings' Performance benchmark and its report.
    perf: perf_ops::Perf,
    rekey: Option<crate::rekey::Rekey>,
    fail_reasons: Rc<RefCell<HashMap<String, String>>>,
    /// What the hover toolbar's delete offers, by message (`_dmsgDeleteMeta`).
    delete_meta: Rc<RefCell<HashMap<String, backend::actions::DeleteOptions>>>,
    media: Rc<RefCell<crate::media::Media>>,
    emoji_picker: Entity<crate::picker::EmojiPicker>,
    /// The emoji picker is showing (for `picker`'s message, else the composer).
    picker_open: bool,
    /// The picker serves the status dialog's field.
    picker_status: bool,
    picker_closed: web_time::Instant,
    /// The composer's picker: when it last opened, and since when it has been sliding away.
    picker_in: web_time::Instant,
    picker_out: Option<web_time::Instant>,
    /// Bumped by each hover, so a stale leave doesn't hide the toolbar.
    hover_gen: u64,
    /// How many of the hovered message's hitboxes (row, toolbar) hold the pointer.
    hover_in: u8,
    viewer: Option<Entity<crate::viewer::Viewer>>,
    model_viewer: Option<(Entity<crate::model3d::viewer::ModelViewer>, String, String)>,
    /// A clip fills the window: whether this app put the window into fullscreen for it.
    video_window_full: Option<bool>,
    /// The attachment panel is open, and since when (its items fade in from then).
    attach: Option<web_time::Instant>,
    attach_dismissed: Option<web_time::Instant>,
    /// Whether the panel was open when last drawn, and when the plus last turned. The turn runs
    /// from this clock, not element state, so a layout switch doesn't replay it.
    attach_turn: std::cell::Cell<(bool, Option<web_time::Instant>)>,
    /// The attachment panel's Mini Apps view, while it shows.
    mini: Option<miniapps_ops::MiniPanel>,
    nexus: Option<crate::nexus::Nexus>,
    /// The Nexus as it fades out after closing (`.nx.closing`).
    nexus_leaving: Option<(Box<crate::nexus::Nexus>, web_time::Instant)>,
    launch: Option<miniapps_ops::Launch>,
    perm_prompt: Option<nexus_ops::PermPrompt>,
    publish: Option<publish_ops::PublishForm>,
    file_preview: Option<Entity<crate::filepreview::FilePreview>>,
    /// The avatar cropper, and the picked file it cuts.
    cropper: Option<(Entity<crate::cropper::Cropper>, std::path::PathBuf)>,
    /// The pack creator's square crop, and where its answer goes.
    pack_details: Option<crate::packdetails::Details>,
    /// A link that arrived before an account was open.
    pending_link: Option<vector_core::deep_link::DeepLinkAction>,
    /// The unread count last put on the app's icon.
    badge: u32,
    /// The composer's `/` command picker, and each chat's bot commands.
    commands: crate::commands::Picker,
    cmd_snaps: HashMap<String, crate::commands::Snapshot>,
    cmd_loading: HashSet<String>,
    /// A bot command's argument pills, in place of the draft.
    cmd_form: Option<Entity<crate::cmdform::CommandForm>>,
    /// The composer's `:shortcode` suggestions.
    shortcode: Option<crate::shortcodes::Popup>,
    /// `:)` and friends suggest their emoji.
    emoticons: bool,
    /// The composer's `@` or `#` suggestions.
    mention: Option<crate::mentions::Popup>,
    /// The `@time` picker.
    time_pick: Option<crate::texttime::Picker>,
    /// The `@time` an Escape closed, until the draft moves past it.
    time_dismissed: Option<usize>,
    /// A time phrase the draft ends with, offered as a time code.
    time_chip: Option<crate::texttime::Chip>,
    /// Suggestions passed on for this draft.
    chip_passed: HashSet<String>,
    time_suggestions: bool,
    /// The composer box as last painted, to put the chip under its phrase.
    composer_box: Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    /// The chat header's ⋯ as last painted, which its menus hang from.
    chat_menu_btn: Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    new_btn: Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    signer_offline_told: bool,
    call_mic_told: Option<String>,
    /// A call answered from its notification, taken up when it rings here, for a while.
    answer_pending: Option<(String, web_time::Instant)>,
    jump_miss: Option<(String, SharedString)>,
    /// The window is narrower than widescreen: the slim layout.
    is_slim: bool,
    /// The timeline's last laid-out width per layout (slim, the members panel): a chat's new
    /// list has no viewport on its first frame.
    timeline_w: RefCell<HashMap<(bool, Option<bool>), f32>>,
    /// When a playing clip's next frame redraw is set for.
    clip_wake_at: std::cell::Cell<Option<web_time::Instant>>,
    /// The window's width as of this frame, for helpers that don't take a `Window`.
    vw: f32,
    vh: f32,
    /// The window less the chat pane, per layout: a chat opening keys its wallpaper to its own
    /// pane's size on its first frame, before that pane is laid out.
    chat_margins: Rc<RefCell<HashMap<(bool, bool), (f32, f32)>>>,
    slim: slim_ops::Slim,
    send_btn: Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    /// A press on Send, by number, while it is held; a long one opened the timer instead.
    send_held: Option<u64>,
    send_long: bool,
    /// The open chat's Self-Destruct Timer, in seconds.
    self_destruct: Option<u64>,
    wallpaper: crate::wallpaper::Wallpaper,
    /// `showProcessingOverlay`: a blocking card while this runs.
    processing: Option<SharedString>,
    /// The chat pane as last painted, which the wallpaper covers.
    chat_box: Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    /// The chat pane's messages area as last laid out: the composer grows only into its spare room.
    msgs_box: Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    /// Display → Background Wallpaper.
    chat_bg: bool,
    popout: crate::popout::Popout,
    rec: crate::recorder::Recorder,
    /// Who a `@` can name in the open chat, gathered once per open panel.
    mention_pool: Option<Rc<Vec<crate::mentions::Item>>>,
    /// The draft's picked mentions: the name shown, and what it sends as.
    tracked: Vec<(String, String)>,
    /// What the composer held when an edit began: it comes back when the edit ends.
    edit_held: Option<(String, Mode)>,
    /// Holds focus when no field does, so the app-wide keys still arrive.
    root_focus: gpui::FocusHandle,
    /// `wsLastDm`: where the Messages button lands.
    last_dm: Option<String>,
    /// Each chat's composer as it was left, until it is opened again. Runtime only.
    drafts: HashMap<String, Draft>,
    /// Files waiting in the composer for the next message, and the next tile's id.
    staged: Vec<crate::staged::Staged>,
    /// The composer tiles' turning 3D models, kept apart from the chat's.
    tray_models: Rc<RefCell<crate::model3d::stage::Models>>,
    staged_seq: u64,
    /// The chat the composer's text and reply belong to, which a close leaving no chat open
    /// keeps until another opens.
    draft_owner: Option<SharedString>,
    /// Another app's share, for the next chat opened.
    shared: Option<crate::share::Shared>,
    /// The draft has text: Send stands where the mic does.
    send_shown: bool,
    /// When typing last flipped the two: the swap runs from this clock, not element state.
    send_flipped: Option<web_time::Instant>,
    /// The message a jump landed on, and when the flash was first painted: it runs from its
    /// first frame, however late loading and layout make that.
    jumped: Option<(String, web_time::Instant, Rc<std::cell::Cell<Option<web_time::Instant>>>)>,
    /// Someone else's message landing at the bottom of the open chat, sliding in (`.new-anim`).
    arrived: Option<(String, web_time::Instant)>,
    /// Older history is on its way.
    paging: bool,
    /// A jump asked for while the chat's first page loads.
    opening: Option<Option<String>>,
    /// Chats whose first message is loaded.
    history_done: HashSet<String>,
    /// A Community channel's history past the database: all fetched, or the last ask failed.
    history_net: HashMap<String, bool>,
    history_net_busy: HashSet<String>,
    /// A batch of on-screen people is on its way to the profile queue.
    profile_flush: bool,
    /// The newest message a catch-up read was last sent for, so it is sent once.
    read_sent: Option<String>,
    pack_crop: Option<(
        Entity<crate::cropper::Cropper>,
        futures::channel::oneshot::Sender<Option<vector_core::image_crop::CropRect>>,
    )>,
    /// The expanded profile, shown in place of the chat.
    profile: Option<crate::profile::Screen>,
    toast: Option<(SharedString, web_time::Instant)>,
    /// The Status dialog's field, while it is open.
    status: Option<Entity<TextInput>>,
    /// The QR overlay's code, and what holds focus while it shows.
    qr: Option<(std::sync::Arc<gpui::RenderImage>, gpui::FocusHandle)>,
    /// Closed modals still fading out.
    fades: Fades,
    /// The unlocked login screen, fading out before the app shows (`.fadeout-anim`, 0.5 s).
    login_out: Option<(Entity<LoginView>, web_time::Instant)>,
    /// A frame callback is set to step the speaking glows.
    glows_armed: std::cell::Cell<bool>,
    /// A recount of unread is running, and whether another was asked for meanwhile.
    unread_running: bool,
    unread_again: bool,
    /// A frame callback or its timer is set to step the streaming animations.
    streams_armed: std::cell::Cell<bool>,
    /// The same for the chat's 3D models.
    models_armed: std::cell::Cell<bool>,
    /// The account's chats and Communities are in the store: the login's fade may begin.
    booted: bool,
    login_at: web_time::Instant,
    /// When the app first showed after login: the chat list rises in (`.intro-anim`), the rail fades in.
    intro: Option<web_time::Instant>,
    /// Wide panes that fade in as they appear: the chat (`.fadein-anim`), a profile (`.fadein-subtle-anim`).
    chat_in: kit::Reveal,
    profile_in: kit::Reveal,
    switcher: Option<crate::switcher::Switcher>,
    /// The switcher rises from the rail's account chip (Main Menu off).
    switcher_up: bool,
    badge_card: Option<crate::badgecard::Card>,
    new_chat: Option<crate::newchat::NewChat>,
    search: Option<crate::search::Search>,
    create_community: Option<crate::createcommunity::CreateCommunity>,
    invite: Option<crate::invite::Invite>,
    comm_settings: Option<crate::commsettings::CommSettings>,
    /// The cropper over a Community's art, and the pick it is cutting.
    /// The slim overview's icon on its way: the community, and the upload's percent once begun.
    overview_icon: Option<(String, Option<u8>)>,
    comm_crop: Option<(
        Entity<crate::cropper::Cropper>,
        art_ops::Art,
        crate::commsettings::Pick,
    )>,
    moderation: Option<crate::moderation::Moderation>,
    /// Each community's last raid check: `(detected, suspects)`.
    raid: HashMap<String, (bool, usize)>,
    /// The expanded Nostr post, and a reference it waits on.
    embed_modal: Option<crate::embeds::Modal>,
    embed_wanted: Option<(String, Option<String>)>,
    /// The pending invite whose details show.
    invite_details: Option<String>,
    /// Fires at the soonest pending invite's end.
    invite_expiry: Option<gpui::Task<()>>,
    /// Invite links looked up, by invite key.
    invite_previews: HashMap<String, crate::newchat::Preview>,
    /// The open chat as last scanned for invite links: its id, length and newest message.
    invite_scan: Option<(String, usize, String)>,
    /// Add Profile is showing the login screen over this account: the account Back returns to,
    /// and whether the old session was already torn down for the new one.
    adding: Option<(String, bool)>,
    /// The list shows Requests rather than Messages; `tab_slid` once a pick moved the bar.
    requests_tab: bool,
    tab_slid: bool,
    chatlist: ListState,
    chatlist_keys: RefCell<Vec<(u8, String)>>,
    /// Rail folders open on this device.
    rail_open: HashSet<String>,
    /// The user's choice to collapse the rail; a narrow window collapses it regardless.
    rail_pref: bool,
    list_pref: f32,
    list_drag: Rc<Cell<Option<(f32, f32)>>>,
    archive: chatlist_ops::Fold,
    /// The request senders last asked about for shared Communities.
    mutuals_asked: Vec<String>,
    /// Viktor, while the Messages list is empty.
    viktor: Option<Entity<crate::viktor::Viktor>>,
    settings: Option<crate::settings::Settings>,
    security: Entity<crate::security::SecurityFlow>,
    /// The release check, and where its find is installed from.
    updates: crate::settings::Updates,
    update_url: Option<String>,
    /// This build's bundle in the release found, when it can replace itself.
    update_asset: Option<backend::install::Asset>,
    /// The verified bundle, waiting on Restart Now.
    update_bundle: Option<std::path::PathBuf>,
    /// A volume change waits on its throttle.
    audio_save_pending: bool,
    call: crate::call::Call,
    video: crate::callvideo::Video,
    screen_pick: Option<crate::screenpick::Picker>,
    call_seen: crate::call::Seen,
    voice_seen: crate::voice::Seen,
    /// Members' pictures the worker decodes, by key (hex) and track.
    voice_wanted: std::collections::HashSet<(String, usize)>,
    /// The processing switches the call panel shows, read when a call first appears.
    call_audio: Option<vector_core::calls::settings::AudioSettings>,
    call_ticking: bool,
    /// The open Community, whose channels replace the chat list.
    community: Option<crate::community::View>,
    create_channel: Option<crate::createchannel::CreateChannel>,
    poll_compose: Option<crate::pollcompose::PollCompose>,
    /// Answers picked on a poll card before its Vote is pressed, by poll.
    poll_picks: HashMap<String, u32>,
    /// Polls whose vote is on its way.
    poll_voting: HashSet<String>,
    translations: Rc<RefCell<crate::translation::Translations>>,
    /// A model download under way, which the translation cards wait on.
    translate_fetching: bool,
    /// Settings' translation downloads, kept while Settings is closed.
    translate_view: crate::settings::TranslateView,
    /// The open chat's rows changed: Auto Translate looks for new messages on the next render.
    translate_auto_due: bool,
    translate_ticking: bool,
    channel_editor: Option<crate::chaneditor::ChannelEditor>,
    /// The menus a submenu was opened from, for its row back.
    menu_trail: Vec<(Vec<kit::MenuItem>, Vec<MenuAct>)>,
    scanner: Option<qrscan_ops::Scanner>,
    /// Scanner frames off screen, for the atlas to let go of.
    retired_frames: Vec<Arc<gpui::RenderImage>>,
    draw_hooked: bool,
    /// `shape()` when the root last rendered.
    drawn_shape: (u64, u64),
    start: Option<crate::startmenu::StartMenu>,
    /// The context menu open: where, its rows, and what each does.
    menu: Option<(gpui::Point<gpui::Pixels>, Vec<kit::MenuItem>, Vec<MenuAct>)>,
    /// The open menu's keyboard: it holds focus while open, then hands it back.
    menu_keys: Option<MenuKeys>,
    /// The menu slider being dragged.
    menu_sliding: Rc<Cell<Option<usize>>>,
    voice: crate::voice::Voice,
    voice_ticking: bool,
    mini_profile: Option<crate::miniprofile::Mini>,
    pins: crate::pins::Pins,
    edit_history: Option<crate::edithistory::EditHistory>,
    reaction_tip: Option<crate::reactpop::Pop>,
    reaction_details: Option<crate::reactpop::Pop>,
    rx_hover: Option<(String, String)>,
    rx_gen: u64,
    rx_long: bool,
    bar: crate::scrollbar::Bar,
    /// A seek's run and its newest message, while a gap lies between it and the held tail.
    gap: Option<(String, String)>,
    paging_newer: bool,
    /// Messages that arrived below a reader scrolled up.
    unread_below: u32,
    return_shown: bool,
    /// The typing strip's shadow: none while pinned, full a few pixels up the history.
    typing_fade: f32,
    /// When this client last told the open chat it was typing, and the draft's length then.
    typing_sent: Option<(String, web_time::Instant)>,
    draft_len: usize,
    secret_guard: Option<crate::secretguard::Guard>,
    /// The next send has been through the secret guard.
    secret_pass: bool,
    anchors: kit::Anchors,
    /// The role a member's change is under way for.
    role_busy: Option<String>,
}

struct Draft {
    text: String,
    mode: Mode,
    held: Option<(String, Mode)>,
    tracked: Vec<(String, String)>,
    staged: Vec<crate::staged::Staged>,
}

#[derive(Clone, PartialEq)]
enum Mode {
    Normal,
    Reply {
        id: String,
        name: String,
        snippet: String,
        /// The parent's custom emoji: shortcode, then picture URL.
        tags: Vec<(String, String)>,
    },
    Edit {
        id: String,
    },
}

/// What a popup's confirm does.
#[derive(Clone)]
/// What a context menu row does.
enum MenuAct {
    FoldRail,
    SearchHere,
    AutoTranslate(String),
    /// The Messages door's catch-up: every unread DM.
    ReadAllDms,
    AddFriend,
    Bookmark,
    AppStore,
    StartDetails(String),
    StartCopyLink(String),
    NewMessage,
    NewCommunity,
    BannerHidden(String, bool),
    StartFolder(String),
    StartRename(String),
    StartUngroup(String),
    StartMoveOut(String),
    StartUnpin(String),
    StartTogglePin(String),
    Device(&'static str, Option<String>, backend::mic::DevicePrefs),
    /// Rows that act on nothing: dividers and headers.
    Nothing,
    /// Drill into a submenu, behind a row back.
    Sub(SharedString, Vec<kit::MenuItem>, Vec<MenuAct>),
    Back,
    CommunityRead(String),
    CreateChannel {
        community: String,
        category: Option<String>,
    },
    DuplicateChannel {
        community: String,
        channel: String,
    },
    CreateCategory(String),
    InvitePeople(String),
    CommunitySettings(String),
    CommunityNickname(String),
    Moderation(String),
    LeaveCommunity {
        id: String,
        name: String,
        owner: bool,
    },
    Copy(String),
    CopyLink(String),
    NotifyLevel(String, Option<&'static str>),
    NotifyMute(String, i64),
    SuppressEveryone(String, bool),
    ChannelRead(String),
    ChatRead(String),
    ChatUnread(String),
    ChatPin(String, bool),
    ChatArchive(String, bool),
    ChatBlock(String),
    PackShare(String),
    PackEdit(String),
    PackRemove(String),
    CreatorRename(usize),
    CreatorDelete(usize),
    /// The chat's ⋯: open its Self-Destruct Timer picker, or set the timer.
    SelfDestruct(String),
    SetSelfDestruct(String, Option<u64>),
    ChangeWallpaper(String),
    RemoveWallpaper(String),
    EditChannel {
        community: String,
        channel: String,
        category: bool,
    },
    DeleteChannel {
        community: String,
        channel: String,
        category: bool,
    },
    /// The id, and the toast once it is copied.
    CopyId(String, SharedString),
    NexusLink(String),
    /// A rail folder's communities read at once.
    RailRead(Vec<String>),
    RailRename(String),
    RailHue(String, Option<u16>),
    RailUngroup(String),
    VoiceVolume(String, f32),
    /// A voice member's volume slider: its moves land in `on_menu_slide`.
    VoiceSlide(String),
    VoiceModerate {
        community: String,
        channel: String,
        npub: String,
        action: &'static str,
        to: Option<String>,
    },
    ViewProfile(String),
    MemberNickname(String, String),
    /// View Profile atop a member's menu: (npub, community, anchor key).
    MemberMini(String, String, SharedString),
    MemberTimeout(String, String, u64),
    /// Kick, or (true) ban, once confirmed.
    MemberRemove(String, String, bool),
    /// A message's menu row.
    Msg(String, msgmenu_ops::MsgAct),
    /// Give (`on`) or take a role; the menu stays open and repaints.
    MemberRole {
        community: String,
        npub: String,
        role: String,
        on: bool,
    },
}

enum PopupAct {
    /// The browser's notification prompt, which only a tap may open.
    #[cfg(target_family = "wasm")]
    WebNotifications,
    OpenMicSettings,
    MoveRelays { id: String, relays: Vec<String> },
    /// A moderator's hide of someone else's message, once confirmed.
    Hide(String),
    RemoveMember {
        community: String,
        npub: String,
        ban: bool,
    },
    RailRename(String),
    NexusUninstall(String),
    Notice,
    /// The offer of Run in Background after sign-in.
    #[cfg(target_os = "android")]
    Background,
    /// The offer of Notify When Closed after sign-in.
    #[cfg(any(target_os = "android", target_family = "wasm"))]
    Push,
    OpenWeb(String),
    DeleteChannel {
        community: String,
        channel: String,
        category: bool,
    },
    RemoveWallpaper(String),
    DeleteModel(&'static str),
    ModRevoke,
    ModRotate,
    ModBanRotate,
    RenameFolder {
        id: String,
    },
    Delete {
        id: String,
        failed: bool,
    },
    Block {
        npub: String,
    },
    /// Block from a request's bar, which also closes the chat.
    BlockRequest {
        npub: String,
    },
    Nickname {
        npub: String,
    },
    RemoveAccount {
        npub: String,
    },
    Unblock {
        npub: String,
    },
    Logout,
    ClearStorage,
    RemoveMiniApp {
        name: String,
        pivx: bool,
    },
    /// A multiplayer Mini App launch waiting on consent to connect outside the network.
    RealtimeThen(Box<dyn FnOnce(&mut VectorApp, &mut Context<VectorApp>)>),
    JoinInvite {
        key: String,
        name: String,
    },
    LeaveCommunity {
        id: String,
        name: String,
        owner: bool,
    },
    /// The first link anywhere makes the Community public: then ask for its label.
    InvitePublic,
    InviteLabel,
    /// Revoking the last link anywhere makes it private again.
    InvitePrivate {
        token: String,
    },
    DeleteRole(String),
    CommunityNickname {
        community: String,
        npub: String,
    },
    ActivateRoles,
    AddServer,
    DisableRelay {
        url: String,
    },
    RemoveRelay {
        url: String,
    },
    RemoveServer {
        url: String,
    },
    /// Delete one slice of the storage chart: its category and the extensions it counted.
    DeleteSlice {
        category: &'static str,
        exts: Vec<String>,
    },
    /// Turn Keep Files off, deleting what it kept.
    StopKeeping,
    KeepPlain,
    /// Agree to connect outside the chosen network, then go on with the call.
    Realtime(CallGo),
    /// Switch networks though the router check failed.
    NetUse(String),
    /// Keep (yes) or end (no) the Mini App session across a switch.
    NetKeepRealtime(String),
    NetI2pOnly,
    NetOpRemove(usize),
    NetOpReset,
}

/// A call step that waits on consent to connect outside the network.
#[derive(Clone)]
enum CallGo {
    Start(String),
    Accept,
}

#[path = "ui_art.rs"]
mod art_ops;
#[path = "ui_slim.rs"]
mod slim_ops;
#[path = "ui_chaneditor.rs"]
mod chaneditor_ops;
#[path = "ui_commands.rs"]
mod commands_ops;
#[path = "ui_moderation.rs"]
mod moderation_ops;
#[path = "ui_popout.rs"]
mod popout_ops;
#[path = "ui_miniapps.rs"]
mod miniapps_ops;
#[path = "ui_nexus.rs"]
mod nexus_ops;
#[path = "ui_publish.rs"]
mod publish_ops;
#[path = "ui_oldwallet.rs"]
mod oldwallet_ops;
#[path = "ui_chatlist.rs"]
mod chatlist_ops;
#[path = "ui_qrscan.rs"]
mod qrscan_ops;
#[path = "ui_rail.rs"]
mod rail_ops;
#[path = "ui_voice.rs"]
mod voice_ops;
#[path = "ui_miniprofile.rs"]
mod miniprofile_ops;
#[path = "ui_members.rs"]
mod members_ops;
#[path = "ui_scrollbar.rs"]
mod ui_scrollbar;
#[path = "ui_routing.rs"]
mod ui_routing;
#[path = "ui_pins.rs"]
mod pins_ops;
#[path = "ui_perf.rs"]
mod perf_ops;
#[path = "ui_search.rs"]
mod search_ops;
#[path = "ui_msgmenu.rs"]
mod msgmenu_ops;
#[path = "ui_translate.rs"]
mod translate_ops;
#[path = "ui_timeouts.rs"]
mod timeouts_ops;
#[path = "ui_secretguard.rs"]
mod secretguard_ops;
#[path = "ui_autolock.rs"]
mod autolock_ops;

impl VectorApp {
    fn base(store: Store, live: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // No bundled font draws the kaomoji (the picker's tab label among them); the system's
        // first search for fonts that do cost ~20 ms inside the picker's first frame. The web has
        // no system fonts to search, and a worker holding the text system traps the page's thread.
        #[cfg(not(target_family = "wasm"))]
        let (text, ex) = (cx.text_system().clone(), cx.background_executor().clone());
        #[cfg(not(target_family = "wasm"))]
        ex.clone()
            .spawn(async move {
                ex.timer(std::time::Duration::from_secs(2)).await;
                #[cfg(target_os = "macos")]
                crate::vt::prewarm();
                // Each font (weight included) searches for itself: warm the ones the picker uses.
                let mut font = gpui::font(INTER);
                font.fallbacks = crate::lang::fallbacks();
                let mut tab = font.clone();
                tab.weight = gpui::FontWeight::SEMIBOLD;
                let at = web_time::Instant::now();
                text.prewarm_text("(◕‿◕)", &tab, px(12.)); // i18n-exempt: glyphs, never shown
                let label = at.elapsed();
                for run in crate::emoji::kaomoji_glyphs() {
                    text.prewarm_text(&run, &font, px(16.));
                }
                log::debug!("kaomoji fonts warmed: label {label:?}, all {:?}", at.elapsed());
            })
            .detach();
        let store: Shared = Rc::new(RefCell::new(store));
        let input = cx.new(|cx| {
            let mut t = TextInput::new(t::composer_placeholder(), cx)
                .multiline(px(126.))
                .held()
                .twemoji()
                .decorated()
                .spellchecked()
                .long_paste_as_file();
            let names = Rc::downgrade(&store);
            t.set_npub_labels(Rc::new(move |npub: &str| {
                names
                    .upgrade()
                    .and_then(|s| s.try_borrow().ok().map(|s| s.name(npub)))
                    .unwrap_or_else(|| crate::commsettings::short_npub(npub))
            }));
            t
        });
        {
            // Nobody here watches theirs while we're out of sight: the peer may stop spending upload.
            let app = cx.entity().downgrade();
            window
                .observe_window_visibility(move |vis, _, cx| {
                    app.update(cx, |app, _| {
                        if app.video.link_open() {
                            let hidden = !vis.is_visible();
                            drop(backend::run(async move { vector_core::calls::session::set_video_pause(hidden).await }));
                        }
                    })
                    .ok();
                })
                .detach();
        }
        cx.subscribe(&input, |app, _, SendText(text), cx| {
            app.send(text.clone(), cx)
        })
        .detach();
        cx.subscribe_in(
            &input,
            window,
            |app, _, pasted: &crate::composer::Pasted, window, cx| app.on_paste(pasted, window, cx),
        )
        .detach();
        cx.subscribe(&input, |app, _, _: &CancelInput, cx| app.cancel_mode(cx))
            .detach();
        cx.subscribe_in(&input, window, |app, _, _: &crate::composer::InputChanged, window, cx| {
            if !app.complete_text_symbol(window, cx) {
                app.update_shortcode(cx);
                app.typed(cx);
            }
        })
        .detach();
        cx.subscribe_in(
            &input,
            window,
            |app, _, nav: &crate::composer::Nav, window, cx| app.shortcode_nav(*nav, window, cx),
        )
        .detach();
        let emoji_picker = cx.new(crate::picker::EmojiPicker::new);
        cx.subscribe_in(
            &emoji_picker,
            window,
            |app, _, crate::picker::Picked(emoji, shift), window, cx| {
                app.picked(emoji.clone(), *shift, window, cx)
            },
        )
        .detach();
        cx.subscribe_in(
            &emoji_picker,
            window,
            |app, _, _: &crate::picker::Dismissed, window, cx| {
                // A crop or a menu the creator raised sits outside the panel.
                if app.pack_crop.is_none() && app.menu.is_none() {
                    app.close_picker(window, cx);
                }
            },
        )
        .detach();
        cx.subscribe_in(
            &emoji_picker,
            window,
            |app, _, crate::picker::CropFor(image, natural, answer), window, cx| {
                let Some(tx) = answer.borrow_mut().take() else {
                    return;
                };
                let (image, natural) = (image.clone(), *natural);
                let cropper = cx.new(|cx| {
                    crate::cropper::Cropper::new(
                        image,
                        natural,
                        t::crop_square_title(),
                        t::crop_square_hint(),
                        false,
                        window,
                        cx,
                    )
                });
                cx.subscribe(&cropper, |app, _, answer: &crate::cropper::Answer, cx| {
                    if let Some((_, tx)) = app.pack_crop.take() {
                        let _ = tx.send(match answer {
                            crate::cropper::Answer::Crop(r) => Some(r.clone()),
                            crate::cropper::Answer::Cancel => None,
                        });
                    }
                    cx.notify();
                })
                .detach();
                app.pack_crop = Some((cropper, tx));
                cx.notify();
            },
        )
        .detach();
        cx.subscribe_in(
            &emoji_picker,
            window,
            |app, _, crate::picker::CellMenu(idx, at), _, cx| {
                let rows = vec![
                    (
                        kit::MenuItem::new(t::packs_emoji_rename(), "edit"),
                        MenuAct::CreatorRename(*idx),
                    ),
                    (
                        kit::MenuItem::new(t::packs_emoji_delete(), "trash").danger(),
                        MenuAct::CreatorDelete(*idx),
                    ),
                ];
                app.show_menu(*at, rows, cx);
            },
        )
        .detach();
        cx.subscribe_in(
            &emoji_picker,
            window,
            |app, _, _: &crate::picker::ShowAgain, window, cx| {
                if !app.picker_open {
                    app.picker_closed =
                        web_time::Instant::now() - std::time::Duration::from_secs(1);
                    app.toggle_picker(None, window, cx);
                }
            },
        )
        .detach();
        cx.subscribe_in(
            &emoji_picker,
            window,
            |app, _, crate::picker::PickedCustom(code, url, shift), window, cx| {
                app.picked_custom(code.clone(), url.clone(), *shift, window, cx)
            },
        )
        .detach();
        cx.subscribe(
            &emoji_picker,
            |app, _, crate::picker::RemovePack(id), cx| app.remove_pack(id.clone(), cx),
        )
        .detach();
        cx.subscribe(&emoji_picker, |app, _, crate::picker::GifMenu(url, at), cx| {
            let rows = vec![(kit::MenuItem::new(t::msg_copy_link(), "share"), MenuAct::CopyLink(url.clone()))];
            app.show_menu(*at, rows, cx);
        })
        .detach();
        cx.subscribe(
            &emoji_picker,
            |app, _, crate::picker::PackMenu(id, own, theme, at), cx| {
                let mut rows = vec![(
                    kit::MenuItem::new(t::packs_share(), "share"),
                    MenuAct::PackShare(id.clone()),
                )];
                if *own {
                    rows.push((
                        kit::MenuItem::new(t::packs_edit(), "edit"),
                        MenuAct::PackEdit(id.clone()),
                    ));
                }
                if !*theme {
                    rows.push((
                        kit::MenuItem::new(t::packs_remove(), "x-user").danger(),
                        MenuAct::PackRemove(id.clone()),
                    ));
                }
                app.show_menu(*at, rows, cx);
            },
        )
        .detach();
        cx.subscribe(
            &emoji_picker,
            |app, _, crate::picker::ReorderPacks(ids), _| {
                if !app.live {
                    return;
                }
                let ids = ids.clone();
                // The order is already on screen; a failure only needs the log.
                let _ = backend::run(async move {
                    if let Err(e) = vector_core::emoji_packs::reorder_emoji_packs(ids) {
                        vector_core::log_warn!("[EmojiPacks] reorder failed: {e}");
                    }
                });
            },
        )
        .detach();
        // A GIF alone in the draft sends at once; beside text it waits for the user's Enter.
        cx.subscribe_in(
            &emoji_picker,
            window,
            |app, _, crate::picker::PickedGif(url), window, cx| {
                let was_empty = app.input.read(cx).text().trim().is_empty();
                app.input
                    .update(cx, |input, cx| input.insert_spaced(url, window, cx));
                app.close_picker(window, cx);
                if was_empty {
                    app.input.update(cx, |input, cx| input.submit(window, cx));
                }
            },
        )
        .detach();
        cx.subscribe_in(
            &emoji_picker,
            window,
            |app, _, crate::picker::PickedText(face, shift, recents), window, cx| {
                if app.live {
                    let recents = recents.clone();
                    let _ =
                        backend::run(async move { backend::actions::set_kaomoji_recents(recents) });
                }
                let field = if app.picker_status {
                    app.status.clone()
                } else {
                    None
                }
                .unwrap_or_else(|| app.input.clone());
                field.update(cx, |input, cx| input.insert_spaced(face, window, cx));
                if !*shift {
                    app.close_picker(window, cx);
                }
            },
        )
        .detach();
        let security = cx.new(|cx| crate::security::SecurityFlow::new(live, window, cx));
        cx.subscribe_in(
            &security,
            window,
            |app, _, e: &crate::security::Event, window, cx| app.on_security(e, window, cx),
        )
        .detach();
        // Ahead of key bindings, so a focused field's own Escape can't swallow it.
        {
            let app = cx.entity().downgrade();
            let main = window.window_handle();
            cx.intercept_keystrokes(move |e, window, cx| {
                let k = &e.keystroke;
                if k.key != "escape" || k.modifiers.modified() || window.window_handle() != main {
                    return;
                }
                // i18n-exempt: key context names
                if e.context_stack.iter().any(|c| c.contains("Select") || c.contains("Menu")) {
                    return;
                }
                if app.update(cx, |app, cx| app.escape_fill(cx)).unwrap_or(false) {
                    cx.stop_propagation();
                }
            })
            .detach();
        }
        if !live {
            backend::fixture_runtime();
        }
        #[cfg(any(target_os = "android", target_family = "wasm"))]
        {
            let app = cx.entity().downgrade();
            window.on_system_back(cx, move |window, cx| {
                let security = app.upgrade().map(|a| a.read(cx).security.clone());
                if security.is_some_and(|s| s.update(cx, |f, cx| f.back(cx))) {
                    return;
                }
                // A field or the message list keeps Escape for itself; Back is for layers.
                // i18n-exempt: key context names
                if window.context_stack().iter().any(|k| k.contains("TextInput") || k.contains("Timeline")) {
                    window.blur(cx);
                }
                // The layer a keyboard's Escape would close, then the step a back arrow takes.
                if window.dispatch_keystroke(gpui::Keystroke::parse("escape").expect("a key name"), cx) {
                    return;
                }
                if !app.update(cx, |app, cx| app.back_step(window, cx)).unwrap_or(false) {
                    window.minimize_window();
                }
            });
        }
        if let Some(mut rx) = crate::audio::listen() {
            cx.spawn(async move |this, cx| {
                use futures::StreamExt;
                while let Some((name, v)) = rx.next().await {
                    if this
                        .update(cx, |this, cx| this.on_audio_event(&name, v, cx))
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        }
        Self {
            screen: Screen::Main,
            panes: crate::pane::Panes::new(cx),
            downgrade: None,
            reauth: None,
            net_view: None,
            net_seq: None,
            net_config: None,
            net_stranded: false,
            net_polling: false,
            net_renewed: None,
            net_info: None,
            live,
            autolock: Default::default(),
            hidden_at: None,
            away_input: None,
            autolock_poke: None,
            locking: false,
            store,
            open: None,
            media_chat: None,
            timeline: ListState::new(0, ListAlignment::Top, px(600.)),
            rows: Rc::default(),
            row_keys: Vec::new(),
            msg_index: Rc::default(),
            read_anchor: None,
            unread_jump: None,
            input,
            msg_cursor: None,
            timeline_focus: cx.focus_handle().tab_stop(true),
            timeline_focused: false,
            timeline_ring: false,
            syncing: false,
            revealed: Rc::default(),
            timeout_expiry: None,
            react_recheck: None,
            scoped: false,
            full_redraw_events: Default::default(),
            profile_poll: None,
            started: web_time::Instant::now(),
            mode: Mode::Normal,
            hovered: None,
            reply_swipe: None,
            picker: None,
            popup: None,
            perf: Default::default(),
            rekey: None,
            fail_reasons: Rc::default(),
            delete_meta: Rc::default(),
            media: crate::media::shared(),
            pack_details: None,
            pending_link: None,
            badge: 0,
            commands: Default::default(),
            cmd_snaps: HashMap::new(),
            cmd_loading: HashSet::new(),
            cmd_form: None,
            shortcode: None,
            emoticons: true,
            mention: None,
            time_pick: None,
            time_dismissed: None,
            time_chip: None,
            chip_passed: HashSet::new(),
            time_suggestions: true,
            composer_box: Rc::default(),
            chat_menu_btn: Rc::default(),
            new_btn: Rc::default(),
            signer_offline_told: false,
            call_mic_told: None,
            answer_pending: None,
            jump_miss: None,
            is_slim: false,
            timeline_w: RefCell::default(),
            clip_wake_at: std::cell::Cell::default(),
            vw: 0.,
            vh: 0.,
            chat_margins: Rc::default(),
            slim: slim_ops::Slim::new(),
            send_btn: Rc::default(),
            send_held: None,
            send_long: false,
            self_destruct: None,
            wallpaper: Default::default(),
            processing: None,
            chat_box: Rc::default(),
            msgs_box: Rc::default(),
            chat_bg: true,
            popout: Default::default(),
            rec: Default::default(),
            mention_pool: None,
            tracked: Vec::new(),
            edit_held: None,
            last_dm: None,
            root_focus: cx.focus_handle(),
            drafts: HashMap::new(),
            staged: Vec::new(),
            tray_models: Default::default(),
            staged_seq: 0,
            draft_owner: None,
            shared: None,
            send_shown: false,
            send_flipped: None,
            jumped: None,
            arrived: None,
            paging: false,
            opening: None,
            history_done: HashSet::new(),
            history_net: HashMap::new(),
            history_net_busy: HashSet::new(),
            profile_flush: false,
            read_sent: None,
            pack_crop: None,
            emoji_picker,
            picker_open: false,
            picker_status: false,
            picker_closed: web_time::Instant::now(),
            picker_in: web_time::Instant::now(),
            picker_out: None,
            hover_gen: 0,
            hover_in: 0,
            viewer: None,
            model_viewer: None,
            video_window_full: None,
            cropper: None,
            attach: None,
            attach_dismissed: None,
            attach_turn: Default::default(),
            mini: None,
            nexus: None,
            nexus_leaving: None,
            launch: None,
            perm_prompt: None,
            publish: None,
            file_preview: None,
            profile: None,
            toast: None,
            status: None,
            qr: None,
            fades: Fades::default(),
            login_out: None,
            glows_armed: Default::default(),
            unread_running: false,
            unread_again: false,
            streams_armed: Default::default(),
            models_armed: Default::default(),
            booted: false,
            login_at: web_time::Instant::now(),
            intro: None,
            chat_in: kit::Reveal::default(),
            profile_in: kit::Reveal::default(),
            switcher: None,
            switcher_up: false,
            badge_card: None,
            new_chat: None,
            search: None,
            create_community: None,
            invite: None,
            comm_settings: None,
            comm_crop: None,
            overview_icon: None,
            moderation: None,
            raid: HashMap::new(),
            embed_modal: None,
            embed_wanted: None,
            invite_details: None,
            invite_expiry: None,
            invite_previews: HashMap::new(),
            invite_scan: None,
            adding: None,
            requests_tab: false,
            chatlist: ListState::new(0, ListAlignment::Top, px(400.)),
            chatlist_keys: RefCell::new(Vec::new()),
            rail_open: HashSet::new(),
            rail_pref: backend::device::get("ws_rail_collapsed").as_deref() == Some("true"),
            list_pref: backend::device::get("ws_list_width").and_then(|v| v.parse().ok()).unwrap_or(LIST_W_DEFAULT),
            list_drag: Rc::default(),
            archive: Default::default(),
            tab_slid: false,
            mutuals_asked: Vec::new(),
            viktor: None,
            settings: None,
            security,
            updates: crate::settings::Updates {
                beta: backend::updates::beta(),
                ..Default::default()
            },
            update_url: None,
            update_asset: None,
            update_bundle: None,
            audio_save_pending: false,
            call: crate::call::Call::at(Self::saved_pill_pos()),
            video: Default::default(),
            screen_pick: None,
            call_seen: Default::default(),
            voice_seen: Default::default(),
            voice_wanted: Default::default(),
            call_audio: None,
            call_ticking: false,
            community: None,
            create_channel: None,
            poll_compose: None,
            poll_picks: HashMap::new(),
            poll_voting: HashSet::new(),
            translations: Default::default(),
            translate_fetching: false,
            translate_view: Default::default(),
            translate_auto_due: false,
            translate_ticking: false,
            channel_editor: None,
            menu_trail: Vec::new(),
            scanner: None,
            retired_frames: Vec::new(),
            draw_hooked: false,
            drawn_shape: (0, 0),
            start: None,
            menu: None,
            menu_keys: None,
            menu_sliding: Default::default(),
            voice: Default::default(),
            voice_ticking: false,
            mini_profile: None,
            pins: Default::default(),
            edit_history: None,
            reaction_tip: None,
            reaction_details: None,
            rx_hover: None,
            rx_gen: 0,
            rx_long: false,
            bar: Default::default(),
            gap: None,
            paging_newer: false,
            unread_below: 0,
            return_shown: false,
            typing_fade: 0.,
            typing_sent: None,
            draft_len: 0,
            secret_guard: None,
            secret_pass: false,
            anchors: Default::default(),
            role_busy: None,
        }
    }

    /// A 3D model's frame landed: paint it.
    fn listen_video(&mut self, cx: &mut Context<Self>) {
        let Some((mut rx, pending)) = self.video.take_wake() else { return };
        cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while rx.next().await.is_some() {
                pending.store(false, std::sync::atomic::Ordering::Release);
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// Video, each frame: the link follows the call (or the voice Channel's), the stage's
    /// wants are told, stopped captures are told, and the newest pictures are taken.
    fn video_tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        use crate::callvideo::VideoKind;
        let key = if self.call.live() {
            self.call
                .peer_decodes
                .then(|| self.call.id.clone())
                .flatten()
        } else {
            self.voice
                .session
                .as_ref()
                .map(|s| format!("voice:{}", s.channel_id))
        };
        self.video.follow(key.as_deref());
        let kinds = [VideoKind::Camera, VideoKind::Screen];
        let voice = self.voice.session.as_ref().filter(|_| !self.call.live());
        let mine = match voice {
            Some(v) => [v.camera, v.sharing],
            None => self.call.video_mine,
        };
        for (k, kind) in kinds.into_iter().enumerate() {
            // The call stopped a picture of ours: the capture stops with it.
            if self.video.capturing(kind) && !mine[k] && !self.video.starting[k] {
                self.video.stop(kind);
            }
        }
        let lost: Vec<_> = std::mem::take(&mut self.video.pics().lost);
        for kind in lost {
            self.set_video(kind.index(), false, cx);
        }
        self.voice_watch();
        let mut p = self.video.pics();
        for old in p.retired.drain(..) {
            let _ = window.drop_image(old);
        }
        self.call_seen = crate::call::Seen {
            peer: std::array::from_fn(|k| p.peer[k].as_ref().map(|x| (x.image.clone(), x.w, x.h))),
            mine: std::array::from_fn(|k| p.mine[k].as_ref().map(|x| x.image.clone())),
            dec_fps: p.dec_fps,
            can_send: self.call.peer_decodes,
        };
        self.voice_seen = crate::voice::Seen {
            members: p
                .members
                .iter()
                .map(|(k, v)| (k.clone(), v.image.clone()))
                .collect(),
            mine: std::array::from_fn(|k| p.mine[k].as_ref().map(|x| x.image.clone())),
        };
    }

    /// The stage asks for what it shows of each member, and the worker decodes just that.
    fn voice_watch(&mut self) {
        let me = self.store.borrow().my_npub.clone();
        let shown = self.open.as_deref().map(str::to_string);
        let wants = self.voice.wants(shown.as_deref(), &me);
        let mut decode = std::collections::HashSet::new();
        for (npub, (screen, camera)) in &wants {
            if let Some(key) = self.voice.key_of(npub) {
                if *screen {
                    decode.insert((key.to_string(), 1));
                }
                if *camera {
                    decode.insert((key.to_string(), 0));
                }
            }
        }
        let kinds = [
            crate::callvideo::VideoKind::Camera,
            crate::callvideo::VideoKind::Screen,
        ];
        for (key, k) in decode.difference(&self.voice_wanted) {
            self.video.want(key.clone(), kinds[*k], true);
        }
        for (key, k) in self.voice_wanted.difference(&decode) {
            self.video.want(key.clone(), kinds[*k], false);
        }
        self.voice_wanted = decode;
        if !self.live {
            self.voice.watched = wants;
            return;
        }
        let before = std::mem::take(&mut self.voice.watched);
        for npub in before
            .keys()
            .chain(wants.keys())
            .collect::<std::collections::HashSet<_>>()
        {
            let (a, b) = (before.get(npub), wants.get(npub));
            if a == b {
                continue;
            }
            let (screen, camera) = b.copied().unwrap_or((false, false));
            let _ = backend::run(backend::voice::watch(npub.clone(), screen, camera));
        }
        self.voice.watched = wants;
    }

    /// Tell whichever call we're in that a picture of ours started or stopped.
    fn video_backend(
        &self,
        k: usize,
        on: bool,
    ) -> futures::channel::oneshot::Receiver<Result<(), String>> {
        let kind = [
            crate::callvideo::VideoKind::Camera,
            crate::callvideo::VideoKind::Screen,
        ][k];
        if self.call.live() || self.voice.session.is_none() {
            backend::run(backend::calls::set_video(kind, on))
        } else {
            backend::run(backend::voice::set_video(kind, on))
        }
    }

    fn listen_tray_models(&mut self, cx: &mut Context<Self>) {
        let Some(mut rx) = self.tray_models.borrow_mut().take_wake() else { return };
        cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while rx.next().await.is_some() {
                if this.update(cx, |app, cx| crate::pane::notify(&app.panes.chat, cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn listen_models(&mut self, cx: &mut Context<Self>) {
        let Some(mut rx) = self.media.borrow_mut().models.take_wake() else { return };
        cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while rx.next().await.is_some() {
                // A model's new frame redraws only the timeline it plays in; full screen, the app.
                let woke = this.update(cx, |app, cx| {
                    let models = &app.media.borrow().models;
                    if models.front {
                        cx.notify();
                    } else if models.all_live() && app.models_armed.get() {
                        // Its frames swap in the presented frame: the next step takes this one.
                    } else {
                        crate::pane::notify(&app.panes.timeline, cx);
                    }
                });
                if woke.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// Fixture data, offline: what the parity renders compare.
    pub fn fixtures(
        store: Store,
        open: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut app = Self::base(store, false, window, cx);
        Self::start_sweeps(window, cx);
        Self::start_memory_census(window, cx);
        Self::perf_arm(window, cx);
        app.listen_models(cx);
        app.listen_tray_models(cx);
        app.listen_video(cx);
        app.reload_picker_packs(cx);
        if let Some(v) = app.net_initial() {
            app.on_transport_view(v, cx);
        }
        if let Some(id) = open {
            app.open_chat(id.into(), window, cx);
        }
        if let Ok(who) = std::env::var("VECTOR_PROFILE") {
            let npub = if who == "me" {
                app.store.borrow().my_npub.clone()
            } else {
                who
            };
            app.open_profile(npub, cx);
        }
        if let Ok(mode) = std::env::var("VECTOR_LOGIN") {
            let signer = mode.strip_prefix("signer");
            app.show_login((mode != "welcome" && signer.is_none()).then_some("pin"), window, cx);
            if let (Some(rest), Screen::Login(view)) = (signer, &app.screen) {
                view.clone().update(cx, |v, cx| v.fixture_signer(rest, window, cx));
            }
        }
        if let Ok(n) = std::env::var("VECTOR_BADGE_CARD").map(|v| v.parse::<usize>().unwrap_or(1))
            && let Some(p) = app.profile.as_ref()
        {
            use crate::profile::Badge;
            let b = p.badges;
            let held: Vec<Badge> = [
                (b.invites > 0, Badge::Inviter),
                (b.fawkes, Badge::Fawkes),
                (b.bug > 0, Badge::BugHunter),
                (b.v2026, Badge::V2026),
            ]
            .into_iter()
            .filter_map(|(on, w)| on.then_some(w))
            .collect();
            if let Some(w) = held.get(n.saturating_sub(1)) {
                app.on_profile(crate::profile::Act::Badge(*w), window, cx);
            }
        }
        // Fixtures: VECTOR_DOWNGRADE=<version> shows the takeover for an account that version wrote.
        if let Ok(v) = std::env::var("VECTOR_DOWNGRADE") {
            app.screen = Screen::Booting(web_time::Instant::now());
            app.downgrade = Some(crate::downgrade::versions(&vector_core::db::DowngradeBlock { db_schema: 90, supported_schema: 87, last_app_version: Some(v) }));
        }
        // Fixtures: VECTOR_SETTINGS=<category> opens Settings there.
        if let Ok(cat) = std::env::var("VECTOR_SETTINGS") {
            let cats = crate::settings::categories(&crate::settings::Offers {
                voice: std::env::var_os("VECTOR_TRANSCRIPT").is_some(),
                routing: true,
                updates: crate::settings::UPDATES,
            });
            let id = cats
                .iter()
                .find(|c| c.id == cat)
                .map(|c| c.id)
                .unwrap_or("appearance");
            app.open_settings(id, window, cx);
            if let Some(s) = app.settings.as_mut() {
                s.slim_open = Some(id);
            }
            // VECTOR_TOGGLES=key,key turns those switches on; VECTOR_MOVING=done/total[/plain].
            if let Some(s) = app.settings.as_mut() {
                for key in std::env::var("VECTOR_TOGGLES").unwrap_or_default().split(',') {
                    if let Some(t) = crate::settings::toggle_of(key) {
                        s.on.insert(t.key, true);
                    }
                }
                if let Ok(m) = std::env::var("VECTOR_MOVING") {
                    let p: Vec<&str> = m.split('/').collect();
                    let n = |i: usize| p.get(i).and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
                    s.moving = Some((t::settings_storage_progress(n(0), n(1)).to_string(), p.len() > 2));
                }
            }
        }
        // Fixtures: VECTOR_REC=recording|locked|preview holds the voice recorder in that state.
        if let Ok(state) = std::env::var("VECTOR_REC") {
            app.rec.fixture(&state);
            app.rec.can_dictate = std::env::var_os("VECTOR_TRANSCRIPT").is_some();
        }
        // Fixtures: VECTOR_NEXUS=discover|library|all|<app id> opens the App Store there.
        if let Ok(at) = std::env::var("VECTOR_NEXUS") {
            use crate::nexus::View;
            let view = match at.as_str() {
                "discover" => Some(View::Discover),
                "library" => Some(View::Library),
                "all" => Some(View::All),
                "" | "default" => None,
                _ => Some(View::Discover),
            };
            app.show_nexus(view, window, cx);
            if !matches!(at.as_str(), "discover" | "library" | "all" | "" | "default") {
                app.on_nexus(crate::nexus::Act::Details(at.clone()), window, cx);
                // VECTOR_NEXUS_PICK=1 opens its Play with Friends picker.
                if std::env::var_os("VECTOR_NEXUS_PICK").is_some() {
                    app.on_nexus(crate::nexus::Act::PlayWith(at), window, cx);
                }
            }
        }
        // Fixtures: VECTOR_XDC=<package> launches it solo, through the real host and bridge.
        #[cfg(not(target_family = "wasm"))]
        if let Ok(path) = std::env::var("VECTOR_XDC") {
            crate::miniapp::init(|_| {});
            tauri::async_runtime::spawn(async move {
                if let Err(e) = crate::miniapp::open(path, "solo".into(), String::new(), None, None).await {
                    eprintln!("VECTOR_XDC: {e}");
                }
            });
        }
        // Fixtures: VECTOR_CALL=ringing|calling|active|open|video|video-open|video-max shows a call with alice in that state
        // (VECTOR_CALL_PICS=1 fills the pictures from reference/media).
        if let Ok(state) = std::env::var("VECTOR_CALL") {
            app.fixture_call(&state, cx);
        }
        // VECTOR_CALL_TALK=1: mic and peer levels arrive ten a second, as a live call sends them.
        if std::env::var_os("VECTOR_CALL_TALK").is_some() {
            cx.spawn_in(window, async move |this, cx| {
                let start = web_time::Instant::now();
                loop {
                    cx.background_executor().timer(std::time::Duration::from_millis(100)).await;
                    let t = start.elapsed().as_secs_f32();
                    let level = |f: f32| ((t * f).sin() * 0.5 + 0.5) * ((t * f * 0.37).sin() * 0.3 + 0.7);
                    let payload = serde_json::json!({ "id": "fixture", "mic": level(5.3), "peer": level(3.1) });
                    if this.update_in(cx, |app, window, cx| app.on_event(UiEvent::Core("call_level".into(), payload), window, cx)).is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        // VECTOR_VOICE=video with VECTOR_CALL_PICS=1: alice's camera and screen, and our camera.
        if std::env::var("VECTOR_VOICE").as_deref() == Ok("video")
            && std::env::var("VECTOR_CALL_PICS").is_ok()
        {
            let load = |f: &str| {
                image::open(format!("reference/media/{f}"))
                    .ok()
                    .map(|i| i.to_rgba8())
            };
            let alice = "1".repeat(64);
            let members = [
                ((alice.clone(), 0), load("portrait.png")),
                ((alice, 1), load("cover.png")),
            ];
            app.video.show_fixture(
                [None, None],
                [load("photo.png"), None],
                members
                    .into_iter()
                    .filter_map(|(k, i)| Some((k, i?)))
                    .collect(),
            );
        }
        // VECTOR_LOCK=blocked|dissolved|perms|writer|timeout: why the composer can't send.
        if let Ok(lock) = std::env::var("VECTOR_LOCK") {
            app.fixture_lock(&lock, window, cx);
        }
        // Fixtures: VECTOR_COMMUNITY=<name> opens that Community; VECTOR_CHANNEL=<name> a channel in it.
        if let Ok(name) = std::env::var("VECTOR_COMMUNITY") {
            let found = app
                .store
                .borrow()
                .communities
                .iter()
                .find(|c| c.name == name)
                .map(|c| c.community_id.clone());
            if let Some(id) = found {
                app.open_community(id.clone(), window, cx);
                let channel = std::env::var("VECTOR_CHANNEL").ok().and_then(|n| {
                    let store = app.store.borrow();
                    store
                        .community_of(app.open.as_deref()?)?
                        .channels
                        .iter()
                        .find(|c| c.name == n)
                        .map(|c| c.channel_id.clone())
                });
                if let Some(ch) = channel {
                    app.open_channel(ch, window, cx);
                }
                // VECTOR_COMMUNITY_MENU shows its header menu; VECTOR_CREATE=channel|category the modal.
                if std::env::var("VECTOR_COMMUNITY_MENU").is_ok() {
                    app.on_community(crate::community::Act::HeadMenu, window, cx);
                }
                match std::env::var("VECTOR_CREATE").as_deref() {
                    Ok("channel") => app.open_create_channel(id.clone(), None, false, window, cx),
                    Ok("category") => app.open_create_channel(id.clone(), None, true, window, cx),
                    Ok("invite") => app.open_invite(id.clone(), window, cx),
                    _ => {}
                }
                // VECTOR_CHANNEL_EDITOR=overview|permissions opens Channel Settings on VECTOR_CHANNEL, or dev.
                if let Ok(section) = std::env::var("VECTOR_CHANNEL_EDITOR") {
                    let name = std::env::var("VECTOR_CHANNEL").unwrap_or_else(|_| "dev".into());
                    let channel = app.store.borrow().community(&id).and_then(|c| {
                        c.channels.iter().find(|ch| ch.name == name).map(|ch| ch.channel_id.clone())
                    });
                    if let Some(channel) = channel {
                        app.open_channel_editor(id.clone(), channel, false, window, cx);
                        if section == "permissions" {
                            app.on_channel_editor(crate::chaneditor::Act::Section("permissions"), window, cx);
                        }
                    }
                }
                // VECTOR_MODERATION=members|policies|<preset id> opens the console there.
                if let Ok(tab) = std::env::var("VECTOR_MODERATION") {
                    app.open_moderation(id.clone(), window, cx);
                    if tab != "members" {
                        app.on_moderation(
                            crate::moderation::Act::Tab(crate::moderation::Tab::Policies),
                            window,
                            cx,
                        );
                    }
                    if !matches!(tab.as_str(), "members" | "policies") {
                        let act = if tab == "defaults" {
                            crate::policies::Act::Inspect
                        } else {
                            crate::policies::Act::Open(tab)
                        };
                        app.on_moderation(crate::moderation::Act::Policy(act), window, cx);
                    }
                }
                if let Ok(section) = std::env::var("VECTOR_COMMUNITY_SETTINGS") {
                    let section = ["overview", "relays", "roles", "bans", "audit"]
                        .into_iter()
                        .find(|s| *s == section)
                        .unwrap_or("overview");
                    app.open_comm_settings(id.clone(), section, window, cx);
                    // VECTOR_SYNC_REPORT=<any>|epoch-error opens the Sync Report.
                    if std::env::var("VECTOR_SYNC_REPORT").is_ok() {
                        app.load_sync_report(cx);
                    }
                    // VECTOR_ROLE=<name> opens that role in the editor.
                    if let Ok(name) = std::env::var("VECTOR_ROLE") {
                        let role = app.comm_settings.as_ref().and_then(|m| {
                            m.roles
                                .rows()
                                .iter()
                                .find(|r| r["name"].as_str() == Some(name.as_str()))
                                .and_then(|r| r["role_id"].as_str().map(String::from))
                        });
                        app.edit_role(role.or(Some(name)), cx);
                    }
                }
            }
        }
        if !app.live {
            app.load_rail();
            app.load_voice_calls(cx);
        }
        // Fixtures: VECTOR_REKEY=<pct> shows the relay move's progress ring.
        if let Some(pct) = std::env::var("VECTOR_REKEY").ok().and_then(|p| p.parse::<f32>().ok()) {
            let mut r = crate::rekey::Rekey::new("Moving to new relays"); // i18n-exempt: fixture
            r.set(pct, Some("Copying history".into())); // i18n-exempt: fixture
            app.rekey = Some(r);
        }
        // Fixtures: VECTOR_UPLOAD_ERR=<raw error> shows its upload failure popup.
        if let Ok(raw) = std::env::var("VECTOR_UPLOAD_ERR") {
            app.upload_failed(&raw.replace("\\n", "\n"), cx);
        }
        // Fixtures: VECTOR_START opens the Main Menu.
        if std::env::var("VECTOR_START").is_ok() {
            app.toggle_start(window, cx);
        }
        // Fixtures: VECTOR_UPDATES=latest|avail|downloading|ready shows what a check found.
        match std::env::var("VECTOR_UPDATES").as_deref() {
            Ok("latest") => app.set_updates(|u| u.latest = true),
            Ok("ready") => app.set_updates(|u| u.phase = crate::settings::UpdPhase::Ready),
            Ok(phase @ ("avail" | "downloading")) => app.set_updates(|u| {
                u.phase = if phase == "avail" { crate::settings::UpdPhase::Available } else { crate::settings::UpdPhase::Downloading(42) };
                u.found = Some((
                    "v0.5.2".into(),
                    "- Faster sync\n- Fixed a crash when opening large images".into(), // i18n-exempt: fixture
                ));
            }),
            _ => {}
        }
        // Fixtures: VECTOR_XFER=approve|match opens the transfer card at that step.
        if let Ok(step) = std::env::var("VECTOR_XFER") {
            let send = step != "match";
            let payload = if send {
                serde_json::json!({ "id": 1, "stage": step })
            } else {
                serde_json::json!({ "id": 1, "stage": "match", "sas": "482913", "sender": "npub1ytm2q9jl8kcn4ajqqv2d6xtqy9pyzhml3s7d9dsg7nv8x8ufsjhsn5xzkl", "name": "jskitty" })
            };
            app.security.update(cx, |f, cx| {
                f.open_transfer(send, cx);
                f.transfer_state(&payload, cx);
            });
        }
        // Fixtures: VECTOR_TYPING=<n> has each DM's contact typing, and n members in each group.
        if let Some(n) = std::env::var("VECTOR_TYPING").ok().and_then(|v| v.parse::<usize>().ok()) {
            let mut store = app.store.borrow_mut();
            let now = store.now_ms();
            let me = store.my_npub.clone();
            let mut others: Vec<String> = store.profiles.keys().filter(|k| **k != me).cloned().collect();
            others.sort();
            let typing: Vec<(String, Vec<String>)> = store
                .chats
                .iter()
                .map(|c| {
                    let who = if c.chat_type == vector_core::ChatType::DirectMessage { vec![c.id.clone()] } else { others.iter().take(n).cloned().collect() };
                    (c.id.clone(), who)
                })
                .collect();
            for (id, who) in typing {
                store.typing.insert(id, (who, now));
            }
        }
        // Fixtures: VECTOR_EMBED_VIDEO=idle|loading|failed|ready|preview|grid|stream gives the video embed a file of its
        // own, in that state.
        if let Ok(state) = std::env::var("VECTOR_EMBED_VIDEO") {
            let url = "https://cdn.example.org/vector-tour.mp4".to_string();
            if let Some((_, v)) = app.store.borrow_mut().fixture_embeds.iter_mut().find(|(_, v)| v["class"] == "video") {
                v["link"] = Value::Null;
                v["video"] = serde_json::json!({ "url": url, "is_video": true, "width": 1280, "height": 720, "size": 48_000_000u64, "duration": 83.0, "poster": null, "sha256": null, "fallbacks": [] });
            }
            if state == "grid"
                && let Some((_, v)) = app.store.borrow_mut().fixture_embeds.iter_mut().find(|(_, v)| v["media"].as_array().is_some_and(|m| m.len() > 1))
            {
                v["media"][1] = serde_json::json!({ "url": "https://cdn.example.org/tile.mp4", "is_video": true, "width": 480, "height": 640, "size": 48_000_000u64, "duration": 12.0, "poster": "media/portrait.png", "sha256": null, "fallbacks": [] });
            }
            use crate::embeds::VideoState;
            let clip = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/reference/media/clip.mp4"));
            let mut media = app.media.borrow_mut();
            match state.as_str() {
                "loading" => drop(media.embed_videos.insert(url, VideoState::Loading(42))),
                "failed" => drop(media.embed_videos.insert(url, VideoState::Failed("Media server returned an error status".into()))), // i18n-exempt: fixture
                "ready" => drop(media.embed_videos.insert(url, VideoState::Ready(crate::audio::AudioInputSpec::File(clip)))),
                "preview" => drop(media.embed_previews.insert(url, Some(crate::audio::AudioInputSpec::File(clip)))),
                // With VECTOR_EMBED_STREAM=<https url>: that video, played while it downloads.
                #[cfg(not(target_family = "wasm"))]
                "stream" => {
                    static RT: std::sync::OnceLock<tokio::runtime::Runtime> = std::sync::OnceLock::new();
                    let rt = RT.get_or_init(|| tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().expect("runtime"));
                    let web = std::env::var("VECTOR_EMBED_STREAM").map_err(|e| e.to_string()).and_then(|u| crate::backend::stream::Web::new(&u));
                    let state = match web.map(|w| rt.block_on(crate::backend::stream::open(w, None))) {
                        Ok(Ok(s)) => VideoState::Ready(crate::audio::AudioInputSpec::Stream(s)),
                        _ => VideoState::Failed("Couldn't stream it".into()), // i18n-exempt: fixture
                    };
                    media.embed_videos.insert(url, state);
                }
                _ => {}
            }
        }
        // Fixtures: VECTOR_EMBED=post|article|video expands that fixture embed.
        if let Ok(class) = std::env::var("VECTOR_EMBED") {
            let found = {
                let store = app.store.borrow();
                let entity = store
                    .fixture_embeds
                    .iter()
                    .find(|(_, v)| v["class"] == class.as_str())
                    .map(|(k, _)| k.clone());
                entity.map(|e| {
                    let url = store
                        .chats
                        .iter()
                        .flat_map(|c| &c.messages)
                        .flat_map(|m| crate::embeds::refs(&m.content).to_vec())
                        .find(|r| r.entity == e)
                        .and_then(|r| r.url);
                    (e, url)
                })
            };
            if let Some((entity, url)) = found {
                app.push_embed(entity, url, cx);
            }
        }
        // Fixtures: VECTOR_INVITES=1 shows the Requests tab with its invites; =details opens the first.
        if let Ok(v) = std::env::var("VECTOR_INVITES") {
            app.requests_tab = true;
            app.tab_slid = true;
            if v == "details" {
                app.invite_details = app
                    .store
                    .borrow()
                    .invites
                    .first()
                    .map(|i| i.community_id.clone());
            }
            // VECTOR_INVITE_ENDS=<secs>: every invite ends that long after the fixture clock.
            if let Some(secs) = std::env::var("VECTOR_INVITE_ENDS").ok().and_then(|s| s.parse::<i64>().ok()) {
                let mut store = app.store.borrow_mut();
                let end = (store.now_ms() / 1000) as i64 + secs;
                store.invites.iter_mut().for_each(|i| i.ends_at = end);
            }
            app.arm_invite_expiry(cx);
        }
        // Fixtures: VECTOR_PROCESSING=<text> shows the processing card.
        if let Ok(text) = std::env::var("VECTOR_PROCESSING") {
            app.processing = Some(text.into());
        }
        // Fixtures: VECTOR_CREATE_COMMUNITY=1|2|busy|linking|public|private, the step to show.
        if let Ok(step) = std::env::var("VECTOR_CREATE_COMMUNITY") {
            app.open_create_community(window, cx);
            if let Ok(icon) = std::env::var("VECTOR_CC_ICON") {
                app.fixture_new_icon(icon.into(), window, cx);
            }
            if let Some(m) = app.create_community.as_mut() {
                m.name.update(cx, |t, cx| t.set_text("Cool Kids", cx)); // i18n-exempt: fixture
                match step.as_str() {
                    "2" => m.step = 2,
                    "busy" => {
                        m.step = 2;
                        m.busy = true;
                        m.progress = Some(("Publishing the channels".into(), 0.42)); // i18n-exempt: fixture
                    }
                    "linking" => {
                        m.step = 3;
                        m.public = true;
                        m.created = Some(("fixture".into(), "fixture".into()));
                        m.progress = Some(("Uploading the icon".into(), 0.7)); // i18n-exempt: fixture
                    }
                    "public" | "private" => {
                        m.step = 3;
                        m.public = step == "public";
                        m.created = Some(("fixture".into(), "fixture".into()));
                        if m.public {
                            let link = "https://vectorapp.io/c/ncommunity1qvzqqqr4gupzq3jw0e7vhm9a4h2kq6l8fmd3ss8xn2dpz5v7ya0xu3wk6lqcr9eq".to_string();
                            m.link_qr = crate::qr::image(
                                &link,
                                (114. * window.scale_factor()).round() as u32,
                            );
                            m.link = Some(link);
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Ok(pick) = std::env::var("VECTOR_NEW_CHAT") {
            app.open_new_chat(window, cx);
            if let Ok(text) = std::env::var("VECTOR_NEW_CHAT_TEXT") {
                if let Some(key) = crate::newchat::invite_key(&text) {
                    app.resolve_invite(key, cx);
                }
                app.new_chat
                    .as_ref()
                    .unwrap()
                    .filter
                    .update(cx, |t, cx| t.set_text(&text, cx));
            }
            if let Ok(n) = pick.parse::<usize>()
                && n > 0
            {
                let first = {
                    let nc = app.new_chat.as_ref().unwrap();
                    let store = app.store.borrow();
                    crate::newchat::rows_for(nc, &store).get(n - 1).cloned()
                };
                if let Some(npub) = first {
                    app.on_new_chat(crate::newchat::Act::Toggle(npub), window, cx);
                }
            }
        }
        if let Ok(mode) = std::env::var("VECTOR_SWITCHER") {
            app.on_profile(crate::profile::Act::Switcher, window, cx);
            if mode == "edit" {
                app.on_profile(crate::profile::Act::SwitcherEdit, window, cx);
            }
        }
        if let Ok(which) = std::env::var("VECTOR_PACK_CREATOR") {
            app.picker_closed = web_time::Instant::now() - std::time::Duration::from_secs(1);
            app.toggle_picker(None, window, cx);
            let id = (which == "edit")
                .then(|| {
                    app.store
                        .borrow()
                        .fixture_packs
                        .values()
                        .find(|p| p.is_own)
                        .map(|p| p.id.clone())
                })
                .flatten();
            app.emoji_picker
                .update(cx, |p, cx| p.open_creator(id, window, cx));
            if let Ok(files) = std::env::var("VECTOR_PACK_ADD") {
                app.emoji_picker.update(cx, |p, cx| {
                    p.add_paths(files.split(':').map(Into::into).collect(), window, cx)
                });
            }
        }
        if let Ok(url) = std::env::var("VECTOR_LINK") {
            app.deep_link(&url, window, cx);
        }
        if let Ok(naddr) = std::env::var("VECTOR_PACK_DETAILS") {
            app.open_pack_details(naddr, cx);
        }
        if std::env::var("VECTOR_STATUS").is_ok() {
            app.open_status(window, cx);
        }
        if let Ok(draft) = std::env::var("VECTOR_DRAFT") {
            app.input.update(cx, |t, cx| t.set_text(&draft, cx));
            app.update_commands(&draft, cx);
        }
        if let Ok(files) = std::env::var("VECTOR_SEND") {
            app.open_paths_preview(files.split(':').map(Into::into).collect(), window, cx);
        }
        if let Ok(file) = std::env::var("VECTOR_CROP")
            && app.profile.is_some()
            && {
                app.on_profile(crate::profile::Act::Edit, window, cx);
                true
            }
            && let Some((image, w, h)) = crate::pic::read(&file)
                .ok()
                .and_then(|b| crate::media::decode(&b, "png", (2048, 2048)))
        {
            let cropper = cx.new(|cx| {
                crate::cropper::Cropper::new(
                    Arc::new(image),
                    (w, h),
                    t::crop_avatar_title(),
                    t::crop_avatar_hint(),
                    true,
                    window,
                    cx,
                )
            });
            cx.subscribe_in(
                &cropper,
                window,
                |this, _, answer: &crate::cropper::Answer, window, cx| {
                    this.on_crop(answer, window, cx)
                },
            )
            .detach();
            app.cropper = Some((cropper, file.into()));
        }
        app
    }

    /// A live account: login or unlock, then the app as its events arrive.
    pub fn live(
        mut events: UnboundedReceiver<UiEvent>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut app = Self::base(Store::live(), true, window, cx);
        app.listen_models(cx);
        app.listen_tray_models(cx);
        app.listen_video(cx);
        {
            let me = cx.entity().downgrade();
            #[cfg(target_family = "wasm")]
            let hidden_since = std::cell::Cell::new(None::<web_time::Instant>);
            window
                .observe_window_visibility(move |vis, window, cx| {
                    me.update(cx, |app, cx| app.autolock_visibility(vis.is_visible(), window, cx)).ok();
                    // A phone freezes a hidden page's sockets without closing them: back after
                    // a moment, each relay proves itself and the gap is fetched.
                    #[cfg(target_family = "wasm")]
                    if !vis.is_visible() {
                        hidden_since.set(Some(web_time::Instant::now()));
                    } else if let Some(at) = hidden_since.take()
                        && at.elapsed() >= std::time::Duration::from_secs(2)
                    {
                        let away = at.elapsed().as_millis() as u64;
                        let _ = backend::run(async move {
                            let Some(client) = vector_core::state::nostr_client() else { return };
                            if away >= 30_000 {
                                vector_core::community::transport::clear_plane_pool();
                            }
                            vector_core::live_subs::revive(&client, away, true).await;
                        });
                    }
                })
                .detach();
        }
        crate::callvideo::announce_caps();
        backend::notify::set_focused(window.is_window_active());
        animation_idle(window.is_window_active());
        let away_since = std::cell::Cell::new(None::<web_time::Instant>);
        cx.observe_window_activation(window, move |this, window, cx| {
            let active = window.is_window_active();
            backend::notify::set_focused(active);
            animation_idle(active);
            this.autolock_activation(active, window, cx);
            if active {
                this.battery_answered(cx);
                // A sleeping machine holds the expiry timer back past its end.
                if this.drop_expired_invites(0, cx) {
                    this.arm_invite_expiry(cx);
                }
            }
            // `resume_after_away`: back after a minute or more, the relays are proven, the live
            // subscriptions re-armed and the gap caught up.
            if !active {
                away_since.set(Some(web_time::Instant::now()));
            } else if let Some(at) = away_since.take()
                && at.elapsed() >= std::time::Duration::from_secs(60)
            {
                let away = at.elapsed().as_millis() as u64;
                let _ = backend::run(async move {
                    if let Some(client) = vector_core::state::nostr_client() {
                        vector_core::live_subs::revive(&client, away, false).await;
                    }
                });
            }
        })
        .detach();
        app.screen = Screen::Booting(web_time::Instant::now());
        Self::start_sweeps(window, cx);
        Self::start_memory_census(window, cx);
        Self::perf_arm(window, cx);
        cx.spawn_in(window, async move |this, cx| {
            let mut held = std::collections::VecDeque::new();
            loop {
                if held.is_empty() {
                    match events.next().await {
                        Some(ev) => held.push_back(ev),
                        None => break,
                    }
                }
                while let Ok(Some(ev)) = events.try_next() {
                    held.push_back(ev);
                }
                if this
                    .update_in(cx, |this, window, cx| this.on_events(&mut held, window, cx))
                    .is_err()
                {
                    break;
                }
                // A sync's backlog is worked in slices, so frames and touches land between them.
                if !held.is_empty() {
                    cx.background_executor().timer(std::time::Duration::from_millis(1)).await;
                }
            }
        })
        .detach();
        app.probe(window, cx);
        cx.spawn(async move |this, cx| {
            loop {
                if this
                    .update(cx, |this, cx| {
                        this.check_updates(true, cx);
                        this.check_languages(cx);
                    })
                    .is_err()
                {
                    break;
                }
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(4 * 60 * 60))
                    .await;
            }
        })
        .detach();
        // What the app holds, by owner, into vector.log: every 30 s for ten minutes after
        // launch, then every 15.
        cx.spawn(async move |this, cx| {
            for tick in 1u32.. {
                let wait = if tick <= 20 { 30 } else { 15 * 60 };
                cx.background_executor().timer(std::time::Duration::from_secs(wait)).await;
                if this.update(cx, |this, _| this.log_memory()).is_err() {
                    break;
                }
            }
        })
        .detach();
        // The chat list's "2m"-style times, as Tauri's 30 s list clock; a tick that changes no
        // label draws nothing, since any frame wakes the GPU's render pool for seconds.
        cx.spawn(async move |this, cx| {
            let mut shown = 0u64;
            loop {
                cx.background_executor().timer(std::time::Duration::from_secs(30)).await;
                let ticked = this.update(cx, |this, cx| {
                    let labels = this.list_time_labels();
                    if labels != shown {
                        shown = labels;
                        this.notify_side(cx);
                    }
                });
                if ticked.is_err() {
                    break;
                }
            }
        })
        .detach();
        app
    }

    fn toggle_start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.start.take().is_some() {
            cx.notify();
            return;
        }
        let search = cx.new(|cx| {
            let mut i = TextInput::new(t::search(), cx).with_look(crate::composer::Look {
                size: px(15.),
                line_height: px(18.),
                weight: FontWeight::NORMAL,
                placeholder: white_a(0.5),
                ..kit::field_look()
            });
            // Up and Down step through the results rather than move the caret.
            i.set_nav(true);
            i
        });
        cx.subscribe(&search, |app, _, _: &crate::composer::InputChanged, cx| {
            if let Some(sm) = app.start.as_mut() {
                sm.selected = 0;
            }
            cx.notify();
        })
        .detach();
        cx.subscribe_in(&search, window, |app, _, nav: &crate::composer::Nav, window, cx| {
            use crate::composer::Nav;
            match nav {
                Nav::Up => app.on_start(crate::startmenu::Act::Step(-1), window, cx),
                Nav::Down => app.on_start(crate::startmenu::Act::Step(1), window, cx),
                Nav::Pick => {
                    let ix = app.start.as_ref().map(|s| s.selected).unwrap_or(0);
                    app.on_start(crate::startmenu::Act::Pick(ix), window, cx);
                }
                Nav::Close => app.start_escape(window, cx),
            }
        })
        .detach();
        cx.subscribe_in(&search, window, |app, _, _: &SendText, window, cx| {
            let ix = app.start.as_ref().map(|s| s.selected).unwrap_or(0);
            app.on_start(crate::startmenu::Act::Pick(ix), window, cx);
        })
        .detach();
        cx.subscribe_in(&search, window, |app, _, _: &CancelInput, window, cx| {
            app.start_escape(window, cx)
        })
        .detach();
        let (accounts, at_cap) = if self.live {
            let cap = account::account_cap();
            let rows: Vec<_> = account::accounts()
                .into_iter()
                .map(|a| crate::switcher::Row {
                    npub: a.npub,
                    name: a.name,
                    avatar: a.avatar.map(Into::into),
                })
                .collect();
            let full = rows.len() >= cap;
            (rows, full)
        } else {
            (self.fixture_accounts(), false)
        };
        let (layout, mic) = if self.live {
            (
                vector_core::synced_prefs::load_start(),
                vector_core::calls::settings::mic_state(),
            )
        } else {
            // Fixtures: VECTOR_START_PINS=key,f:Name=key|key stands in for the synced layout.
            use vector_core::rail_layout::RailNode;
            let nodes = std::env::var("VECTOR_START_PINS")
                .unwrap_or_default()
                .split(',')
                .filter(|k| !k.is_empty())
                .map(
                    |k| match k.strip_prefix("f:").and_then(|f| f.split_once('=')) {
                        Some((name, keys)) => RailNode::Folder {
                            id: name.into(),
                            name: name.into(),
                            hue: None,
                            keys: keys.split('|').map(String::from).collect(),
                        },
                        None => RailNode::item(k),
                    },
                )
                .collect();
            (
                vector_core::rail_layout::RailLayout {
                    nodes,
                    ..Default::default()
                },
                Default::default(),
            )
        };
        window.focus(&search.focus_handle(cx), cx);
        self.start = Some(crate::startmenu::StartMenu {
            layout,
            list: backend::device::get("start_view").as_deref() == Some("list"),
            search,
            folder: None,
            mic,
            accounts,
            at_cap,
            opened: web_time::Instant::now(),
            adding: false,
            picking: false,
            selected: 0,
            scroll: Default::default(),
            reveal: Default::default(),
        });
        cx.notify();
    }

    fn on_menu(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some((at, items, mut acts)) = self.menu.take() else {
            return;
        };
        cx.notify();
        if ix >= acts.len() {
            return;
        }
        match acts.swap_remove(ix) {
            MenuAct::Nothing => {
                acts.insert(ix.min(acts.len()), MenuAct::Nothing);
                self.menu = Some((at, items, acts));
            }
            MenuAct::StartDetails(id) => {
                self.start = None;
                self.nexus_show_app(id, window, cx);
            }
            MenuAct::StartCopyLink(link) => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(link));
                self.show_toast(&t::copied_link(), cx);
            }
            MenuAct::NewMessage => self.open_new_chat(window, cx),
            MenuAct::SearchHere => self.open_search(true, window, cx),
            MenuAct::AddFriend => {
                let me = self.store.borrow().my_npub.clone();
                self.show_profile_qr(&me, window, cx);
            }
            MenuAct::Bookmark => {
                let me = self.store.borrow().my_npub.clone();
                self.settings = None;
                self.store.borrow_mut().ensure_dm(&me);
                self.open_chat(me.into(), window, cx);
            }
            MenuAct::AppStore => self.show_nexus(None, window, cx),
            MenuAct::FoldRail => self.slim_set_rail(false, cx),
            MenuAct::NewCommunity => self.open_create_community(window, cx),
            MenuAct::Sub(label, sub_items, sub_acts) => {
                acts.insert(ix.min(acts.len()), MenuAct::Nothing);
                self.menu_trail.push((items, acts));
                let mut items = vec![kit::MenuItem::back(label)];
                items.extend(sub_items);
                let mut acts = vec![MenuAct::Back];
                acts.extend(sub_acts);
                self.menu = Some((at, items, acts));
            }
            MenuAct::Back => {
                if let Some((items, acts)) = self.menu_trail.pop() {
                    self.menu = Some((at, items, acts));
                }
            }
            MenuAct::SelfDestruct(chat) => self.open_self_destruct(chat, at),
            MenuAct::AutoTranslate(chat) => self.translate_auto_toggle(chat, cx),
            MenuAct::Msg(id, act) => self.message_menu_act(id, act, window, cx),
            MenuAct::ChangeWallpaper(chat) => self.pick_wallpaper(chat, cx),
            MenuAct::RemoveWallpaper(chat) => {
                let mut popup = kit::Popup::notice(t::wallpaper_remove_title());
                popup.text = Some(t::wallpaper_remove_text());
                popup.confirm = t::dialog_confirm();
                popup.cancel = Some(t::dialog_cancel());
                self.popup = Some((popup, PopupAct::RemoveWallpaper(chat)));
            }
            MenuAct::SetSelfDestruct(chat, secs) => {
                if self.live && vector_core::self_destruct::set_chat_duration_secs(&chat, secs).is_err() {
                    return;
                }
                if self.open.as_deref() == Some(chat.as_str()) {
                    self.self_destruct = secs;
                }
            }
            MenuAct::CommunityRead(id) => {
                if self.live {
                    let rx = backend::run(backend::community::mark_read(id));
                    cx.spawn(async move |this, cx| {
                        let _ = rx.await;
                        this.update(cx, |this, cx| this.refresh_unread(cx)).ok();
                    })
                    .detach();
                }
            }
            MenuAct::ChatRead(id) => self.chat_mark_read(id, cx),
            MenuAct::ReadAllDms => {
                for id in self.unread_dms() {
                    self.chat_mark_read(id, cx);
                }
            }
            MenuAct::ChatUnread(id) => self.chat_mark_unread(id, cx),
            MenuAct::ChatPin(id, pin) => self.chat_pin(id, pin, cx),
            MenuAct::ChatArchive(id, archive) => self.chat_archive(id, archive, cx),
            MenuAct::ChatBlock(npub) => {
                if self.blocked_by_sync(cx) {
                    return;
                }
                let mut popup = kit::Popup::notice(t::block_user_title());
                popup.text = Some(t::block_user_text());
                popup.confirm = t::dialog_confirm();
                popup.cancel = Some(t::dialog_cancel());
                self.popup = Some((popup, PopupAct::Block { npub }));
            }
            MenuAct::ChannelRead(id) => {
                if self.live {
                    let rx = backend::run(messaging::mark_caught_up(id));
                    cx.spawn(async move |this, cx| {
                        let _ = rx.await;
                        this.update(cx, |this, cx| this.refresh_unread(cx)).ok();
                    })
                    .detach();
                }
            }
            MenuAct::CreateChannel {
                community,
                category,
            } => self.open_create_channel(community, category, false, window, cx),
            MenuAct::DuplicateChannel { community, channel } => {
                self.open_duplicate_channel(community, channel, window, cx)
            }
            MenuAct::CreateCategory(community) => {
                self.open_create_channel(community, None, true, window, cx)
            }
            MenuAct::InvitePeople(community) => self.open_invite(community, window, cx),
            MenuAct::CommunitySettings(community) => {
                self.open_comm_settings(community, "overview", window, cx)
            }
            MenuAct::BannerHidden(community, hidden) => {
                self.set_banner_hidden(community, hidden, cx)
            }
            MenuAct::CommunityNickname(community) => {
                let me = self.store.borrow().my_npub.clone();
                self.ask_community_nickname(community, me, window, cx);
            }
            MenuAct::Moderation(community) => self.open_moderation(community, window, cx),
            MenuAct::LeaveCommunity { id, name, owner } => {
                self.ask_leave_community(id, name, owner, window, cx)
            }
            MenuAct::PackShare(id) => {
                self.on_pack(crate::packs::Act::Copy(id), cx);
                self.toast = Some((t::copied_clipboard(), web_time::Instant::now()));
                self.close_picker(window, cx);
            }
            MenuAct::PackRemove(id) => self.remove_pack(id, cx),
            MenuAct::PackEdit(id) => self
                .emoji_picker
                .update(cx, |p, cx| p.open_creator(Some(id), window, cx)),
            MenuAct::CreatorRename(idx) => self
                .emoji_picker
                .update(cx, |p, cx| p.creator_rename(idx, window, cx)),
            MenuAct::CreatorDelete(idx) => self
                .emoji_picker
                .update(cx, |p, cx| p.creator_remove(idx, cx)),
            MenuAct::EditChannel { community, channel, category } => {
                self.open_channel_editor(community, channel, category, window, cx)
            }
            MenuAct::DeleteChannel { community, channel, category } => {
                self.ask_delete_channel(community, channel, category, cx)
            }
            MenuAct::CopyId(id, done) => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(id));
                self.toast = Some((done, web_time::Instant::now()));
            }
            MenuAct::NexusLink(id) => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(format!("https://vectorapp.io/go#nexus/{id}")));
                self.toast = Some((t::copied_app_link(), web_time::Instant::now()));
            }
            MenuAct::Copy(text) => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                self.toast = Some((t::copied(), web_time::Instant::now()));
            }
            MenuAct::CopyLink(url) => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(url));
                self.toast = Some((t::copied_link(), web_time::Instant::now()));
            }
            MenuAct::NotifyLevel(scope, level) => {
                let rx = backend::run(backend::prefs::set_notify_level(scope, level));
                self.report(rx, t::chat_notify_failed(), cx);
            }
            MenuAct::NotifyMute(scope, ms) => {
                let rx = backend::run(backend::prefs::set_notify_mute(scope, ms));
                self.report(rx, t::chat_mute_failed(), cx);
            }
            MenuAct::SuppressEveryone(community, suppress) => {
                let rx = backend::run(backend::prefs::set_suppress_everyone(
                    community,
                    Some(suppress),
                ));
                self.report(rx, t::chat_notify_failed(), cx);
            }
            MenuAct::StartFolder(id) => {
                if let Some(sm) = self.start.as_mut() {
                    sm.folder = Some(id);
                }
            }
            MenuAct::StartRename(id) => {
                let current = self.start.as_ref().and_then(|sm| {
                    sm.layout.nodes.iter().find_map(|n| match n {
                        vector_core::rail_layout::RailNode::Folder { id: f, name, .. }
                            if *f == id =>
                        {
                            Some(name.clone())
                        }
                        _ => None,
                    })
                });
                let input = cx.new(|cx| {
                    TextInput::new(t::start_folder(), cx)
                        .with_look(kit::field_look())
                        .keep_on_submit()
                        .submit_empty()
                });
                if let Some(name) = current {
                    input.update(cx, |i, cx| i.set_text(&name, cx));
                }
                cx.subscribe_in(&input, window, |app, _, _: &SendText, window, cx| {
                    app.answer_popup(true, window, cx)
                })
                .detach();
                cx.subscribe_in(&input, window, |app, _, _: &CancelInput, window, cx| {
                    app.answer_popup(false, window, cx)
                })
                .detach();
                window.focus(&input.focus_handle(cx), cx);
                let mut popup = kit::Popup::notice(t::start_folder_rename());
                popup.icon = None;
                popup.confirm = t::dialog_rename();
                popup.cancel = Some(t::dialog_cancel());
                popup.input = Some(input);
                self.popup = Some((popup, PopupAct::RenameFolder { id }));
            }
            MenuAct::StartUngroup(id) => self.start_edit(move |l| l.dissolve_folder(&id), cx),
            MenuAct::StartMoveOut(key) => self.start_edit(
                move |l| {
                    use vector_core::rail_layout::{RailDrag, RailDrop};
                    l.apply_drop(
                        &RailDrag::Item { key: key.clone() },
                        &RailDrop::End,
                        &vector_core::rail_layout::new_folder_id(),
                    )
                },
                cx,
            ),
            MenuAct::StartTogglePin(key) => self.start_pin(key, cx),
            act @ (MenuAct::MemberNickname(..) | MenuAct::MemberMini(..) | MenuAct::MemberTimeout(..) | MenuAct::MemberRemove(..)) => {
                self.member_menu_act(act, window, cx);
            }
            act @ (MenuAct::VoiceVolume(..) | MenuAct::VoiceModerate { .. } | MenuAct::ViewProfile(_)) => {
                self.voice_menu_act(act, cx);
            }
            MenuAct::MemberRole { community, npub, role, on } => {
                acts.insert(ix.min(acts.len()), MenuAct::Nothing);
                self.menu = Some((at, items, acts));
                self.member_role(community, npub, role, on, cx);
            }
            MenuAct::VoiceSlide(npub) => {
                acts.insert(ix.min(acts.len()), MenuAct::VoiceSlide(npub));
                self.menu = Some((at, items, acts));
            }
            act @ (MenuAct::RailRead(_) | MenuAct::RailRename(_) | MenuAct::RailHue(..) | MenuAct::RailUngroup(_)) => {
                self.rail_menu_act(act, window, cx)
            }
            MenuAct::StartUnpin(key) => self.start_edit(
                move |l| {
                    vector_core::start_menu::unpin(l, &key);
                    Ok(())
                },
                cx,
            ),
            MenuAct::Device(kind, name, mut prefs) => {
                if kind == "input" {
                    prefs.input = name;
                } else {
                    prefs.output = name;
                }
                if self.live {
                    let rx = backend::run(async move {
                        vector_core::db::scoped(async move {
                            vector_core::rt::spawn_blocking(move || backend::mic::set_devices(prefs))
                                .await
                                .map_err(|e| e.to_string())?
                        })
                        .await
                    });
                    self.toast_err(rx, cx);
                }
            }
        }
    }

    /// One edit to the pins, through the synced layout once its relay copy is read.
    fn start_edit(
        &mut self,
        f: impl FnOnce(&mut vector_core::rail_layout::RailLayout) -> Result<(), String> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        if !self.live {
            if let Some(sm) = self.start.as_mut() {
                if let Err(e) = f(&mut sm.layout) {
                    self.show_toast(&e, cx);
                }
            }
            cx.notify();
            return;
        }
        let rx = backend::run(async move {
            vector_core::db::scoped(async move {
                use vector_core::synced_prefs::{self, Pref};
                if !synced_prefs::is_hydrated(Pref::Start) {
                    return Err(t::start_pins_syncing().to_string());
                }
                synced_prefs::edit_layout(Pref::Start, f).map(|(layout, _)| layout)
            })
            .await
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err(t::backend_stopped().into()));
            this.update(cx, |this, cx| {
                match result {
                    Ok(layout) => {
                        if let Some(sm) = this.start.as_mut() {
                            sm.layout = layout;
                        }
                    }
                    Err(e) => this.show_toast(&e, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Escape steps back one layer: the query, Add Pin, Accounts, a folder, then the menu.
    fn start_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sm) = self.start.as_mut() else {
            return;
        };
        if !sm.search.read(cx).text().is_empty() {
            let search = sm.search.clone();
            search.update(cx, |i, cx| i.clear(window, cx));
        } else if sm.adding || sm.picking {
            sm.adding = false;
            sm.picking = false;
        } else if sm.folder.is_some() {
            sm.folder = None;
        } else {
            self.start = None;
        }
        cx.notify();
    }

    /// Whether `key` is pinned, from the open menu or else the synced layout.
    pub(super) fn start_pinned(&self, key: &str) -> bool {
        match &self.start {
            Some(sm) => sm.pinned(key),
            None if self.live => crate::startmenu::layout_pins(&vector_core::synced_prefs::load_start(), key),
            None => false,
        }
    }

    fn start_pin(&mut self, key: String, cx: &mut Context<Self>) {
        let pinned = self.start_pinned(&key);
        self.start_edit(
            move |l| {
                if pinned {
                    vector_core::start_menu::unpin(l, &key);
                    Ok(())
                } else {
                    vector_core::start_menu::pin(l, &key).map(drop)
                }
            },
            cx,
        );
    }

    /// A place the Main Menu or the sidebar's tabs go to.
    fn nav_to(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        cx.hold_next_frame(OPEN_HOLD);
        let me = self.store.borrow().my_npub.clone();
        match id {
            "profile" => self.open_profile(me, cx),
            "chat" => {
                self.settings = None;
                self.profile = None;
                self.close_nexus(cx);
            }
            "bookmarks" => {
                self.settings = None;
                self.store.borrow_mut().ensure_dm(&me);
                self.open_chat(me.into(), window, cx);
            }
            "settings" => self.open_settings("appearance", window, cx),
            "miniapps" => self.show_nexus(None, window, cx),
            "switch" if self.switcher.is_some() => self.close_switcher(cx),
            "switch" => {
                self.switcher_up = true;
                self.open_switcher(cx);
            }
            "status" => self.open_status(window, cx),
            _ => {}
        }
        cx.notify();
    }

    fn on_start(
        &mut self,
        act: crate::startmenu::Act,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::startmenu::Act;
        let Some(sm) = self.start.as_mut() else {
            return;
        };
        cx.notify();
        match act {
            Act::Close => self.start = None,
            Act::View(list) => {
                sm.list = list;
                backend::device::set("start_view", if list { "list" } else { "grid" });
            }
            Act::Folder(id) => sm.folder = id,
            Act::Mute | Act::Deafen => {
                let m = sm.mic;
                sm.mic = match act {
                    // Unmuting while deafened hears again too, as in a call.
                    Act::Mute if m.deafened => vector_core::calls::settings::MicState {
                        muted: false,
                        deafened: false,
                    },
                    Act::Mute => vector_core::calls::settings::MicState {
                        muted: !m.muted,
                        deafened: false,
                    },
                    _ => vector_core::calls::settings::MicState {
                        muted: m.muted,
                        deafened: !m.deafened,
                    },
                };
                if self.live {
                    let next = sm.mic;
                    let _ = backend::run(async move {
                        vector_core::db::scoped(async move {
                            vector_core::calls::settings::remember_mic(next)
                        })
                        .await
                    });
                }
            }
            Act::Devices(kind, at) => {
                let devices = if self.live {
                    backend::mic::devices()
                } else {
                    backend::mic::DeviceList {
                        inputs: vec!["Built-in Microphone".into(), "USB Headset".into()], // i18n-exempt: fixture
                        outputs: vec!["Built-in Speakers".into(), "USB Headset".into()], // i18n-exempt: fixture
                        default_input: "Built-in Microphone".into(), // i18n-exempt: fixture
                        default_output: "Built-in Speakers".into(), // i18n-exempt: fixture
                        prefs: Default::default(),
                    }
                };
                let (names, fallback, current) = if kind == "input" {
                    (
                        devices.inputs,
                        devices.default_input,
                        devices.prefs.input.clone(),
                    )
                } else {
                    (
                        devices.outputs,
                        devices.default_output,
                        devices.prefs.output.clone(),
                    )
                };
                let mut items = vec![kit::MenuItem {
                    label: if fallback.is_empty() {
                        t::settings_device_system_default()
                    } else {
                        t::settings_device_system_default_named(fallback.as_str())
                    },
                    icon: None,
                    checked: current.is_none(),
                    ..Default::default()
                }];
                let mut acts = vec![MenuAct::Device(kind, None, devices.prefs.clone())];
                for name in names {
                    items.push(kit::MenuItem {
                        label: name.clone().into(),
                        icon: None,
                        checked: current.as_ref() == Some(&name),
                        ..Default::default()
                    });
                    acts.push(MenuAct::Device(kind, Some(name), devices.prefs.clone()));
                }
                self.menu = Some((at, items, acts));
            }
            Act::Menu(at, key, folder) => {
                let in_folder = sm.folder.clone();
                let (items, acts): (Vec<_>, Vec<_>) = match (key, folder) {
                    (_, Some(id)) => vec![
                        (
                            kit::MenuItem::new(t::start_open(), "folder"),
                            MenuAct::StartFolder(id.clone()),
                        ),
                        (
                            kit::MenuItem::new(t::dialog_rename(), "edit"),
                            MenuAct::StartRename(id.clone()),
                        ),
                        (
                            kit::MenuItem::new(t::start_ungroup(), "grid-fill"),
                            MenuAct::StartUngroup(id),
                        ),
                    ]
                    .into_iter()
                    .unzip(),
                    (Some(key), None) => {
                        let mut rows = Vec::new();
                        if let Some(app) = key.strip_prefix("app/") {
                            rows.push((kit::MenuItem::new(t::start_details(), "info"), MenuAct::StartDetails(app.to_string())));
                        }
                        if in_folder.is_some() {
                            rows.push((
                                kit::MenuItem::new(t::start_move_out(), "chevron-left"),
                                MenuAct::StartMoveOut(key.clone()),
                            ));
                        }
                        if let Some(link) = start_key_link(&key) {
                            rows.push((kit::MenuItem::new(t::start_copy_link(), "share"), MenuAct::StartCopyLink(link)));
                        }
                        rows.push((
                            kit::MenuItem::new(t::start_unpin(), "pin").danger(),
                            MenuAct::StartUnpin(key),
                        ));
                        rows.into_iter().unzip()
                    }
                    _ => return,
                };
                self.menu = Some((at, items, acts));
            }
            Act::AddPin => {
                sm.adding = true;
                sm.selected = 0;
            }
            Act::Back => {
                sm.adding = false;
                sm.picking = false;
                sm.selected = 0;
                let search = sm.search.clone();
                search.update(cx, |i, cx| i.clear(window, cx));
            }
            Act::Hover(ix) => sm.selected = ix,
            Act::Step(d) => {
                let query = sm.search.read(cx).text().to_string();
                if query.trim().is_empty() && !sm.adding {
                    return;
                }
                let n = crate::startmenu::hits(sm, &self.store.borrow(), &query).len();
                if n > 0 {
                    sm.selected = (sm.selected as i32 + d).rem_euclid(n as i32) as usize;
                    sm.reveal.set(true);
                }
            }
            Act::Pick(ix) => {
                let query = sm.search.read(cx).text().to_string();
                if query.trim().is_empty() && !sm.adding {
                    return;
                }
                let hits = crate::startmenu::hits(sm, &self.store.borrow(), &query);
                let Some(hit) = hits.into_iter().nth(ix) else {
                    return;
                };
                match (sm.adding, hit.key, hit.nav) {
                    (true, Some(key), _) => self.start_pin(key, cx),
                    (_, Some(key), _)
                        if key.starts_with("dm/")
                            && sm.search.read(cx).text().trim().starts_with("npub1") =>
                    {
                        self.start = None;
                        self.open_profile(key[3..].to_string(), cx);
                    }
                    (_, Some(key), _) => self.on_start(Act::Open(key), window, cx),
                    (_, None, Some(nav)) => self.on_start(Act::Nav(nav), window, cx),
                    _ => {}
                }
            }
            Act::Pin(key) => self.start_pin(key, cx),
            Act::Drop(source, target) => self.start_edit(
                move |l| l.apply_drop(&source, &target, &vector_core::rail_layout::new_folder_id()),
                cx,
            ),
            Act::Switch(npub) => {
                self.start = None;
                self.on_switcher(crate::switcher::Act::Pick(npub), window, cx);
            }
            Act::AddAccount => {
                self.start = None;
                self.on_switcher(crate::switcher::Act::Add, window, cx);
            }
            Act::Nav("accounts") => {
                if sm.accounts.len() > 1 {
                    sm.picking = true;
                    sm.adding = false;
                    let search = sm.search.clone();
                    search.update(cx, |i, cx| i.clear(window, cx));
                } else {
                    self.start = None;
                    self.on_switcher(crate::switcher::Act::Add, window, cx);
                }
            }
            Act::Nav(id) => {
                self.start = None;
                self.nav_to(id, window, cx);
            }
            Act::SearchNexus(query) => {
                self.start = None;
                self.show_nexus(None, window, cx);
                if let Some(n) = self.nexus.as_ref() {
                    n.search.update(cx, |i, cx| i.set_text(&query, cx));
                }
            }
            Act::Open(key) => {
                self.start = None;
                let parts: Vec<&str> = key.split('/').collect();
                match parts.as_slice() {
                    ["dm", npub] => {
                        self.settings = None;
                        self.store.borrow_mut().ensure_dm(npub);
                        self.open_chat(npub.to_string().into(), window, cx);
                    }
                    ["settings", rest @ ..] => {
                        let cats = crate::settings::categories(&crate::settings::Offers {
                            voice: self.live || std::env::var_os("VECTOR_TRANSCRIPT").is_some(),
                            routing: true,
                            updates: crate::settings::UPDATES,
                        });
                        let cat = rest
                            .first()
                            .and_then(|id| cats.iter().find(|c| c.id == *id))
                            .map(|c| c.id)
                            .unwrap_or("appearance");
                        self.open_settings(cat, window, cx);
                    }
                    ["requests"] => {
                        self.settings = None;
                        self.profile = None;
                        self.requests_tab = true;
                    }
                    ["nexus"] => self.show_nexus(None, window, cx),
                    ["app", id] => self.open_app_pin(id.to_string(), window, cx),
                    ["c", id, rest @ ..] if self.store.borrow().community(id).is_some() => {
                        self.open_community(id.to_string(), window, cx);
                        if let Some(ch) = rest.first() {
                            self.open_channel(ch.to_string(), window, cx);
                        }
                    }
                    ["c", ..] => self.show_toast(&t::start_not_member(), cx),
                    _ => self.show_toast(&t::start_unsupported(), cx),
                }
            }
        }
    }

    /// `#ws-list-resize`: drag the list pane's trailing edge; a double-click restores the default.
    fn list_resizer(&self, rail: f32, list: f32, cx: &mut Context<Self>) -> impl IntoElement {
        use gpui::{Bounds, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, canvas, point, size};
        let (app, drag) = (cx.entity().downgrade(), self.list_drag.clone());
        let hot = Rc::new(Cell::new(false));
        div()
            .id("ws-list-resize")
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(rail + list - 6.))
            .w(px(11.))
            .tip(t::start_resize_tip())
            .child(
                canvas(
                    |b, window, _| window.insert_hitbox(b, gpui::HitboxBehavior::BlockMouse),
                    move |b: Bounds<Pixels>, hitbox, window, _| {
                        let lit = drag.get().is_some() || hitbox.is_hovered(window);
                        hot.set(hitbox.is_hovered(window));
                        if lit {
                            let line = Bounds::new(point(b.origin.x + px(5.), b.origin.y), size(px(1.), b.size.height));
                            window.paint_quad(gpui::fill(line, c(ACCENT).opacity(0.7)));
                        }
                        window.set_cursor_style(gpui::CursorStyle::ResizeColumn, &hitbox);
                        if drag.get().is_some() {
                            window.set_window_cursor_style(gpui::CursorStyle::ResizeColumn);
                        }
                        {
                            let (app, drag, hitbox) = (app.clone(), drag.clone(), hitbox.clone());
                            window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                                if !phase.bubble() || e.button != gpui::MouseButton::Left || !hitbox.is_hovered(window) {
                                    return;
                                }
                                if e.click_count >= 2 {
                                    drag.set(None);
                                    app.update(cx, |app, cx| {
                                        app.list_pref = LIST_W_DEFAULT;
                                        backend::device::set("ws_list_width", "");
                                        cx.notify();
                                    })
                                    .ok();
                                } else {
                                    drag.set(Some((f32::from(e.position.x), list)));
                                    window.refresh();
                                }
                                cx.stop_propagation();
                            });
                        }
                        {
                            let (app, drag, hot, hitbox) = (app.clone(), drag.clone(), hot.clone(), hitbox.clone());
                            window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                                if !phase.bubble() {
                                    return;
                                }
                                let Some((x0, w0)) = drag.get() else {
                                    if hot.get() != hitbox.is_hovered(window) {
                                        window.refresh();
                                    }
                                    return;
                                };
                                // Mirrored, the list sits right of its handle: dragging left widens it.
                                let dx = f32::from(e.position.x) - x0;
                                let want = if gpui::layout_rtl() { w0 - dx } else { w0 + dx };
                                app.update(cx, |app, cx| {
                                    app.list_pref = want;
                                    cx.notify();
                                })
                                .ok();
                            });
                        }
                        let app = app.clone();
                        let drag = drag.clone();
                        window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                            if !phase.bubble() || drag.take().is_none() {
                                return;
                            }
                            app.update(cx, |app, cx| {
                                let w = clamp_list_w(app.list_pref, app.vw, app.rail_mode(window).width());
                                app.list_pref = w;
                                backend::device::set("ws_list_width", w.to_string());
                                cx.notify();
                            })
                            .ok();
                        });
                    },
                )
                .size_full(),
            )
    }

    fn rail_mode(&self, window: &Window) -> RailMode {
        let locked = f32::from(window.viewport_size().width) < RAIL_AUTO_COLLAPSE_W;
        RailMode {
            collapsed: self.rail_pref || locked,
            locked,
        }
    }

    fn set_updates(&mut self, f: impl FnOnce(&mut crate::settings::Updates)) {
        f(&mut self.updates);
        if let Some(s) = self.settings.as_mut() {
            s.updates = self.updates.clone();
        }
    }

    /// A silent check only ever announces a find; a manual one says how it went.
    fn download_update(&mut self, asset: backend::install::Asset, cx: &mut Context<Self>) {
        use crate::settings::UpdPhase;
        self.set_updates(|u| u.phase = UpdPhase::Downloading(0));
        let (tx, mut pct) = futures::channel::mpsc::unbounded::<u8>();
        let rx = backend::run(backend::install::download(asset, move |got, total| {
            if total > 0 {
                let _ = tx.unbounded_send((got * 100 / total).min(100) as u8);
            }
        }));
        cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while let Some(p) = pct.next().await {
                let going = this
                    .update(cx, |this, cx| {
                        let going = matches!(this.updates.phase, UpdPhase::Downloading(_));
                        if going {
                            this.set_updates(|u| u.phase = UpdPhase::Downloading(p));
                            cx.notify();
                        }
                        going
                    })
                    .unwrap_or(false);
                if !going {
                    break;
                }
            }
            let res = rx.await.unwrap_or_else(|_| Err(t::settings_update_download_stopped().into()));
            this.update(cx, |this, cx| {
                match res {
                    Ok(path) => {
                        this.update_bundle = Some(path);
                        this.set_updates(|u| u.phase = UpdPhase::Ready);
                        // Android's own installer asks next, so nothing waits on a second tap.
                        if cfg!(target_os = "android") {
                            this.restart_update(cx);
                        }
                    }
                    Err(e) => this.set_updates(|u| u.phase = UpdPhase::Error(e)),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// The verified bundle into place, then this copy makes way for it.
    fn restart_update(&mut self, cx: &mut Context<Self>) {
        use crate::settings::UpdPhase;
        use backend::install::Installed;
        let Some(bundle) = self.update_bundle.clone() else { return };
        if self.updates.phase == UpdPhase::Installing {
            return;
        }
        self.set_updates(|u| u.phase = UpdPhase::Installing);
        // Unpacking a bundle or reading an APK's certificate takes a while.
        let rx = backend::run(async move {
            vector_core::rt::spawn_blocking(move || {
                backend::install::install(&bundle).and_then(|done| match done {
                    Installed::Restart => backend::install::relaunch().map(|()| None),
                    Installed::Handed(note) => Ok(Some(note)),
                })
            })
            .await
            .map_err(|e| e.to_string())?
        });
        cx.spawn(async move |this, cx| {
            let out = rx.await.unwrap_or_else(|_| Err(t::settings_update_download_stopped().into()));
            this.update(cx, |this, cx| {
                match out {
                    Ok(None) => cx.quit(),
                    Ok(Some(note)) => this.set_updates(|u| {
                        u.phase = UpdPhase::Ready;
                        u.note = Some(note);
                    }),
                    Err(e) => {
                        this.update_bundle = None;
                        this.set_updates(|u| u.phase = UpdPhase::Error(e));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn check_updates(&mut self, silent: bool, cx: &mut Context<Self>) {
        if !crate::settings::UPDATES {
            return;
        }
        use crate::settings::UpdPhase;
        if matches!(self.updates.phase, UpdPhase::Checking | UpdPhase::Downloading(_) | UpdPhase::Ready | UpdPhase::Installing) {
            return;
        }
        if !silent {
            self.set_updates(|u| {
                u.phase = UpdPhase::Checking;
                u.latest = false;
            });
            cx.notify();
        }
        let beta = self.updates.beta;
        let rx = backend::run(async move { backend::updates::check(beta).await });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t::settings_update_check_failed().into()));
            let settled = this
                .update(cx, |this, cx| {
                    cx.notify();
                    if this.updates.beta != beta {
                        return None;
                    }
                    match result {
                        Ok(Some(release)) => {
                            this.update_url = Some(backend::updates::release_page(release.version));
                            this.update_asset = release.asset;
                            this.set_updates(|u| {
                                u.phase = UpdPhase::Available;
                                u.latest = false;
                                u.found = Some((release.version.display(), release.notes));
                            });
                            None
                        }
                        Ok(None) if !silent => {
                            this.set_updates(|u| {
                                u.phase = UpdPhase::NoUpdates;
                                u.latest = true;
                            });
                            Some((UpdPhase::NoUpdates, 3000))
                        }
                        Err(e) if !silent => {
                            this.set_updates(|u| u.phase = UpdPhase::Error(e.clone()));
                            Some((UpdPhase::Error(e), 5000))
                        }
                        _ => None,
                    }
                })
                .ok()
                .flatten();
            let Some((phase, ms)) = settled else { return };
            cx.background_executor()
                .timer(std::time::Duration::from_millis(ms))
                .await;
            this.update(cx, |this, cx| {
                if this.updates.phase == phase {
                    this.set_updates(|u| u.phase = UpdPhase::Idle);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Find the account on disk and open it, or ask how to.
    fn probe(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let probe = backend::run(async { account::boot() });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(info) = probe.await else { return };
            this.update_in(cx, |this, window, cx| {
                if let Some(block) = &info.downgrade {
                    this.downgrade = Some(crate::downgrade::versions(block));
                    return cx.notify();
                }
                match (&info.account, info.encrypted) {
                    (Some(_), false) => this.unlock_plain(window, cx),
                    (Some(_), true) => {
                        this.show_login(Some(info.security_type.as_str()), window, cx)
                    }
                    (None, _) => this.show_login(None, window, cx),
                }
                if let Some(e) = info.load_error {
                    this.notice(&t::login_loading_error(), kit::escape(&e).into(), cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Start over on whichever account boot now finds, as a fresh launch would.
    fn reboot(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        crate::golinks::forget_all();
        let mut fresh = Self::base(Store::live(), true, window, cx);
        fresh.screen = Screen::Booting(web_time::Instant::now());
        *self = fresh;
        self.probe(window, cx);
        cx.notify();
    }

    fn show_login(&mut self, unlock: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.new(|cx| LoginView::new(unlock, window, cx));
        self.attach_login(view.clone(), cx, window);
        if !self.live {
            let rows = self.fixture_accounts();
            let me = self.store.borrow().my_npub.clone();
            let open = std::env::var("VECTOR_LOGIN").is_ok_and(|m| m == "picker");
            view.update(cx, |v, cx| v.set_accounts(rows, Some(me), open, cx));
            return;
        }
        let rx = backend::run(async {
            (
                account::accounts(),
                vector_core::db::read_active_account_file().ok().flatten(),
            )
        });
        cx.spawn(async move |_, cx| {
            let Ok((accounts, active)) = rx.await else {
                return;
            };
            let rows = accounts
                .into_iter()
                .map(|a| crate::switcher::Row {
                    npub: a.npub,
                    name: a.name,
                    avatar: a.avatar.map(Into::into),
                })
                .collect();
            view.update(cx, |v, cx| v.set_accounts(rows, active, false, cx));
        })
        .detach();
    }

    fn attach_login(
        &mut self,
        view: Entity<LoginView>,
        cx: &mut Context<Self>,
        window: &mut Window,
    ) {
        cx.subscribe_in(&view, window, |this, _, e: &LoggedIn, window, cx| {
            // A profile added over another account starts on a clean slate.
            if this.adding.take().is_some() {
                let mut fresh = Self::base(Store::live(), true, window, cx);
                fresh.screen = Screen::Booting(web_time::Instant::now());
                *this = fresh;
            }
            this.logged_in(e.npub.clone(), window, cx)
        })
        .detach();
        cx.subscribe_in(
            &view,
            window,
            |this, _, e: &crate::login::AddProfile, window, cx| this.on_add_profile(e, window, cx),
        )
        .detach();
        cx.subscribe(&view, |this, _, _: &crate::login::MethodInfo, cx| {
            let mut p = kit::Popup::notice(t::login_methods_title());
            p.icon = None;
            p.text = Some(t::login_methods_text());
            this.popup = Some((p, PopupAct::Notice));
            cx.notify();
        })
        .detach();
        cx.subscribe(&view, |this, _, _: &crate::login::OpenTransfer, cx| {
            this.security.update(cx, |f, cx| f.open_transfer(false, cx))
        })
        .detach();
        cx.subscribe_in(
            &view,
            window,
            |this, _, crate::login::PickAccount(npub), window, cx| {
                if !this.live {
                    return;
                }
                let rx = backend::run(account::switch(npub.clone()));
                cx.spawn_in(window, async move |this, cx| {
                    let result = rx.await.unwrap_or_else(|_| Err(t::backend_stopped().into()));
                    this.update_in(cx, |this, window, cx| match result {
                        Ok(()) => this.reboot(window, cx),
                        Err(e) => log::error!("account switch failed: {e}"),
                    })
                    .ok();
                })
                .detach();
            },
        )
        .detach();
        cx.subscribe_in(&view, window, |this, _, crate::login::ResetAccount(npub), window, cx| {
            if this.live && !npub.is_empty() {
                this.remove_account_or(npub.clone(), t::account_logout_failed(), window, cx);
            }
        })
        .detach();
        let fixture = (!self.live).then(|| self.store.borrow().fixture_net.as_ref().and_then(|n| n.get("view").cloned())).flatten();
        let live = self.live;
        view.update(cx, |v, cx| v.net_setup(live, fixture, cx));
        self.screen = Screen::Login(view);
        cx.notify();
    }

    /// Pair with this phone's signer app again, keeping the account's identity.
    fn reauthorize_nip55(&mut self, cx: &mut Context<Self>) {
        #[cfg(any(target_os = "android", target_family = "wasm"))]
        let rx = backend::run(backend::nip55::reauthorize());
        #[cfg(not(any(target_os = "android", target_family = "wasm")))]
        let rx = backend::run(async { Err::<(), String>(t::settings_signer_app_missing().into()) });
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err(t::backend_stopped().into()));
            this.update(cx, |this, cx| {
                let installed = backend::nip55::installed();
                if let Some((_, dot)) = this.settings.as_mut().and_then(|s| s.signer.as_mut()) {
                    *dot = if installed { "online" } else { "offline" };
                }
                match result {
                    Ok(()) => this.toast = Some((t::settings_signer_reauthorized(), web_time::Instant::now())),
                    Err(e) => this.popup = Some((kit::Popup::notice(e), PopupAct::Notice)),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The signer form over the app, re-pairing this account's signer in place.
    fn open_reauth(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.new(|cx| LoginView::new(None, window, cx));
        cx.subscribe_in(&view, window, |this, _, _: &ReauthClosed, _, cx| {
            this.reauth = None;
            if let Some(s) = this.settings.as_mut()
                && let Some((_, dot)) = s.signer.as_mut()
            {
                *dot = vector_core::bunker_state().as_label();
            }
            cx.notify();
        })
        .detach();
        view.update(cx, |v, cx| v.start_reauth(false, window, cx));
        self.reauth = Some(view);
        cx.notify();
    }

    /// The signer asks for a page to approve on. Only http(s), and off Clearnet only once
    /// confirmed, since the browser loads it outside the account's network.
    /// A link card's video or track, in the player window.
    fn play_link(&mut self, msg: String, p: crate::linkcard::Play, cx: &mut Context<Self>) {
        let audio = p.provider == "soundcloud";
        let title = p.title.clone();
        let fetch = async move {
            vector_media::players::player_url(p.provider.to_string(), p.id, (p.start > 0).then_some(p.start)).await
        };
        let rx = if self.live {
            backend::run(fetch)
        } else {
            // Fixtures have no backend: the loopback page is served from the shell's runtime.
            let (tx, rx) = futures::channel::oneshot::channel();
            // spawn-detached: serves a public player page; owns no account state.
            tauri::async_runtime::spawn(async move {
                let _ = tx.send(fetch.await);
            });
            rx
        };
        cx.spawn(async move |this, cx| {
            let Ok(got) = rx.await else { return };
            this.update(cx, |this, cx| match got.and_then(|url| crate::miniapp::play(msg, title, url, audio)) {
                Ok(()) => {}
                Err(e) => this.show_toast(&e, cx),
            })
            .ok();
        })
        .detach();
    }

    fn signer_asks_to_open(&mut self, url: &str, cx: &mut Context<Self>) {
        let Ok(parsed) = url::Url::parse(url) else { return };
        if !matches!(parsed.scheme(), "http" | "https") {
            return;
        }
        let target = parsed.to_string();
        let off_clearnet = vector_core::transport::preference().is_some_and(|k| k != vector_core::transport::Kind::Clearnet);
        if !off_clearnet {
            return cx.open_url(&target);
        }
        let mut popup = kit::Popup::notice(t::login_signer_open_title());
        popup.icon = None;
        popup.text = Some(t::login_signer_open_text(kit::escape(&target)));
        popup.confirm = t::dialog_open();
        popup.cancel = Some(t::dialog_cancel());
        self.popup = Some((popup, PopupAct::OpenWeb(target)));
        cx.notify();
    }

    /// An account kept without encryption opens straight away.
    fn unlock_plain(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rx = backend::run(async {
            let npub = account::unlock(None).await?;
            account::connect().await;
            Ok::<_, String>(npub)
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err(t::backend_stopped().into()));
            this.update_in(cx, |this, window, cx| match result {
                Ok(npub) => this.logged_in(npub, window, cx),
                Err(e) => {
                    log::error!("unlock failed: {e}");
                    this.show_login(None, window, cx);
                    if let Screen::Login(view) = &this.screen {
                        view.clone().update(cx, |v, cx| v.offer_reauth(&e, cx));
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    /// How far the post-login entrance has come: the rail's fade (`.fadein-anim`, 0.25 s) and the
    /// chat list's rise (`.intro-anim`, 0.5 s), each eased.
    fn intro_ease(&self) -> (f32, f32) {
        let t = self.intro.map_or(1., |at| at.elapsed().as_secs_f32());
        (
            kit::bezier(0.46, 0.03, 0.52, 0.96)((t / 0.25).min(1.)),
            kit::bezier(0.25, 0.1, 0.25, 1.)((t / 0.5).min(1.)),
        )
    }

    fn logged_in(&mut self, npub: String, window: &mut Window, cx: &mut Context<Self>) {
        self.store.borrow_mut().my_npub = npub;
        self.start_autolock(window, cx);
        if let Screen::Login(view) = std::mem::replace(&mut self.screen, Screen::Main) {
            self.login_out = Some((view, web_time::Instant::now()));
        }
        self.booted = !self.live;
        self.login_at = web_time::Instant::now();
        self.intro = None;
        self.share_arrived(cx);
        if let Some(v) = self.net_initial() {
            self.on_transport_view(v, cx);
        }
        self.syncing = true;
        self.check_old_wallet(cx);
        #[cfg(target_family = "wasm")]
        backend::mark_signed_in();
        #[cfg(target_family = "wasm")]
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(3)).await;
            this.update(cx, |this, cx| {
                if this.popup.is_none() && backend::notify::web_offer_due() {
                    if backend::push::status() == Some(backend::push::Push::Off) {
                        let mut p = kit::Popup::notice(t::settings_push_offer_title());
                        p.text = Some(t::settings_push_offer_text());
                        p.icon = Some("icons/vector_bell.svg");
                        p.confirm = t::settings_push_allow();
                        p.cancel = Some(t::settings_push_not_now());
                        this.popup = Some((p, PopupAct::Push));
                        cx.notify();
                        return;
                    }
                    let mut popup = kit::Popup::notice(t::settings_page_notifications());
                    popup.text = Some(t::notify_web_offer_text());
                    popup.confirm = t::notify_web_allow();
                    popup.cancel = Some(t::dialog_cancel());
                    this.popup = Some((popup, PopupAct::WebNotifications));
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
        #[cfg(target_family = "wasm")]
        let _ = backend::run(backend::push::signed_in());
        let _ = backend::run(async {
            sync::fetch_messages(true).await;
            sync::notifs();
            backend::selfsync::start();
        });
        let rx = backend::run(async {
            let themed = crate::theme::set_theme(&backend::prefs::sql("theme").unwrap_or_default());
            let early = backend::prefs::sql_bools(&[("strip_tracking", true), ("display_image_types", false), ("autocorrect", true)]);
            crate::untrack::set_enabled(early[0]);
            let b = backend::prefs::sql_bools(&[
                ("web_previews", true),
                ("emoticon_suggestions", true),
                ("time_suggestions", true),
                ("chat_bg_enabled", true),
                ("floating_player", true),
            ]);
            (
                (backend::prefs::auto_download(), early[1], early[2]),
                b[0],
                (b[1], b[2], b[3], b[4]),
                (backend::actions::emoji_usage(), backend::prefs::synced_settings()),
                themed,
            )
        });
        cx.spawn(async move |this, cx| {
            let Ok((((on, limit), image_types, autocorrect), previews, (emoticons, times, chat_bg, floating), (used, synced), themed)) = rx.await else {
                return;
            };
            if themed {
                cx.update(|cx| cx.refresh_windows());
            }
            this.update(cx, |this, cx| {
                let mut media = this.media.borrow_mut();
                media.auto_download = crate::media::AutoDownload { on, limit };
                media.web_previews_off = !previews;
                media.image_types = image_types;
                drop(media);
                this.input.update(cx, |t, _| t.set_autocorrect(autocorrect));
                this.emoticons = emoticons;
                this.time_suggestions = times;
                this.chat_bg = chat_bg;
                this.popout.enabled = floating;
                this.store.borrow_mut().streamer.set(&synced.streamer);
                this.store.borrow_mut().players_off = synced.players_off;
                this.emoji_picker.update(cx, |p, cx| p.set_usage(used, cx));
            })
            .ok();
        })
        .detach();
        self.reload_subscribed_packs(cx);
        cx.notify();
    }

    /// One recount at a time: asks that arrive while one runs become a single recount after it,
    /// as each reads every chat's unread from the database.
    fn refresh_unread(&mut self, cx: &mut Context<Self>) {
        if self.unread_running {
            self.unread_again = true;
            return;
        }
        self.unread_running = true;
        let rx = backend::run(messaging::unread_counts());
        cx.spawn(async move |this, cx| {
            let counts = rx.await.ok();
            this.update(cx, |this, cx| {
                this.unread_running = false;
                if let Some(counts) = counts {
                    this.store.borrow_mut().unread = Some(counts);
                    cx.notify();
                }
                if std::mem::take(&mut this.unread_again) {
                    this.refresh_unread(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn set_typing(&mut self, chat: &str, typers: Vec<String>, cx: &mut Context<Self>) {
        let mut store = self.store.borrow_mut();
        let now = store.now_ms();
        let showing = store.typing.get(chat).is_some_and(|(who, at)| *who == typers && now.saturating_sub(*at) <= data::TYPING_TTL_MS);
        store.typing.insert(chat.to_string(), (typers, now));
        drop(store);
        // A renewal changes nothing on screen; the strip's own wake finds it renewed.
        if showing {
            return;
        }
        // Shown only by the open chat's strip and the chat list's previews.
        if self.open.as_deref() == Some(chat) {
            crate::pane::notify(&self.panes.chat, cx);
        }
        self.notify_side(cx);
    }

    fn on_event(&mut self, ev: UiEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.apply_event(ev, window, cx);
        self.sync_request_mutuals(cx);
    }

    /// Events in arrival order until the slice is spent; the rest wait for the next one.
    fn on_events(&mut self, held: &mut std::collections::VecDeque<UiEvent>, window: &mut Window, cx: &mut Context<Self>) {
        const SLICE: std::time::Duration = std::time::Duration::from_millis(4);
        let began = web_time::Instant::now();
        while let Some(ev) = held.pop_front() {
            self.apply_event(ev, window, cx);
            if began.elapsed() >= SLICE {
                break;
            }
        }
        self.sync_request_mutuals(cx);
    }

    fn apply_event(&mut self, ev: UiEvent, window: &mut Window, cx: &mut Context<Self>) {
        let census = gpui::redraw_census::on().then(|| match &ev {
            UiEvent::Core(name, _) => name.clone(),
            UiEvent::Booted(_) => "booted".to_string(),
        });
        match ev {
            UiEvent::Booted(boot) => {
                if let Some(state) = backend::calls::status() {
                    self.call.apply_state(&state);
                    self.call_started(cx);
                }
                {
                    let mut store = self.store.borrow_mut();
                    store.my_npub = boot.npub;
                    *store.profiles.edit() = boot
                        .profiles
                        .into_iter()
                        .map(|p| (p.id.clone(), Box::new(crate::data::UiProfile::from(p))))
                        .collect();
                    *store.chats.edit() = boot.chats;
                    store.resort();
                    *store.communities.edit() = boot.communities.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect();
                    store.hidden_banners = boot.hidden_banners;
                    store.art.extend(boot.art);
                }
                self.booted = true;
                // The first paint after login shows the rail's icons it already has on disk.
                cx.hold_next_frame(OPEN_HOLD);
                self.load_chatlist_prefs();
                self.load_rail();
                self.load_voice_calls(cx);
                self.refresh_unread(cx);
                self.resolve_art(None, cx);
                self.prefetch_banners(cx);
                self.prefetch_rosters(cx);
                self.reload_invites(cx);
            }
            UiEvent::Core(name, payload) => self.on_core_event(&name, payload, window, cx),
        }
        if !std::mem::take(&mut self.scoped) {
            if let Some(name) = census {
                *self.full_redraw_events.entry(name).or_default() += 1;
            }
            cx.notify();
        }
    }

    /// The chat list or Community sidebar. Where its pane isn't drawn (phone width, Settings,
    /// the app hub) the root draws what the change shows in.
    fn log_memory(&self) {
        let m = crate::memprobe::mem();
        let f = |k: &str| m.get(k).and_then(serde_json::Value::as_f64).unwrap_or(0.);
        let store = self.store.borrow();
        let messages: usize = store.chats.iter().map(|c| c.messages.len()).sum();
        let media = self.media.borrow();
        vector_core::log_net_fail!(
            "[mem-probe] footprint {:.0} MB (peak {:.0}) internal {:.0} graphics {:.0} purgeable {:.0} malloc {:.0} sqlite {:.1} gpu atlas {:.1} instances {:.1} paths {:.1} media {:.1} videos {:.1} | chats {} messages {} profiles {} communities {}", // i18n-exempt: log line
            f("footprint"), f("footprint_peak"), f("internal"), f("graphics"), f("purgeable_nonvolatile"), f("malloc_in_use"), f("sqlite_used"),
            f("gpu_atlas"), f("gpu_instances"), f("gpu_paths"),
            media.decoded_bytes() as f64 / 1048576., media.videos.held() as f64 / 1048576.,
            store.chats.len(), messages, store.profiles.len(), store.communities.len(),
        );
    }

    /// A digest of every chat's list time label as it reads now.
    fn list_time_labels(&self) -> u64 {
        let store = self.store.borrow();
        let now = store.now_ms();
        store.chats.iter().fold(0xcbf29ce484222325u64, |h, chat| {
            let (unit, n) = data::ago_unit(now, chat.messages.last().map_or(0, |m| m.at));
            (h ^ (u64::from(unit) << 56 | n)).wrapping_mul(0x100000001b3)
        })
    }

    pub(super) fn notify_side(&mut self, cx: &mut Context<Self>) {
        if self.is_slim || self.settings.is_some() || self.nexus.is_some() {
            cx.notify();
        } else {
            crate::pane::notify(&self.panes.side, cx);
            crate::pane::notify_keyed(&self.panes.rail, cx);
        }
    }

    /// Transfers show only in message rows (and what draws over them).
    fn notify_timeline(&mut self, cx: &mut Context<Self>) {
        crate::pane::notify(&self.panes.timeline, cx);
        self.scoped = true;
    }

    /// Redraw the side pane, plus the open chat's when `chat` is it.
    fn notify_chat(&mut self, chat: &str, cx: &mut Context<Self>) {
        if self.open.as_deref() == Some(chat) {
            crate::pane::notify(&self.panes.chat, cx);
            crate::pane::notify(&self.panes.timeline, cx);
        }
        self.notify_side(cx);
        self.scoped = true;
    }

    /// Someone else's profile changed: every pane that can show them, and the timeline only
    /// when they wrote or are named in what it holds.
    fn notify_profile(&mut self, in_timeline: bool, cx: &mut Context<Self>) {
        crate::pane::notify(&self.panes.chrome, cx);
        crate::pane::notify(&self.panes.chat, cx);
        crate::pane::notify(&self.panes.members, cx);
        if in_timeline {
            crate::pane::notify(&self.panes.timeline, cx);
        }
        self.notify_side(cx);
        self.scoped = true;
    }

    /// Notify When Closed on or off; an endpoint arrives later as `push_state`.
    #[cfg(any(target_os = "android", target_family = "wasm"))]
    fn set_push(&mut self, on: bool, cx: &mut Context<Self>) {
        if let Some(s) = self.settings.as_mut() {
            s.push = Some(backend::push::Push::Busy);
        }
        #[cfg(target_os = "android")]
        let rx = backend::run(async move {
            if on { backend::push::enable() } else { backend::push::disable().await }
        });
        #[cfg(target_family = "wasm")]
        let rx = {
            let enabling = on.then(backend::push::enable);
            backend::run(async move {
                match enabling {
                    Some(f) => f.await,
                    None => backend::push::disable().await,
                }
            })
        };
        cx.spawn(async move |this, cx| {
            let out = rx.await.unwrap_or(Ok(()));
            this.update(cx, |this, cx| {
                if let Err(e) = out {
                    let mut p = kit::Popup::notice(t::settings_toggle_push());
                    p.text = Some(e.into());
                    this.popup = Some((p, PopupAct::Notice));
                }
                if let Some(s) = this.settings.as_mut() {
                    s.push = backend::push::status();
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn on_core_event(
        &mut self,
        name: &str,
        payload: Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let chat_id = payload
            .get("chat_id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        match name {
            "push_state" => {
                if let Some(s) = self.settings.as_mut() {
                    s.push = backend::push::status();
                }
                cx.notify();
            }
            "encryption_upgrading" => {
                if let Screen::Login(view) = &self.screen {
                    let n = |k| payload.get(k).and_then(Value::as_u64).unwrap_or(0);
                    let (total, completed) = (n("total"), n("completed"));
                    view.update(cx, |v, cx| v.upgrading(total, completed, cx));
                }
            }
            "bunker_state" => {
                let state = match payload.get("state").and_then(Value::as_str) {
                    Some("online") => "online",
                    Some("offline") => "offline",
                    Some("connecting") => "connecting",
                    _ => "idle",
                };
                if let Some((_, dot)) = self.settings.as_mut().and_then(|s| s.signer.as_mut()) {
                    *dot = state;
                }
                // Steady-state health only: pairing on the login screen reports its own status.
                match state {
                    "offline" if self.live && !self.signer_offline_told => {
                        self.signer_offline_told = true;
                        self.show_toast(&t::login_signer_offline(), cx);
                    }
                    "online" if self.live && self.signer_offline_told => {
                        self.signer_offline_told = false;
                        self.show_toast(&t::login_signer_online(), cx);
                    }
                    "offline" | "online" => {}
                    _ => self.signer_offline_told = false,
                }
            }
            "bunker_auth_url" => {
                if let Some(url) = payload.get("url").and_then(Value::as_str) {
                    self.signer_asks_to_open(url, cx);
                }
            }
            "webxdc_url_progress" => {
                let (Some(url), Some(pct)) = (payload.get("url").and_then(Value::as_str), payload.get("progress").and_then(Value::as_f64)) else { return };
                if let Some(t) = self.media.borrow_mut().transfers.get_mut(url) {
                    t.pct = Some(pct as f32);
                }
                self.refresh_rows(false);
            }
            "system_event" => {
                let Some(chat) = payload.get("conversation_id").and_then(Value::as_str) else { return };
                let Some(id) = payload.get("event_id").and_then(Value::as_str) else { return };
                let at = payload.get("created_at_ms").and_then(Value::as_u64).unwrap_or_else(|| self.store.borrow().now_ms());
                let line = data::SysLine {
                    id: id.to_string(),
                    at,
                    kind: payload.get("event_type").and_then(Value::as_u64).unwrap_or(255) as u8,
                    npub: payload.get("member_pubkey").and_then(Value::as_str).unwrap_or_default().to_string(),
                    via: payload
                        .get("invited_label")
                        .and_then(Value::as_str)
                        .filter(|l| !l.is_empty())
                        .zip(payload.get("invited_by").and_then(Value::as_str))
                        .map(|(l, by)| (l.to_string(), by.to_string())),
                };
                let vias = line.via.is_some();
                let added = self.store.borrow_mut().add_system(chat, line);
                if vias {
                    self.ensure_invite_sight(chat, cx);
                }
                if added && self.open.as_deref() == Some(chat) {
                    self.refresh_rows(true);
                }
                let community = self.store.borrow().community_of(chat).map(|c| c.community_id.clone());
                if let Some(cid) = community {
                    if self.community.as_ref().is_some_and(|v| v.id == cid) {
                        self.reload_roster(cid, cx);
                    }
                    self.reload_communities(cx);
                }
                cx.notify();
            }
            "typing-update" => {
                let Some(chat) = payload.get("conversation_id").and_then(Value::as_str) else { return };
                let typers: Vec<String> = payload.get("typers").and_then(Value::as_array).map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default();
                self.set_typing(chat, typers, cx);
                self.scoped = true;
            }
            "embed_video_progress" => {
                let (Some(url), Some(pct)) = (payload.get("url").and_then(Value::as_str), payload.get("progress").and_then(Value::as_i64)) else { return };
                let mut media = self.media.borrow_mut();
                if let Some(crate::embeds::VideoState::Loading(p)) = media.embed_videos.get_mut(url)
                    && *p != pct
                    && pct < 100
                {
                    *p = pct;
                    drop(media);
                    self.refresh_rows(false);
                }
            }
            "media_import_progress" => {
                let n = |k: &str| payload.get(k).and_then(Value::as_u64).unwrap_or(0);
                let plain = payload.get("plain").and_then(Value::as_bool).unwrap_or(false);
                if let Some(s) = self.settings.as_mut() {
                    s.moving = (n("done") < n("total")).then(|| (t::settings_storage_progress(n("done"), n("total")).to_string(), plain));
                    cx.notify();
                }
            }
            "communities_changed"
            | "community_refreshed"
            | "community_kicked"
            | "community_surfaced" => {
                let id = payload
                    .as_str()
                    .or_else(|| payload.get("community_id").and_then(Value::as_str))
                    .map(String::from);
                if let Some(open) = id.clone().filter(|i| self.live && self.community.as_ref().is_some_and(|v| &v.id == i)) {
                    self.reload_roster(open, cx);
                }
                if name == "community_refreshed" && let Some(cid) = id.clone() {
                    // Create Invites granted or revoked: the join lines show their links, or stop.
                    if self.store.borrow().invite_sight.contains_key(&cid) {
                        self.ask_invite_sight(cid, cx);
                    }
                    self.resolve_art(id, cx);
                }
                self.reload_communities(cx);
                // Everything above reads back later and redraws then, if it changed.
                self.scoped = *QUIET_REFRESH && self.live;
            }
            // Its Join/Leave lines moved channel or turned on or off: every channel re-reads them.
            "community_presence_lines" => {
                let Some(cid) = payload.get("community_id").and_then(Value::as_str) else { return };
                let open_here = {
                    let mut store = self.store.borrow_mut();
                    let channels: Vec<String> = store.community(cid).map(|c| c.channels.iter().map(|ch| ch.channel_id.clone()).collect()).unwrap_or_default();
                    for ch in &channels {
                        store.system.remove(ch);
                    }
                    self.open.as_deref().is_some_and(|o| channels.iter().any(|ch| ch == o))
                };
                if let Some(open) = self.open.clone().filter(|_| open_here && self.live) {
                    self.load_system(open.to_string(), cx);
                }
                self.refresh_rows(true);
            }
            "community_timeouts" => {
                if let Some(id) = payload.get("community_id").and_then(Value::as_str) {
                    self.refresh_timeouts(id, cx);
                }
            }
            "community_nicknames" if self.live => {
                if let Some(id) = payload.get("community_id").and_then(Value::as_str) {
                    let named = backend::community::nicknames(id);
                    self.store.borrow_mut().nicknames.edit().insert(id.to_string(), named);
                    self.refresh_rows(false);
                }
            }
            "community_invite_received" | "community_invites_purged" => self.reload_invites(cx),
            "emoji_packs_updated" => self.reload_subscribed_packs(cx),
            "pinned_chats_updated" | "archived_chats_updated" => self.chatlist_event(name, &payload, cx),
            "chat_muted" => {
                let muted = payload.get("value").and_then(Value::as_bool).unwrap_or(false);
                if let Some(chat) = self.store.borrow_mut().chat_mut(&chat_id) {
                    chat.muted = muted;
                }
            }
            "profile_nick_changed" => {
                let id = payload.get("profile_id").and_then(Value::as_str).unwrap_or_default();
                let nick = payload.get("value").and_then(Value::as_str).unwrap_or_default().to_string();
                if let Some(p) = self.store.borrow_mut().profiles.edit().get_mut(id) {
                    p.nickname = nick;
                }
            }
            "hidden_banners_updated" => {
                if let Some(ids) = payload.get("ids").and_then(|v| serde_json::from_value(v.clone()).ok()) {
                    self.store.borrow_mut().hidden_banners = ids;
                }
                self.prefetch_banners(cx);
            }
            "rail_layout_updated" => self.rail_event(&payload, cx),
            "voice_state" | "voice_levels" | "voice_presence" => self.voice_event(name, &payload, cx),
            "channel_purged" => {
                if let Some(ch) = payload.get("channel_id").and_then(Value::as_str) {
                    self.store.borrow_mut().chats.edit().retain(|c| c.id != ch);
                    self.history_done.remove(ch);
                    if self.open.as_deref() == Some(ch) {
                        self.open = None;
                        messaging::set_active_chat(None);
                    }
                    cx.notify();
                }
            }
            "community_banlist_changed" => {
                if let Some(cid) = payload.get("community_id").and_then(Value::as_str) {
                    self.reread_community(cid, cx);
                }
            }
            "call_mic_state" => {
                if let (Some(sm), Ok(mic)) = (self.start.as_mut(), serde_json::from_value(payload.clone())) {
                    sm.mic = mic;
                }
            }
            "community_pins_updated" => {
                if payload.get("channel_id").and_then(Value::as_str) == Some(self.pins.channel.as_str()) {
                    self.pins_refresh(cx);
                }
            }
            "start_layout_updated" => {
                if let (Some(sm), Ok(layout)) = (self.start.as_mut(), serde_json::from_value(payload.clone())) {
                    sm.layout = layout;
                }
            }
            "transfer_state" => self
                .security
                .update(cx, |f, cx| f.transfer_state(&payload, cx)),
            "mic_level" => {
                if let Some(a) = self
                    .settings
                    .as_mut()
                    .and_then(|s| s.audio.as_mut())
                    .filter(|a| a.testing)
                {
                    a.level = payload.get("mic").and_then(Value::as_f64).unwrap_or(0.) as f32;
                    crate::pane::notify(&self.panes.settings, cx);
                }
                self.scoped = true;
            }
            "call_state" => {
                self.call.apply_state(&payload);
                #[cfg(target_family = "wasm")]
                if self.call.phase == Some(crate::call::Phase::Ended) {
                    backend::calls::ended();
                }
                // A call coming in brings the window out of the tray, where it can be answered.
                if self.call.phase == Some(crate::call::Phase::Ringing) && !self.call.outgoing && window.is_window_hidden() {
                    crate::tray::show(window, cx);
                }
                self.answer_if_pending(cx);
                self.call_started(cx);
                self.sync_call_meter();
                // Once per call: it went ahead without a microphone, so say why it is muted.
                if self.call.mic_off
                    && self.call.phase == Some(crate::call::Phase::Active)
                    && self.call.id.is_some()
                    && self.call_mic_told != self.call.id
                {
                    self.call_mic_told = self.call.id.clone();
                    self.show_toast(&t::call_mic_denied_muted(), cx);
                }
            }
            "call_level" => {
                self.call.apply_level(&payload);
                self.sync_call_meter();
                // The glow and the panel's meter follow the level live; only Settings draws it.
                if self.settings.as_ref().is_some_and(|s| s.audio.is_some()) {
                    crate::pane::notify(&self.panes.chrome, cx);
                }
                if window.is_window_active() && !gpui::animations_asleep() {
                    self.arm_glows(window, cx);
                }
                self.scoped = true;
            }
            "call_stats" => {
                self.call.apply_stats(&payload);
                crate::pane::notify(&self.panes.chrome, cx);
                self.scoped = true;
            }
            "community_relay_move" => {
                if let Some(r) = self.rekey.as_mut() {
                    let pct = payload.get("pct").and_then(Value::as_f64).unwrap_or(0.) as f32;
                    let label = payload.get("label").and_then(Value::as_str).map(|l| crate::coretext::say(l).into_owned());
                    r.set(pct, label);
                }
            }
            "call_video_refused" => {
                use crate::callvideo::VideoKind;
                for (k, kind) in [VideoKind::Camera, VideoKind::Screen].into_iter().enumerate() {
                    self.video.stop(kind);
                    self.call.video_mine[k] = false;
                }
                self.show_toast(&t::call_no_video(), cx);
            }
            "audio_devices_changed" => self.reload_devices(cx),
            "share_received" => self.share_arrived(cx),
            "badge_tilt" => {
                if let (Some(card), Some((x, y))) = (self.badge_card.as_mut(), crate::tilt::current()) {
                    card.tilt = gpui::point(x, y);
                    cx.notify();
                }
            }
            "call_route" => {
                crate::pane::notify(&self.panes.chrome, cx);
                crate::pane::notify(&self.panes.chat, cx);
                self.notify_side(cx);
            }
            "player_refused" => {
                let msg = payload.get("msg").and_then(Value::as_str).unwrap_or_default().to_string();
                let why = match payload.get("code").and_then(Value::as_i64).unwrap_or(0) {
                    101 | 150 | 152 => t::embed_youtube_owner_only(),
                    100 => t::embed_youtube_removed(),
                    _ => t::embed_youtube_refused(),
                };
                self.store.borrow_mut().player_refused.insert(msg, why.into());
                cx.notify();
            }
            "player_browse" => {
                if let Some(url) = payload.as_str().filter(|u| u.starts_with("https://")) {
                    cx.open_url(url);
                }
            }
            "xdc_send_to_chat" => {
                window.activate_window();
                if let Some(chat) = payload.get("chat").and_then(Value::as_str).filter(|c| !c.is_empty()) {
                    self.open_chat(chat.to_string().into(), window, cx);
                }
                if self.open.is_none() {
                    return;
                }
                if let Some(text) = payload.get("text").and_then(Value::as_str) {
                    self.input.update(cx, |i, cx| i.set_text(text, cx));
                }
                if let Some(path) = payload.get("file").and_then(Value::as_str) {
                    self.stage_file(path.into(), window, cx);
                }
                window.focus(&self.input.focus_handle(cx), cx);
            }
            "xdc_import" => {
                let id = payload.get("id").and_then(Value::as_u64).unwrap_or(0);
                let filter = payload.get("filter");
                let exts: Vec<SharedString> = filter
                    .and_then(|f| f.get("extensions"))
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(Value::as_str).map(|e| SharedString::from(e.trim_start_matches('.').to_string())).collect())
                    .unwrap_or_default();
                let multiple = filter.and_then(|f| f.get("multiple")).and_then(Value::as_bool).unwrap_or(false);
                let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
                    files: true,
                    directories: false,
                    multiple,
                    filters: (!exts.is_empty()).then(|| vec![(t::picker_filter_files().into(), exts)]),
                    prompt: None,
                });
                cx.spawn(async move |_, cx| {
                    let paths = match rx.await {
                        Ok(Ok(Some(paths))) => cx.background_executor().spawn(async move { crate::picked::on_disk(paths) }).await,
                        _ => Vec::new(),
                    };
                    crate::miniapp::imported(id, paths);
                })
                .detach();
            }
            "synced_settings_updated" => {
                if let Some(on) = payload.get("players").and_then(Value::as_bool) {
                    self.store.borrow_mut().players_off = !on;
                }
                if let Some(view) = payload
                    .get("streamer")
                    .cloned()
                    .and_then(|v| serde_json::from_value::<vector_core::synced_prefs::StreamerSettings>(v).ok())
                {
                    let went_live = view.on && !self.store.borrow().streamer.on;
                    self.store.borrow_mut().streamer.set(&view);
                    // A browser's shown notifications outlive the page: going live clears them,
                    // and the service worker learns to hide what comes next.
                    #[cfg(target_family = "wasm")]
                    if went_live && self.live {
                        backend::notify::account_gone("");
                        backend::push::refresh_state();
                    }
                    #[cfg(not(target_family = "wasm"))]
                    let _ = went_live;
                }
            }
            "wallpaper_updated" => {
                if let Some(chat) = self.store.borrow_mut().chat_mut(&chat_id) {
                    chat.wallpaper_path = payload.get("path").and_then(Value::as_str).unwrap_or_default().to_string();
                    chat.wallpaper_ts = payload.get("ts").and_then(Value::as_u64).unwrap_or(0);
                    if let Some(b) = payload.get("blur").and_then(Value::as_u64) {
                        chat.wallpaper_blur = b as u8;
                    }
                    if let Some(d) = payload.get("dim").and_then(Value::as_u64) {
                        chat.wallpaper_dim = d as u8;
                    }
                }
                self.sweep_wallpapers(cx);
            }
            "wallpaper_upload_progress" => {
                if self.wallpaper.busy {
                    let pct = payload.get("progress").and_then(Value::as_f64).unwrap_or(0.).clamp(0., 100.).round();
                    self.wallpaper.label = if pct > 0. { t::wallpaper_uploading_percent(pct).into() } else { t::wallpaper_uploading().into() };
                }
            }
            "message_delete_meta_changed" => {
                let Some(id) = payload.get("id").and_then(Value::as_str) else { return };
                self.delete_meta.borrow_mut().remove(id);
                if self.hovered.as_deref() == Some(id) {
                    self.want_delete_meta(id, cx);
                }
            }
            "message_removed" => {
                let id = payload
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                if let Some(chat) = self.store.borrow_mut().chat_mut(&chat_id) {
                    chat.messages.retain(|m| m.id != id);
                }
                if matches!(&self.mode, Mode::Reply { id: r, .. } | Mode::Edit { id: r } if *r == id)
                {
                    let editing = matches!(self.mode, Mode::Edit { .. });
                    self.mode = Mode::Normal;
                    if editing {
                        self.unhold_edit(cx);
                    }
                }
                self.store.borrow_mut().resort();
                if self.open.as_deref() == Some(chat_id.as_str()) {
                    self.refresh_rows(false);
                }
                if payload.get("reason").and_then(Value::as_str) == Some("cancelled") {
                    self.show_toast(&t::upload_cancelled(), cx);
                }
            }
            "message_new" | "message_update" => {
                if let (Some(reason), Some(id)) = (
                    payload.get("reason").and_then(Value::as_str),
                    payload.pointer("/message/id").and_then(Value::as_str),
                ) {
                    self.fail_reasons
                        .borrow_mut()
                        .insert(id.to_string(), crate::coretext::say(reason).into_owned());
                }
                let Some(msg) = payload
                    .get("message")
                    .cloned()
                    .and_then(|m| serde_json::from_value::<Message>(m).ok())
                else {
                    return;
                };
                let below = name == "message_new"
                    && !msg.mine
                    && self.open.as_deref() == Some(chat_id.as_str())
                    && (self.gap.is_some() || !self.timeline.is_following_tail());
                if below {
                    self.unread_below += 1;
                }
                if name == "message_new" && !msg.mine {
                    let sender = msg.npub.clone().unwrap_or_else(|| chat_id.clone());
                    if let Some((who, _)) = self.store.borrow_mut().typing.get_mut(&chat_id) {
                        who.retain(|n| *n != sender);
                    }
                }
                let changed = msg.id.clone();
                let arrives = name == "message_new"
                    && !msg.mine
                    && self.open.as_deref() == Some(chat_id.as_str())
                    && self.gap.is_none()
                    && self.timeline.is_following_tail();
                let known = if name == "message_new" {
                    self.store.borrow_mut().insert_message(&chat_id, msg)
                } else {
                    let old = payload
                        .get("old_id")
                        .and_then(Value::as_str)
                        .unwrap_or(&msg.id)
                        .to_string();
                    self.store.borrow_mut().replace_message(&chat_id, &old, msg);
                    true
                };
                if !known {
                    let id = chat_id.clone();
                    let rx = backend::run(messaging::chat_snapshot(id));
                    cx.spawn(async move |this, cx| {
                        let Ok(Some(chat)) = rx.await else { return };
                        this.update(cx, |this, cx| {
                            let mut store = this.store.borrow_mut();
                            if store.chat(&chat.id).is_none() {
                                store.chats.edit().push(chat);
                                store.resort();
                            }
                            cx.notify();
                        })
                        .ok();
                    })
                    .detach();
                }
                if arrives && self.store.borrow().chat(&chat_id).and_then(|c| c.messages.last()).is_some_and(|m| m.id == changed) {
                    self.arrived = Some((changed.clone(), web_time::Instant::now()));
                }
                if self.open.as_deref() == Some(chat_id.as_str()) {
                    self.refresh_rows_at(&changed, true);
                    self.check_reactors(cx);
                }
                if known {
                    self.notify_chat(&chat_id, cx);
                }
            }
            "marketplace_install_progress" | "marketplace_apps_updated" => self.nexus_event(name, &payload, cx),
            "pivx_payment_received" => self.payment_received(&payload, cx),
            "notify_reveal" => crate::tray::show(window, cx),
            "unread_total" => {
                let total = payload.as_u64().unwrap_or(0) as u32;
                if self.badge != total {
                    self.badge = total;
                    crate::badge::set(window, total);
                    crate::tray::set_unread(total);
                }
                self.scoped = true;
            }
            "deep_link_action" => {
                let field = |k: &str| payload.get(k).and_then(Value::as_str).map(str::to_string);
                let a = vector_core::deep_link::DeepLinkAction {
                    action_type: field("action_type").unwrap_or_default(),
                    target: field("target").unwrap_or_default(),
                    message: field("message"),
                    call: field("call").filter(|c| !c.is_empty()),
                    account: field("account").filter(|a| !a.is_empty()),
                };
                self.take_link(a, window, cx);
            }
            "show_toast" => {
                if let Some(text) = payload.as_str() {
                    self.show_toast(text, cx);
                }
            }
            "badges_updated" => {
                let me = self.store.borrow().my_npub.clone();
                if self.profile.as_ref().is_some_and(|p| p.npub == me) {
                    self.load_profile_badges(me, cx);
                }
                // Only the open profile shows badges, and its read redraws when it lands.
                self.scoped = *QUIET_REFRESH;
            }
            "xdc_card" => {
                if let Some(topic) = payload.get("topic").and_then(Value::as_str) {
                    self.read_cards(vec![topic.to_string()], cx);
                }
            }
            "miniapp_realtime_status" => {
                let topic = payload.get("topic").and_then(Value::as_str).unwrap_or_default();
                let mut media = self.media.borrow_mut();
                let live = media.xdc_live.entry(topic.to_string()).or_default();
                let active = payload.get("is_active").and_then(Value::as_bool).unwrap_or(false);
                let count = payload.get("peer_count").and_then(Value::as_u64).unwrap_or(0) as usize;
                let mut changed = live.active != active || live.count != count;
                live.active = active;
                live.count = count;
                // The mesh's neighbour updates carry a count only: who is playing stays the lobby's word.
                if let Some(p) = payload.get("peers") {
                    let peers = serde_json::from_value(p.clone()).unwrap_or_default();
                    changed |= live.peers != peers;
                    live.peers = peers;
                }
                drop(media);
                if changed || !*QUIET_REFRESH {
                    self.refresh_rows(false);
                    cx.notify();
                } else {
                    self.scoped = true;
                }
            }
            "profile_update" => {
                if let Ok(p) = serde_json::from_value::<SlimProfile>(payload) {
                    let p = crate::data::UiProfile::from(p);
                    let mut store = self.store.borrow_mut();
                    let same = store.profiles.get(&p.id).is_some_and(|q| **q == p);
                    let npub = p.id.clone();
                    store.profiles.edit().insert(npub.clone(), Box::new(p));
                    if same {
                        self.scoped = true;
                    } else if npub != store.my_npub {
                        let in_timeline = self.open.as_deref().and_then(|o| store.chat(o)).is_some_and(|c| {
                            c.id == npub
                                || c.messages.iter().any(|m| m.npub.as_deref() == Some(npub.as_str()) || m.content.contains(npub.as_str()))
                        });
                        drop(store);
                        self.notify_profile(in_timeline, cx);
                    }
                }
            }
            "chat_mark_read" => {
                let last = payload
                    .get("last_read")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                if let Some(chat) = self.store.borrow_mut().chat_mut(&chat_id) {
                    chat.last_read = last;
                    // Reading ends a Mark as Unread, as the backend's marker does.
                    chat.unread_from.clear();
                }
                self.notify_chat(&chat_id, cx);
            }
            "attachment_download_progress" => {
                let Some(id) = payload.get("id").and_then(Value::as_str) else {
                    return;
                };
                let mut media = self.media.borrow_mut();
                let t = media.transfers.entry(id.to_string()).or_default();
                if let Some(p) = payload
                    .get("progress")
                    .and_then(Value::as_f64)
                    .filter(|&p| p >= 0.)
                {
                    t.pct = Some(p as f32);
                    t.stage = None;
                }
                t.bps = payload.get("bytesPerSec").and_then(Value::as_f64);
                drop(media);
                self.notify_timeline(cx);
            }
            "inline_image_progress" => {
                let (Some(url), Some(p)) = (
                    payload.get("url").and_then(Value::as_str),
                    payload.get("progress").and_then(Value::as_f64),
                ) else {
                    return;
                };
                if p >= 0. {
                    self.media.borrow_mut().linked_progress(url, p as f32);
                }
                self.notify_timeline(cx);
            }
            "attachment_upload_progress" => {
                let Some(id) = payload.get("id").and_then(Value::as_str) else {
                    return;
                };
                let p = payload
                    .get("progress")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.);
                let sent = payload.get("bytesSent").and_then(Value::as_u64).unwrap_or(0);
                let mut media = self.media.borrow_mut();
                let t = media.transfers.entry(id.to_string()).or_default();
                t.pct = Some(p as f32);
                // The first byte out ends what the upload was doing before; the last starts the publish.
                if sent > 0 || p >= 100. {
                    t.stage = None;
                }
                if p < 100. {
                    t.sent_at = None;
                } else if t.sent_at.is_none() {
                    t.sent_at = Some(web_time::Instant::now());
                }
                drop(media);
                self.notify_timeline(cx);
            }
            "attachment_upload_stage" => {
                let Some(id) = payload.get("id").and_then(Value::as_str) else {
                    return;
                };
                let stage = payload
                    .get("stage")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                let mut media = self.media.borrow_mut();
                let t = media.transfers.entry(id.to_string()).or_default();
                if t.stage != stage || t.stage_at.is_none() {
                    t.stage_at = Some(web_time::Instant::now());
                }
                t.stage = stage;
                t.stage_pct = payload.get("progress").and_then(Value::as_f64).map(|p| p as f32);
                drop(media);
                self.notify_timeline(cx);
            }
            "attachment_download_stage" => {
                let Some(id) = payload.get("id").and_then(Value::as_str) else {
                    return;
                };
                let stage = payload
                    .get("stage")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                self.media
                    .borrow_mut()
                    .transfers
                    .entry(id.to_string())
                    .or_default()
                    .stage = stage;
                self.notify_timeline(cx);
            }
            "attachment_download_result" => {
                let id = payload
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                let matched = payload
                    .get("old_id")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or_else(|| id.clone());
                let success = payload
                    .get("success")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let cancelled = payload
                    .get("cancelled")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let mut media = self.media.borrow_mut();
                for k in [&id, &matched] {
                    media.transfers.remove(k);
                    media.started.remove(k);
                    media.paused.remove(k);
                }
                if let Some(at) = payload.get("partial").and_then(|p| serde_json::from_value::<(u64, Option<u64>)>(p.clone()).ok()) {
                    media.paused.insert(matched.clone(), at);
                }
                if !success && !cancelled {
                    let reason = payload
                        .get("result")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string();
                    media.failed.insert(matched, reason);
                } else {
                    media.failed.remove(&matched);
                }
                if success {
                    media.refetched(&id);
                }
            }
            "unread_counts_stale" => self.refresh_unread(cx),
            "chat_commands_updated" => self.on_commands_updated(&payload, cx),
            "sync_progress" => {
                self.scoped = self.syncing;
                self.syncing = true;
            }
            "transport_state" => self.on_transport_view(payload, cx),
            "sync_finished" => {
                self.syncing = false;
                self.refresh_unread(cx);
            }
            _ => {}
        }
    }

    fn rebuild_rows(&mut self) -> usize {
        let names = self.command_names();
        let store = self.store.borrow();
        self.msg_index = Rc::new(
            self.open
                .as_ref()
                .and_then(|id| store.chat(id))
                .map(|c| c.messages.iter().enumerate().map(|(i, m)| (m.id.clone(), i)).collect())
                .unwrap_or_default(),
        );
        let mut rows = self
            .open
            .as_ref()
            .and_then(|id| store.chat(id))
            .map(|c| data::timeline(c, store.system.get(&c.id).map_or(&[][..], Vec::as_slice), self.history_done.contains(&c.id), store.now_ms(), self.read_anchor.as_ref(), names.as_deref(), &|m| store.hidden(c, m) == Some(data::Hidden::Blocked), &|m| store.revealed_as(c, m).is_some()))
            .unwrap_or_default();
        let gap = self.gap_index(&store);
        if let Some(g) = gap {
            if let Some(r) = rows.iter().position(|r| matches!(r, Row::Message { index, .. } if *index == g)) {
                rows.truncate(r + 1);
            }
        }
        if gap.is_none()
            && let Some(notice) = self.open.as_deref().and_then(|id| store.end_notice(id))
        {
            rows.push(Row::Notice(notice.into()));
        }
        drop(store);
        if let Some(edge) = self.edge() {
            rows.insert(0, Row::Edge(edge));
        }
        self.row_keys = self.keys_of(&rows);
        self.rows = Rc::new(rows);
        self.translate_auto_due = true;
        self.rows.len()
    }

    fn keys_of(&self, rows: &[Row]) -> Vec<u64> {
        use std::hash::{Hash, Hasher};
        let store = self.store.borrow();
        let chat = self.open.as_ref().and_then(|id| store.chat(id));
        let system = chat.and_then(|c| store.system.get(&c.id));
        rows.iter()
            .map(|r| {
                let mut h = std::collections::hash_map::DefaultHasher::new();
                std::mem::discriminant(r).hash(&mut h);
                match r {
                    Row::Edge(e) => std::mem::discriminant(e).hash(&mut h),
                    Row::Date { label, time } => (label, time).hash(&mut h),
                    Row::Unread => {}
                    Row::Notice(n) => n.hash(&mut h),
                    Row::Message { index, first, run, shown } => {
                        chat.and_then(|c| c.messages.get(*index)).map(|m| &m.id).hash(&mut h);
                        (first, run, shown).hash(&mut h);
                    }
                    Row::System { index, count } => {
                        system.and_then(|s| s.get(*index)).map(|l| &l.id).hash(&mut h);
                        count.hash(&mut h);
                    }
                }
                h.finish()
            })
            .collect()
    }

    /// `refresh_rows` for one message's arrival or change: the rows around it keep their
    /// measured heights, so a busy channel lays out only what changed.
    fn refresh_rows_at(&mut self, changed: &str, follow: bool) {
        let top = self.timeline.logical_scroll_top();
        // Only a view already pinned to the tail follows: a reader a line up stays put.
        let at_end = self.timeline.is_following_tail();
        let old = self.timeline.item_count();
        let old_keys = std::mem::take(&mut self.row_keys);
        if old_keys.len() != old {
            self.row_keys = old_keys;
            return self.refresh_rows(follow);
        }
        self.rebuild_rows();
        let hit = {
            let store = self.store.borrow();
            let chat = self.open.as_ref().and_then(|id| store.chat(id));
            self.rows.iter().position(|r| {
                matches!(r, Row::Message { index, .. } if chat.and_then(|c| c.messages.get(*index)).is_some_and(|m| m.id == changed))
            })
        };
        let same = old_keys.iter().zip(&self.row_keys).take_while(|(a, b)| a == b).count();
        // The row above may change with it: a streak's tail, a date's last message.
        let from = same.min(hit.unwrap_or(usize::MAX)).saturating_sub(1);
        let new = self.rows.len();
        let below = hit.map_or(new, |h| new - h - 1);
        let tail = old_keys[from..]
            .iter()
            .rev()
            .zip(self.row_keys[from..].iter().rev())
            .take_while(|(a, b)| a == b)
            .count()
            .min(below);
        self.timeline.splice(from..old - tail, new - tail - from);
        if follow && at_end {
            self.timeline.scroll_to_end();
        } else if from <= top.item_ix {
            self.hold_top(top, &old_keys);
        }
    }

    /// `updateHistoryEdge`: what sits above the oldest message, once the database has no older.
    fn edge(&self) -> Option<data::Edge> {
        let id = self.open.as_deref()?;
        if !self.live {
            // Fixtures hold every chat's whole history.
            return Some(data::Edge::Start);
        }
        if !self.history_done.contains(id) {
            return None;
        }
        let community = self.store.borrow().community_of(id).is_some();
        Some(match (community, self.history_net.get(id)) {
            (true, Some(false)) => data::Edge::Retry,
            (true, None) => data::Edge::Loading,
            (false, _) if self.syncing => data::Edge::Loading,
            _ => data::Edge::Start,
        })
    }

    /// A Community channel's older page from the relays, once the database has none.
    fn load_older_net(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.open.clone() else { return };
        if !self.live || self.history_net.contains_key(id.as_ref()) || !self.history_net_busy.insert(id.to_string()) {
            return;
        }
        // Nothing held yet: the open's own fetch brings the newest page, and older pages follow it.
        let Some(before) = self.store.borrow().chat(&id).and_then(|c| c.messages.first()).map(|m| m.at) else {
            self.history_net_busy.remove(id.as_ref());
            return;
        };
        let channel = id.to_string();
        let rx = backend::run(async move {
            let start = backend::community::sync_channel(channel.clone(), Some(before)).await;
            // `history_limited`: the start reached going back is only this account's start.
            let limited = matches!(start, Ok(true))
                && !vector_core::community::holds_history_from_start(&channel);
            start.map(|s| (s, limited))
        });
        cx.spawn(async move |this, cx| {
            let res = rx.await;
            this.update(cx, |this, cx| {
                this.history_net_busy.remove(id.as_ref());
                match res {
                    Ok(Ok((true, limited))) => {
                        this.history_net.insert(id.to_string(), true);
                        if limited {
                            this.store.borrow_mut().history_limited.insert(id.to_string());
                        }
                    }
                    Ok(Ok((false, _))) => {
                        this.history_done.remove(id.as_ref());
                        if this.open.as_ref() == Some(&id) {
                            this.load_older(cx);
                        }
                    }
                    _ => {
                        this.history_net.insert(id.to_string(), false);
                    }
                }
                if this.open.as_ref() == Some(&id) {
                    this.relayout_keeping_top();
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The open chat's rows changed: re-laid, following the end when `follow`.
    fn refresh_rows(&mut self, follow: bool) {
        let top = self.timeline.logical_scroll_top();
        let at_end = self.timeline.is_following_tail();
        let old = self.timeline.item_count();
        let old_keys = std::mem::take(&mut self.row_keys);
        let new = self.rebuild_rows();
        if old_keys.len() == old && old_keys == self.row_keys {
            // The same rows: remeasuring keeps the reading place, a splice would drop it.
            self.timeline.remeasure_items(0..new);
        } else {
            self.timeline.splice(0..old, new);
            self.hold_top(top, &old_keys);
        }
        if follow && at_end {
            self.timeline.scroll_to_end();
        }
    }

    /// Back to the row that was at the top before a splice over it, unless following the tail.
    fn hold_top(&self, top: gpui::ListOffset, old_keys: &[u64]) {
        if self.timeline.is_following_tail() {
            return;
        }
        let find = |k: &u64| self.row_keys.iter().position(|x| x == k);
        if let Some(ix) = old_keys.get(top.item_ix).and_then(find) {
            self.timeline.scroll_to(gpui::ListOffset { item_ix: ix, offset_in_item: top.offset_in_item });
            return;
        }
        // The top row itself changed (refolded, restyled): its nearest neighbour that survived
        // holds the place, or the splice would leave the view at the top of the page.
        let above = top.item_ix.checked_sub(1).and_then(|i| old_keys.get(i)).and_then(find);
        let place = match above {
            Some(ix) => gpui::ListOffset { item_ix: ix + 1, offset_in_item: top.offset_in_item },
            None => {
                let below = old_keys.iter().skip(top.item_ix + 1).take(64).find_map(find);
                gpui::ListOffset { item_ix: below.unwrap_or(top.item_ix), offset_in_item: gpui::px(0.) }
            }
        };
        self.timeline.scroll_to(place);
    }

    pub(super) fn open_viewer(&mut self, open: crate::viewer::Open, window: &mut Window, cx: &mut Context<Self>) {
        let live = self.live;
        let viewer = cx.new(|cx| crate::viewer::Viewer::new(open, live, window, cx));
        cx.subscribe_in(&viewer, window, |app, _, _: &crate::viewer::Closed, window, cx| {
            app.viewer = None;
            match &app.search {
                Some(s) => window.focus(&s.input.focus_handle(cx), cx),
                None => window.focus(&app.input.focus_handle(cx), cx),
            }
            cx.notify();
        })
        .detach();
        self.viewer = Some(viewer);
        cx.notify();
    }

    fn open_chat(&mut self, id: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        // A DM opens before its first message, so its pending send has a chat to land in.
        if id.starts_with("npub1") {
            self.store.borrow_mut().ensure_dm(&id);
        }
        if self.open.as_ref() != Some(&id) {
            // Measured in the last chat's layout (a Community's pane is narrower): a wallpaper
            // keyed to it would show cropped until the real size rebakes it.
            self.chat_box.set(None);
            self.store.borrow_mut().unveiled.clear();
            self.revealed.borrow_mut().clear();
            let mut media = self.media.borrow_mut();
            media.revealed.clear();
            media.embeds.revealed.clear();
            drop(media);
            crate::select::reset();
        }
        // A channel of another Community (or one opened from DMs) brings its whole view; a DM
        // opened from a Community leaves it, so the side list always matches what is open.
        let home = self.store.borrow().community_of(&id).map(|c| c.community_id.clone());
        match home {
            Some(com) if self.community.as_ref().is_none_or(|v| v.id != com) => {
                return self.open_community_to(com, Some(id.to_string()), window, cx);
            }
            None if self.community.is_some() => {
                self.leave_community();
                self.notify_side(cx);
            }
            _ => {}
        }
        {
            let store = self.store.borrow();
            if let Some(com) = store.community_of(&id) {
                remember_channel(&store.my_npub, &com.community_id, &id, &store.communities);
            } else if store.chat(&id).is_some_and(|c| c.chat_type == vector_core::ChatType::DirectMessage) {
                self.last_dm = Some(id.to_string());
            }
        }
        self.load_paused(cx);
        self.self_destruct = if self.live {
            vector_core::self_destruct::chat_duration_secs(&id)
        } else {
            // Fixtures: VECTOR_SELF_DESTRUCT=<secs> sets every chat's timer.
            std::env::var("VECTOR_SELF_DESTRUCT").ok().and_then(|v| v.parse().ok())
        };
        // Fixtures: VECTOR_WALLPAPER_EDIT=<media path> stages that picture on the chat opened.
        if let Some(pick) = std::env::var("VECTOR_WALLPAPER_EDIT").ok().filter(|_| !self.live) {
            let path = self.store.borrow().media_root.join(pick);
            self.stage_wallpaper(id.to_string(), path, false, 60, cx);
        }
        self.profile = None;
        self.embed_modal = None;
        self.new_chat = None;
        self.edit_history = None;
        self.reaction_tip = None;
        self.reaction_details = None;
        self.rx_hover = None;
        if self.open.as_ref() != Some(&id) && self.rec.state != crate::recorder::State::Idle {
            if let Some(src) = self.rec.source {
                let _ = crate::audio::engine().map(|e| e.stop(src));
            }
            vector_media::voice::AudioRecorder::global().cancel();
            self.rec.idle();
        }
        self.drop_gap();
        self.bar.reset();
        self.unread_below = 0;
        self.return_shown = false;
        self.unread_jump = None;
        self.read_anchor = self.store.borrow().chat(&id).map(|c| {
            if c.unread_from.is_empty() { data::Unread::After(c.last_read.clone()) } else { data::Unread::At(c.unread_from.clone()) }
        });
        let switching = self.open.as_ref() != Some(&id);
        if switching {
            cx.hold_next_frame(OPEN_HOLD);
            self.follow_open(Some(&id), window);
            self.stash_draft(cx);
        }
        self.open = Some(id.clone());
        if self.live && switching {
            // `queue_chat_profiles_sync`: the chat's people, refreshed as it opens.
            let _ = backend::run(vector_core::profile::sync::queue_chat_profiles(id.to_string(), true));
            // `warm_inbox_relays`: a DM's inbox relays, looked up ahead of the first send (the
            // backend holds it to hourly per person).
            if id.starts_with("npub1")
                && let Ok(pk) = nostr_sdk::prelude::PublicKey::parse(id.as_ref())
            {
                let _ = backend::run(async move { vector_core::inbox_relays::refresh_in_background(pk) });
            }
        }
        self.commands.close();
        self.load_commands(false, cx);
        self.payments_merge(id.to_string(), cx);
        if self.live {
            self.load_system(id.to_string(), cx);
        }
        let count = self.rebuild_rows();
        self.timeline = timeline_state(count, cx.entity().downgrade());
        self.jumped = None;
        self.opening = self.live.then_some(None);
        self.tracked.clear();
        if switching {
            self.restore_draft(&id, cx);
        }
        self.draft_owner = Some(id.clone());
        self.sync_mentions(cx);
        let community = self.store.borrow().community_of(&id).map(|c| c.community_id.clone());
        if let Some(cid) = community.filter(|c| self.live && !self.store.borrow().mention_rules.contains_key(c)) {
            self.load_mention_rules(cid, cx);
        }
        self.chip_passed.clear();
        self.close_popups(cx);
        self.pins_opened(cx);
        window.focus(&self.input.read(cx).focus_handle(cx), cx);
        if let Some(shared) = self.shared.take() {
            self.attach_shared(shared, window, cx);
        }
        if !self.live {
            return;
        }
        // History beyond the boot's last message comes from the database.
        let chat_id = id.to_string();
        messaging::set_active_chat(Some(chat_id.clone()));
        let ready = self.media.borrow().linked_ready();
        let rx = backend::run(async move {
            let views = messaging::message_views(chat_id.clone(), 200, 0).await;
            // Newest first: the page's newest message from someone else.
            let theirs = views.as_ref().ok().and_then(|v| v.iter().find(|m| !m.mine)).map(|m| m.id.clone());
            let (_, pics) = futures::join!(
                messaging::mark_as_read(chat_id, theirs),
                async {
                    match &views {
                        Ok(v) => crate::media::held_linked(v, &ready).await,
                        Err(_) => Vec::new(),
                    }
                }
            );
            (views, pics)
        });
        let mut rx = rx;
        if let Some(res) = kit::recv_until(&mut rx, web_time::Instant::now() + OPEN_HOLD) {
            return self.history_landed(id, Ok(res), cx);
        }
        cx.spawn(async move |this, cx| {
            let res = rx.await;
            this.update(cx, |this, cx| this.history_landed(id, res, cx)).ok();
        })
        .detach();
    }

    fn history_landed(
        &mut self,
        id: SharedString,
        res: Result<(Result<Vec<Message>, String>, Vec<(String, crate::media::Linked)>), futures::channel::oneshot::Canceled>,
        cx: &mut Context<Self>,
    ) {
        let this = self;
        if this.open.as_ref() != Some(&id) {
            return;
        }
        let Ok((Ok(mut views), pics)) = res else {
            this.opening = None;
            return;
        };
        this.media.borrow_mut().take_linked(pics);
        views.reverse();
        views.sort_by_key(|m| m.at);
        if views.len() < 200 {
            this.history_done.insert(id.to_string());
        }
        if let Some(chat) = this.store.borrow_mut().chat_mut(&id) {
            // Anything newer that landed meanwhile stays.
            let newest = views.last().map(|m| m.at).unwrap_or(0);
            let later: Vec<Message> = chat
                .messages
                .drain(..)
                .filter(|m| m.at > newest && !views.iter().any(|v| v.id == m.id))
                .collect();
            chat.messages = views;
            chat.messages.extend(later);
            // The page's reactions were there all along: they settle, not arrive.
            let mut media = this.media.borrow_mut();
            for m in &chat.messages {
                media.settle.forget(&m.id);
            }
            drop(media);
            kit::roll_forget("rx:");
        }
        let count = this.rebuild_rows();
        this.timeline = timeline_state(count, cx.entity().downgrade());
        this.timeline.scroll_to_end();
        this.offer_unread_jump(&id);
        if let Some(Some(jump)) = this.opening.take() {
            this.jump_to_message(jump, cx);
        }
        if this.history_done.contains(id.as_ref()) && this.timeline.logical_scroll_top().item_ix < 4 {
            this.load_older(cx);
        }
        cx.notify();
    }

    /// After an open: the pill, when the unread run begins above what the page loaded.
    fn offer_unread_jump(&mut self, id: &SharedString) {
        let anchor = match &self.read_anchor {
            Some(data::Unread::After(a)) | Some(data::Unread::At(a)) if !a.is_empty() => a.clone(),
            _ => return,
        };
        let store = self.store.borrow();
        let Some(chat) = store.chat(id) else { return };
        let count = store.unread.as_ref().and_then(|u| u.get(id.as_ref()).copied()).map_or_else(|| store.walk_unread(chat), |n| n as usize);
        let loaded = chat.messages.iter().any(|m| m.id == anchor);
        if count == 0 || loaded || self.history_done.contains(id.as_ref()) {
            return;
        }
        drop(store);
        self.unread_jump = Some(UnreadJump { chat: id.clone(), anchor, count, status: None, paused: false });
    }

    /// `jumpToUnread`: page back to where the unread run begins (the relays too, for a Community
    /// channel), then centre it under its NEW divider. An old, long gap stops every
    /// `BUDGET` messages and waits for another tap.
    fn jump_to_unread(&mut self, cx: &mut Context<Self>) {
        const BUDGET: usize = 500;
        const STALE_MS: u64 = 7 * 24 * 60 * 60 * 1000;
        let Some(jump) = self.unread_jump.as_mut().filter(|j| j.status.is_none()) else { return };
        jump.status = Some(t::unread_jump_syncing().into());
        jump.paused = false;
        let (chat, anchor) = (jump.chat.clone(), jump.anchor.clone());
        let community = self.store.borrow().community_of(&chat).is_some();
        let now = self.store.borrow().now_ms();
        let oldest = self.store.borrow().chat(&chat).and_then(|c| c.messages.first()).map(|m| m.at);
        let (c, a) = (chat.to_string(), anchor.clone());
        let boundary = backend::run(messaging::messages_around(c, a, 1, 0));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let at = boundary.await.ok().and_then(Result::ok).and_then(|v| v.into_iter().find(|m| m.id == anchor).map(|m| m.at));
            let Some(at) = at else {
                this.update(cx, |this, cx| {
                    this.unread_jump = None;
                    cx.notify();
                })
                .ok();
                return;
            };
            if community && let Some(start) = oldest.filter(|o| *o > at) {
                let stale = at + STALE_MS < now;
                let (mut cursor, mut synced) = (start, 0usize);
                for _ in 0..400 {
                    if cursor <= at {
                        break;
                    }
                    if stale && synced >= BUDGET {
                        this.update(cx, |this, cx| {
                            if let Some(j) = this.unread_jump.as_mut() {
                                j.status = None;
                                j.paused = true;
                            }
                            cx.notify();
                        })
                        .ok();
                        return;
                    }
                    let page = backend::run(backend::community::walk_channel(chat.to_string(), cursor)).await;
                    let Ok(Ok((reached_start, new, next))) = page else { break };
                    synced += new;
                    let Some(next) = next.filter(|n| *n < cursor) else { break };
                    cursor = next;
                    let pct = ((start - cursor.max(at)) * 100 / (start - at).max(1)).min(100);
                    let open = this
                        .update(cx, |this, cx| {
                            if let Some(j) = this.unread_jump.as_mut() {
                                j.status = Some(t::unread_jump_syncing_percent(pct).into());
                            }
                            cx.notify();
                            this.open.as_ref() == Some(&chat)
                        })
                        .unwrap_or(false);
                    if !open || reached_start {
                        break;
                    }
                }
            }
            this.update(cx, |this, cx| {
                if this.open.as_ref() != Some(&chat) {
                    return;
                }
                this.unread_jump = None;
                this.history_done.remove(chat.as_ref());
                this.jump_or_say(anchor, t::unread_jump_unreachable(), cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The open chat's rows re-laid with the row at the top staying put.
    fn relayout_keeping_top(&mut self) {
        // Held by row key: the old rows' indices point into a message list that has since changed.
        let top = self.timeline.logical_scroll_top();
        let old = self.timeline.item_count();
        let old_keys = std::mem::take(&mut self.row_keys);
        let new = self.rebuild_rows();
        self.timeline.splice(0..old, new);
        self.hold_top(top, &old_keys);
    }

    /// The timeline row of a message in the open chat.
    fn row_of(&self, id: &str) -> Option<usize> {
        let store = self.store.borrow();
        let chat = store.chat(self.open.as_deref()?)?;
        self.rows.iter().position(|r| matches!(r, Row::Message { index, .. } if chat.messages.get(*index).is_some_and(|m| m.id == id)))
    }

    /// Messages from the database folded into the open chat, in order; how many were new.
    fn merge_messages(&mut self, chat: &str, views: Vec<Message>) -> usize {
        let mut store = self.store.borrow_mut();
        let Some(c) = store.chat_mut(chat) else {
            return 0;
        };
        let have: HashSet<String> = c.messages.iter().map(|m| m.id.clone()).collect();
        let fresh: Vec<Message> = views
            .into_iter()
            .filter(|m| !have.contains(&m.id))
            .collect();
        let n = fresh.len();
        if n > 0 {
            c.messages.extend(fresh);
            c.messages.sort_by_key(|m| m.at);
        }
        n
    }

    /// The page of history before the oldest message held.
    pub(super) fn load_older(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.open.clone() else { return };
        if !self.live || self.paging {
            return;
        }
        if self.history_done.contains(id.as_ref()) {
            if self.store.borrow().community_of(&id).is_some() {
                self.load_older_net(cx);
            }
            return;
        }
        let Some((anchor, top_at)) = self
            .store
            .borrow()
            .chat(&id)
            .and_then(|c| c.messages.first())
            .map(|m| (m.id.clone(), m.at))
        else {
            self.history_done.insert(id.to_string());
            self.relayout_keeping_top();
            return self.load_older(cx);
        };
        self.paging = true;
        let chat_id = id.to_string();
        let community = self.store.borrow().community_of(&id).is_some();
        let rx = backend::run(async move {
            if community {
                backend::community::fill_gap(chat_id.clone(), top_at).await;
            }
            messaging::messages_around(chat_id, anchor, 101, 0).await
        });
        cx.spawn(async move |this, cx| {
            let res = rx.await;
            this.update(cx, |this, cx| {
                this.paging = false;
                if this.open.as_ref() != Some(&id) {
                    return;
                }
                let views = match res {
                    Ok(Ok(v)) => v,
                    _ => return,
                };
                if this.merge_messages(&id, views) == 0 {
                    this.history_done.insert(id.to_string());
                    this.relayout_keeping_top();
                    this.load_older(cx);
                    cx.notify();
                    return;
                }
                this.relayout_keeping_top();
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// `jumpToMessage`: centre the open chat on a message and flash it, loading it first if needed.
    fn jump_to_message(&mut self, id: String, cx: &mut Context<Self>) {
        self.jump_inner(id, None, cx);
    }

    /// A jump that says `miss` when the message can't be put on screen.
    pub(crate) fn jump_or_say(&mut self, id: String, miss: SharedString, cx: &mut Context<Self>) {
        self.jump_inner(id, Some(miss), cx);
    }

    fn jump_inner(&mut self, id: String, miss: Option<SharedString>, cx: &mut Context<Self>) {
        if miss.is_some() {
            self.jump_miss = miss.map(|m| (id.clone(), m));
        }
        if let Some(wait) = self.opening.as_mut() {
            *wait = Some(id);
            return;
        }
        if let Some(ix) = self.row_of(&id) {
            self.jump_miss = None;
            self.land_on(ix, id, cx);
            return;
        }
        let Some(chat) = self.open.clone() else {
            return;
        };
        if !self.live {
            return self.jump_missed(&id);
        }
        let rx = backend::run(messaging::messages_around(
            chat.to_string(),
            id.clone(),
            51,
            5000,
        ));
        cx.spawn(async move |this, cx| {
            let views = rx.await.ok().and_then(Result::ok).unwrap_or_default();
            this.update(cx, |this, cx| {
                if this.open.as_ref() != Some(&chat) {
                    return;
                }
                if !views.is_empty() {
                    this.merge_messages(&chat, views);
                    this.history_done.remove(chat.as_ref());
                    this.relayout_keeping_top();
                }
                if let Some(ix) = this.row_of(&id) {
                    this.jump_miss = None;
                    this.land_on(ix, id, cx);
                } else {
                    this.jump_missed(&id);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn jump_missed(&mut self, id: &str) {
        if let Some((_, say)) = self.jump_miss.take_if(|(j, _)| j == id) {
            self.toast = Some((say, web_time::Instant::now()));
        }
    }

    fn land_on(&mut self, ix: usize, id: String, cx: &mut Context<Self>) {
        self.media.borrow_mut().audio.hold_chat_transcripts();
        let view = self.timeline.viewport_bounds();
        match self.timeline.bounds_for_item(ix) {
            // Already in full view: only the highlight.
            Some(b) if b.top() >= view.top() && b.bottom() <= view.bottom() => {}
            // Drawn, so its height is known: centred in one step.
            Some(b) => {
                self.timeline.pause_following_tail();
                self.timeline.scroll_to(gpui::ListOffset { item_ix: ix, offset_in_item: px(0.) });
                self.timeline.scroll_by(-((view.size.height - b.size.height) / 2.).max(px(0.)));
            }
            None => {
                self.timeline.pause_following_tail();
                self.timeline.scroll_to(gpui::ListOffset { item_ix: ix, offset_in_item: px(0.) });
                // Centred once a layout has measured the rows above it.
                let list = self.timeline.clone();
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(std::time::Duration::from_millis(32)).await;
                    let h = list.viewport_bounds().size.height;
                    let row = list.bounds_for_item(ix).map_or(px(0.), |b| b.size.height);
                    if list.logical_scroll_top().item_ix == ix {
                        list.scroll_by(-((h - row) / 2.).max(px(0.)));
                    }
                    this.update(cx, |_, cx| cx.notify()).ok();
                })
                .detach();
            }
        }
        if self
            .jumped
            .as_ref()
            .is_none_or(|(j, _, shown)| *j != id || shown.get().is_some_and(|t| t.elapsed().as_secs_f32() >= 1.5))
        {
            self.jumped = Some((id, web_time::Instant::now(), Default::default()));
        }
        cx.notify();
    }

    /// A click on a message's text.
    fn on_text(
        &mut self,
        msg_id: String,
        target: Target,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match target {
            Target::Spoiler(id) => {
                crate::inline::reveal(&msg_id, id);
                self.revealed
                    .borrow_mut()
                    .entry(msg_id)
                    .or_default()
                    .insert(id);
                cx.notify();
            }
            Target::Link(url) => self.follow_url(&url, window, cx),
            Target::Code(text) => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.to_string()))
            }
            Target::Mention(npub) => {
                let at = gpui::Bounds::new(window.mouse_position(), gpui::size(px(0.), px(0.)));
                self.show_mini(npub.to_string(), None, Some(at), cx)
            }
            Target::Action(a) if a.as_ref() == "edited" => self.show_edit_history(msg_id, window, cx),
            Target::Action(a) if a.starts_with(crate::inline::EMOJI_MISSING) => {
                let why = &a[crate::inline::EMOJI_MISSING.len()..];
                let text = if why.is_empty() { t::emoji_unavailable_text() } else { t::emoji_unavailable_why(kit::escape(&backend::images::shown_reason(why))) };
                let mut p = kit::Popup::notice(t::emoji_unavailable_title());
                p.text = Some(text);
                self.popup = Some((p, PopupAct::Notice));
            }
            Target::Action(a) if let Some(act) = crate::translation::parse(&a) => self.translate_act(&msg_id, act, cx),
            Target::Action(_) | Target::Seek(_) => {}
        }
    }

    /// `showEditHistory`: against the message's row, its revisions' emoji from its tags and
    /// the equipped packs.
    fn reaction_popups(&self, store: &crate::data::Store, window: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let pane = self.chat_box.get().unwrap_or_else(|| gpui::Bounds::new(gpui::Point::default(), window.viewport_size()));
        let custom = |pop: &crate::reactpop::Pop| {
            let url = self.message(&pop.msg)?.reactions.iter().find(|r| r.emoji == pop.emoji)?.emoji_url.clone()?;
            match self.media.borrow_mut().custom_small(&timeline::emoji_source(store, &url)) {
                crate::media::Custom::Ready(i) => Some(gpui::ImageSource::from(i)),
                _ => None,
            }
        };
        let anchor = |pop: &crate::reactpop::Pop| self.anchors.borrow().get(&pop.key).copied();
        let mut out = Vec::new();
        if let Some(pop) = &self.reaction_details {
            if let Some(a) = anchor(pop) {
                let app = cx.entity().downgrade();
                let close: Rc<dyn Fn(&mut Window, &mut gpui::App)> = Rc::new(move |_, cx| {
                    app.update(cx, |app, cx| {
                        app.reaction_details = None;
                        cx.notify();
                    })
                    .ok();
                });
                if pop.is_poll() {
                    out.extend(crate::reactpop::poll_voters(pop, store, a, pane, close));
                } else {
                    out.extend(crate::reactpop::details(pop, store, custom(pop), a, pane, close));
                }
            }
        } else if let Some(pop) = &self.reaction_tip {
            if let Some(a) = anchor(pop) {
                out.extend(crate::reactpop::tip(pop, store, custom(pop), a, pane));
            }
        }
        out
    }

    fn show_edit_history(&mut self, id: String, window: &Window, cx: &mut Context<Self>) {
        let Some(m) = self.message(&id) else { return };
        let Some(entries) = m.edit_history.clone().filter(|e| !e.is_empty()) else { return };
        // Against the "(edited)" just pressed, not its row: a long message would leave it far off.
        let at = window.mouse_position();
        let anchor = gpui::Bounds::new(at - gpui::point(px(12.), px(12.)), gpui::size(px(24.), px(24.)));
        let mut tags: Vec<(String, String)> = m.emoji_tags.iter().map(|t| (t.shortcode.clone(), t.url.clone())).collect();
        let picker = self.emoji_picker.read(cx);
        for e in &entries {
            for (code, url) in picker.customs_in(&e.content) {
                if !tags.iter().any(|(c, _)| *c == code) {
                    tags.push((code, url));
                }
            }
        }
        // Reopened by the same press that closed it: keep the measured size, so no blank frame.
        let size = self.edit_history.take().filter(|h| h.msg == id).map(|h| h.size).unwrap_or_default();
        self.edit_history = Some(crate::edithistory::EditHistory {
            msg: id,
            entries,
            anchor,
            tags,
            size,
            scroll: Default::default(),
            open: Default::default(),
        });
        cx.notify();
    }

    /// A message in the open chat, or in the one the floating player came from.
    fn set_send_state(&mut self, chat: &str, id: &str, failed: bool, pending: bool) {
        if let Some(m) = self
            .store
            .borrow_mut()
            .chat_mut(chat)
            .and_then(|c| c.messages.iter_mut().find(|m| m.id == id))
        {
            m.failed = failed;
            m.pending = pending;
        }
        if self.open.as_deref() == Some(chat) {
            self.refresh_rows(false);
        }
    }

    #[cfg(feature = "devctl")]
    pub(crate) fn dev_dump(&self, id: &str) -> serde_json::Value {
        let Some(mut m) = self.message(id) else { return serde_json::json!({ "error": "not loaded" }) }; // i18n-exempt: dev tooling
        for a in &mut m.attachments {
            a.key = format!("<{}>", a.key.len());
            a.nonce = format!("<{}>", a.nonce.len());
        }
        let media = self.media.borrow();
        let state: Vec<_> = m
            .attachments
            .iter()
            .map(|a| serde_json::json!({ "id": a.id, "started": media.started.contains(&a.id), "auto_fired": media.auto_fired.contains(&a.id), "transfer": media.transfers.contains_key(&a.id), "failed": media.failed.get(&a.id) }))
            .collect();
        serde_json::json!({ "message": m, "ui": state })
    }

    /// A finger's scroll over row `id`: a leftward swipe replies to it; one heading right is the
    /// drawer's, and an upright one the list's.
    fn reply_swipe(&mut self, id: String, e: &gpui::ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        if e.touch_phase == gpui::TouchPhase::Started && !self.reply_swipe.as_ref().is_some_and(|s| s.drag.dragging()) {
            self.reply_swipe = Some(timeline::ReplySwipe::new(id.clone()));
        }
        let Some(swipe) = self.reply_swipe.as_mut().filter(|s| s.id == id) else { return };
        match swipe.drag.feed(e, |dx| dx < 0.) {
            Some(crate::pull::Step::Move(dx)) => swipe.moved(dx),
            Some(crate::pull::Step::End(let_go)) => {
                let can = self.message(&id).is_some_and(|m| !(m.mine && (m.pending || m.failed)));
                let Some(swipe) = self.reply_swipe.as_mut() else { return };
                if swipe.release(let_go, can) {
                    self.on_act(id, timeline::Act::Reply, window, cx);
                }
            }
            None => return,
        }
        cx.stop_propagation();
        crate::pane::notify(&self.panes.timeline, cx);
    }

    fn message(&self, id: &str) -> Option<Message> {
        let store = self.store.borrow();
        let find = |chat: &str| store.chat(chat)?.messages.iter().find(|m| m.id == id).cloned();
        self.open
            .as_deref()
            .and_then(find)
            .or_else(|| self.popout.item.as_ref().and_then(|i| find(&i.chat)))
    }

    fn on_act(
        &mut self,
        id: String,
        act: timeline::Act,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use timeline::Act;
        match act {
            Act::Unveil(ids) => {
                self.store.borrow_mut().unveiled.extend(ids);
                self.refresh_rows(false);
            }
            Act::Veil(ids) => {
                let mut store = self.store.borrow_mut();
                for id in &ids {
                    store.unveiled.remove(id);
                }
                drop(store);
                self.refresh_rows(false);
            }
            Act::Mini(npub, key) => {
                let at = self.anchors.borrow().get(&key).copied();
                self.show_mini(npub, None, at, cx);
            }
            Act::AuthorMenu(npub, key, at) => self.author_menu(npub, key, at, cx),
            Act::MessageMenu(at) => self.message_menu(id, at, None, cx),
            Act::AttachmentMenu(att, at) => self.message_menu(id, at, Some(att), cx),
            Act::Swipe(e) => self.reply_swipe(id, &e, window, cx),
            Act::RetryHistory => {
                if let Some(open) = self.open.clone() {
                    self.history_net.remove(open.as_ref());
                    self.relayout_keeping_top();
                    self.load_older(cx);
                }
            }
            Act::Invite(key) => {
                let Some(crate::newchat::Preview::Ready(info)) =
                    self.invite_previews.get(&key).cloned()
                else {
                    return;
                };
                if self.store.borrow().community(&info.community_id).is_some() {
                    self.open_community(info.community_id, window, cx);
                } else if self.live {
                    self.join_by_link(key, info.name, window, cx);
                }
            }
            Act::Text(t) => self.on_text(id, t, window, cx),
            Act::Play(p) => self.play_link(id.to_string(), p, cx),
            Act::Jump(target) => self.jump_to_message(target, cx),
            Act::OldWallet => self.show_old_wallet(cx),
            Act::PollPick(option, multi) => self.pick_poll_answer(&id, option, multi, cx),
            Act::Translate(a) => self.translate_act(&id, a, cx),
            Act::PollVote => {
                if let Some(chat) = self.open.clone() {
                    self.cast_poll_vote(&chat, &id, window, cx);
                }
            }
            Act::Rerun(name) => self.rerun_command(name, window, cx),
            Act::Embed(a) => {
                let clip = match &a {
                    crate::embeds::Act::Clip(cid, v) => Some((cid.clone(), matches!(v, crate::video::Act::Toggle))),
                    crate::embeds::Act::Video(v) => Some((crate::embeds::clip_id(&v.url), true)),
                    _ => None,
                };
                if let Some((cid, toggle)) = clip {
                    if toggle {
                        self.yield_popout(crate::popout::Kind::Video, &cid);
                    }
                    self.media.borrow_mut().embed_clip_msgs.insert(cid, id.clone());
                }
                self.on_embed(a, window, cx)
            }
            Act::Pack(a) => self.on_pack(a, cx),
            Act::Hover(true) => {
                self.hover_gen += 1;
                if self.hovered.as_deref() != Some(id.as_str()) {
                    self.want_delete_meta(&id, cx);
                    self.hovered = Some(id);
                    self.hover_in = 1;
                    // Only the message list shows it, and only the rows keyed on it.
                    crate::pane::notify_keyed(&self.panes.timeline, cx);
                } else {
                    self.hover_in = self.hover_in.saturating_add(1);
                }
            }
            Act::Hover(false) => {
                if self.hovered.as_deref() == Some(id.as_str()) {
                    self.hover_in = self.hover_in.saturating_sub(1);
                }
                // The row and its toolbar report in either order: only the last one out clears.
                if self.hovered.as_deref() == Some(id.as_str())
                    && self.hover_in == 0
                    && self.picker.as_deref() != Some(id.as_str())
                {
                    // The toolbar overhangs the row: give the pointer a moment to reach it.
                    let gen_id = id.clone();
                    let generation = self.hover_gen;
                    cx.spawn(async move |this, cx| {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(250))
                            .await;
                        this.update(cx, |this, cx| {
                            if this.hovered.as_deref() == Some(gen_id.as_str())
                                && this.hover_gen == generation
                                && this.hover_in == 0
                            {
                                this.hovered = None;
                                crate::pane::notify_keyed(&this.panes.timeline, cx);
                            }
                        })
                        .ok();
                    })
                    .detach();
                }
            }
            Act::Download(att) => self.start_download(id, att, false, cx),
            Act::CancelUpload(pending) => {
                if self.live {
                    messaging::cancel_upload(&pending);
                }
            }
            Act::CancelDownload(att) => {
                if self.live {
                    backend::attachments::cancel(&att);
                } else {
                    self.media.borrow_mut().started.remove(&att);
                }
                cx.notify();
            }
            Act::RevealMedia(att) => {
                self.media.borrow_mut().revealed.insert(att);
                cx.notify();
            }
            Act::OpenFile(att) => self.open_file(id, att, cx),
            Act::OpenApp(app, href) => {
                if let Some(att) = self.message(&app).and_then(|m| m.attachments.into_iter().find(|a| a.webxdc_topic.is_some())) {
                    self.launch_miniapp(app, att, href, cx);
                }
            }
            Act::RevealFile(att) => self.reveal_attachment(id, att, cx),
            Act::CopyFile(att) => self.copy_attachment(id, att, cx),
            Act::XdcUrl(url) => self.fetch_xdc_url(id, url, cx),
            Act::OpenXdcUrl(url) => self.open_xdc_url(id, url, cx),
            Act::Audio(att, crate::audio::Act::Art | crate::audio::Act::Album(crate::audio::AlbumAct::Art)) => {
                self.view_art(&att, window, cx)
            }
            Act::Audio(att, crate::audio::Act::Translate(a)) => self.voice_translate_act(&att, a, cx),
            Act::Audio(att, a) => {
                if matches!(a, crate::audio::Act::Toggle) {
                    self.yield_popout(crate::popout::Kind::Audio, &att);
                }
                self.audio_act(id, att, a, cx)
            }
            Act::Video(att, a) => {
                if matches!(a, crate::video::Act::Toggle) {
                    self.yield_popout(crate::popout::Kind::Video, &att);
                }
                self.video_act(id, att, a, cx)
            }
            Act::Model(att, a) => {
                if self.media.borrow_mut().models.act(&att, &a) {
                    self.open_model(id, att, window, cx);
                }
                cx.notify();
            }
            Act::View(open) => self.open_viewer(open, window, cx),
            Act::React => self.toggle_picker(Some(id), window, cx),
            Act::ReactionHover(emoji, on) => {
                self.rx_gen += 1;
                if !on {
                    self.rx_hover = None;
                    if self.reaction_tip.take().is_some() {
                        cx.notify();
                    }
                    return;
                }
                self.rx_hover = Some((id.clone(), emoji.clone()));
                let at = self.rx_gen;
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(std::time::Duration::from_millis(500)).await;
                    this.update(cx, |this, cx| {
                        if this.rx_gen == at && this.reaction_details.is_none() && this.rx_hover.as_ref() == Some(&(id.clone(), emoji.clone())) {
                            this.reaction_tip = Some(crate::reactpop::Pop::new(id, emoji));
                            cx.notify();
                        }
                    })
                    .ok();
                })
                .detach();
            }
            Act::PollVoters => {
                self.reaction_tip = None;
                self.reaction_details = Some(crate::reactpop::Pop::poll(id));
                cx.notify();
            }
            Act::ReactionDetails(emoji) => {
                self.rx_gen += 1;
                self.reaction_tip = None;
                self.reaction_details = Some(crate::reactpop::Pop::new(id, emoji));
                cx.notify();
            }
            Act::ReactionPress(emoji, down) => {
                self.rx_gen += 1;
                if !down {
                    return;
                }
                self.rx_long = false;
                let at = self.rx_gen;
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(std::time::Duration::from_millis(500)).await;
                    this.update(cx, |this, cx| {
                        if this.rx_gen == at {
                            this.rx_long = true;
                            this.reaction_tip = None;
                            this.reaction_details = Some(crate::reactpop::Pop::new(id, emoji));
                            cx.notify();
                        }
                    })
                    .ok();
                })
                .detach();
            }
            Act::Unreact(emoji) => {
                if std::mem::take(&mut self.rx_long) {
                    return;
                }
                self.unreact(id, emoji, cx);
            }
            Act::ReactWith(emoji) => {
                if std::mem::take(&mut self.rx_long) {
                    return;
                }
                // Joining a custom reaction sends the picture it was made with.
                let url = self.message(&id).and_then(|m| {
                    m.reactions
                        .iter()
                        .find(|r| r.emoji == emoji)
                        .and_then(|r| r.emoji_url.clone())
                });
                self.react(id, emoji, url, cx);
            }
            Act::Reply => {
                let Some(m) = self.message(&id) else { return };
                let author = if m.mine {
                    self.store.borrow().my_npub.clone()
                } else {
                    m.npub
                        .clone()
                        .unwrap_or_else(|| self.open.as_deref().unwrap_or_default().to_string())
                };
                let name = self.store.borrow().name(&author);
                let tags = m.emoji_tags.iter().map(|t| (t.shortcode.clone(), crate::timeline::emoji_source(&self.store.borrow(), &t.url))).collect();
                let snippet = if !m.content.is_empty() {
                    self.store.borrow().resolve_mentions(&m.content, None)
                } else if let Some(a) = m.attachments.first() {
                    data::file_type(&a.extension).1.to_string()
                } else {
                    String::new()
                };
                self.mode = Mode::Reply { id, name, snippet, tags };
                window.focus(&self.input.read(cx).focus_handle(cx), cx);
                cx.notify();
            }
            Act::Edit => {
                let Some(m) = self.message(&id) else { return };
                // A half-typed message, or a reply being drafted, waits out the edit.
                if !matches!(self.mode, Mode::Edit { .. }) {
                    let text = self.input.read(cx).text().to_string();
                    let reply = matches!(self.mode, Mode::Reply { .. });
                    self.edit_held = (!text.trim().is_empty() || reply)
                        .then(|| (text, if reply { self.mode.clone() } else { Mode::Normal }));
                }
                self.mode = Mode::Edit { id };
                self.input
                    .update(cx, |input, cx| input.set_text(&m.content, cx));
                window.focus(&self.input.read(cx).focus_handle(cx), cx);
                cx.notify();
            }
            Act::Retry => {
                let Some(chat) = self.open.clone() else {
                    return;
                };
                if !self.live {
                    return;
                }
                let Some(m) = self.message(&id) else { return };
                // Back to pending at once, so a slow resend doesn't invite another tap.
                self.set_send_state(&chat, &id, false, true);
                let chat = chat.to_string();
                let rx = backend::run(backend::actions::retry(chat.clone(), id.clone()));
                cx.spawn(async move |this, cx| {
                    let res = rx.await.unwrap_or_else(|_| Err("cancelled".into()));
                    this.update(cx, |this, cx| match res {
                        Ok(true) => {}
                        // Nothing retained: drop the row and send the text fresh.
                        Ok(false) => {
                            let _ = backend::run(async move {
                                backend::actions::delete_failed(id).await?;
                                messaging::send(chat, m.content, m.replied_to, None).await
                            });
                        }
                        Err(e) => {
                            this.set_send_state(&chat, &id, true, false);
                            if e == backend::community_files::RETRY_FILE_MISSING {
                                this.notice(&t::msg_retry_impossible(), t::msg_retry_file_missing().into(), cx);
                            }
                            cx.notify();
                        }
                    })
                    .ok();
                })
                .detach();
                cx.notify();
            }
            Act::Delete => {
                let failed = self.message(&id).is_some_and(|m| m.mine && m.failed);
                let meta = self.delete_meta.borrow().get(&id).copied();
                if let Some(o) = meta.filter(|_| !failed) {
                    if o.mine {
                        return self.message_menu_act(id, msgmenu_ops::MsgAct::Delete { limited: o.limited, attachments: o.attachments }, window, cx);
                    }
                    if o.hide && self.message(&id).is_some_and(|m| !m.mine) && self.open.as_deref().is_some_and(|c| self.store.borrow().community_of(c).is_some()) {
                        return self.message_menu_act(id, msgmenu_ops::MsgAct::Hide, window, cx);
                    }
                }
                let mut p = kit::Popup::notice(t::msg_delete_title());
                p.text = Some(t::msg_delete_text());
                p.confirm = t::dialog_confirm();
                p.cancel = Some(t::dialog_cancel());
                self.popup = Some((p, PopupAct::Delete { id, failed }));
                cx.notify();
            }
        }
    }

    /// A backend result whose failure the user should see.
    fn report(
        &self,
        rx: futures::channel::oneshot::Receiver<Result<(), String>>,
        title: SharedString,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            if let Ok(Err(e)) = rx.await {
                this.update(cx, |this, cx| this.notice(&title, e, cx)).ok();
            }
        })
        .detach();
    }

    /// Open the emoji picker for a reaction to `target`, or for the composer; again closes it.
    fn toggle_picker(
        &mut self,
        target: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The press that dismissed it by landing outside is the same one that would reopen it.
        if self.picker_open || self.picker_closed.elapsed() < std::time::Duration::from_millis(200)
        {
            self.close_picker(window, cx);
            return;
        }
        self.picker_open = true;
        self.picker_in = web_time::Instant::now();
        self.picker_out = None;
        self.picker = target.clone();
        let picker = self.emoji_picker.clone();
        let reaction = target.is_some();
        picker.update(cx, |p, cx| {
            p.reset(reaction, std::collections::HashMap::new(), window, cx);
            p.prefetch_gifs(cx);
        });
        if self.live {
            self.load_equipped(true, cx);
            let rx = backend::run(async {
                (
                    backend::actions::emoji_usage(),
                    backend::actions::kaomoji_recents(),
                )
            });
            cx.spawn(async move |_, cx| {
                let Ok((used, kaomoji)) = rx.await else {
                    return;
                };
                picker.update(cx, |p, cx| {
                    p.set_usage(used, cx);
                    p.set_kaomoji_recents(kaomoji, cx);
                });
            })
            .detach();
        }
        cx.notify();
    }

    /// The status dialog's emoji button: the picker without GIFs, the dialog yielding the bottom.
    fn toggle_status_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.picker_open {
            self.close_picker(window, cx);
            return;
        }
        self.toggle_picker(None, window, cx);
        self.picker_status = true;
        self.emoji_picker.update(cx, |p, cx| {
            p.no_gifs = true;
            cx.notify();
        });
    }

    /// `.emoji-picker` over the composer, sliding up from its own height as it fades in, and
    /// back down as it goes (`transform 0.3s cubic-bezier(0.4, 0, 0.2, 1), opacity 0.3s ease`).
    /// With whether it lights the composer's emoji button, and whether it centres.
    fn composer_picker(&self, window: &mut Window) -> Option<(AnyElement, bool, bool)> {
        let open = self.picker_open && !self.picker_status;
        let leaving = self.picker_out.map(|t| t.elapsed().as_secs_f32() / 0.3).filter(|k| *k < 1.);
        let (slide, fade) = match (open, leaving) {
            (true, _) => {
                let k = (self.picker_in.elapsed().as_secs_f32() / 0.3).min(1.);
                (kit::bezier(0.4, 0., 0.2, 1.)(k), kit::bezier(0.25, 0.1, 0.25, 1.)(k))
            }
            (false, Some(k)) => (1. - kit::bezier(0.4, 0., 0.2, 1.)(k), 1. - kit::bezier(0.25, 0.1, 0.25, 1.)(k)),
            (false, None) => return None,
        };
        if fade < 1. {
            window.request_animation_frame();
        }
        let el = gpui::zoom(self.emoji_picker.clone()).shift_rel(0., 1. - slide).opacity(fade);
        let el = gpui::pass_through(el, !open).into_any_element();
        Some((el, open && self.picker.is_none(), f32::from(window.viewport_size().width) < 700.))
    }

    fn close_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.picker_open {
            return;
        }
        self.picker_open = false;
        if !self.picker_status {
            self.picker_out = Some(web_time::Instant::now());
        }
        self.picker = None;
        self.picker_closed = web_time::Instant::now();
        self.emoji_picker.update(cx, |p, cx| p.leave_creator(cx));
        let field = if std::mem::take(&mut self.picker_status) {
            self.status.clone()
        } else {
            None
        };
        window.focus(
            &field
                .unwrap_or_else(|| self.input.clone())
                .read(cx)
                .focus_handle(cx),
            cx,
        );
        cx.notify();
    }

    fn react(&mut self, id: String, emoji: String, url: Option<String>, cx: &mut Context<Self>) {
        let Some(chat) = self.open.clone() else {
            return;
        };
        if !self.store.borrow().can_react(&chat) {
            return self.show_toast(&t::msg_react_denied(), cx);
        }
        // Shown at once; the relay's echo replaces the message, this guess with it.
        let me = self.store.borrow().my_npub.clone();
        let local = format!("local-{}", vector_core::simd::hex::bytes_to_hex_string(&rand::random::<[u8; 8]>()));
        if let Some(m) = self
            .store
            .borrow_mut()
            .chat_mut(&chat)
            .and_then(|c| c.messages.iter_mut().find(|m| m.id == id))
        {
            m.reactions.push(vector_core::types::Reaction {
                id: local.clone(),
                reference_id: id.clone(),
                author_id: me,
                emoji: emoji.clone(),
                emoji_url: url.clone(),
            });
        }
        self.refresh_rows(false);
        if self.live {
            let rx = backend::run(backend::actions::react(chat.to_string(), id.clone(), emoji, url));
            cx.spawn(async move |this, cx| {
                if let Ok(Err(e)) = rx.await {
                    this.update(cx, |this, cx| {
                        if let Some(m) = this
                            .store
                            .borrow_mut()
                            .chat_mut(&chat)
                            .and_then(|c| c.messages.iter_mut().find(|m| m.id == id))
                        {
                            m.reactions.retain(|r| r.id != local);
                        }
                        this.refresh_rows(false);
                        this.show_toast(&t::msg_react_not_sent(e), cx);
                    })
                    .ok();
                }
            })
            .detach();
        }
        cx.notify();
    }

    fn unreact(&mut self, id: String, emoji: String, cx: &mut Context<Self>) {
        let Some(chat) = self.open.clone() else { return };
        let me = self.store.borrow().my_npub.clone();
        let mut store = self.store.borrow_mut();
        let Some(m) = store.chat_mut(&chat).and_then(|c| c.messages.iter_mut().find(|m| m.id == id)) else { return };
        let Some(at) = m.reactions.iter().position(|r| r.emoji == emoji && r.author_id == me) else { return };
        if self.live {
            let rid = m.reactions[at].id.clone();
            drop(store);
            let rx = backend::run(backend::actions::unreact(rid));
            self.report(rx, t::msg_react_failed(), cx);
        } else {
            m.reactions.remove(at);
            drop(store);
            self.refresh_rows(false);
        }
        cx.notify();
    }

    /// A custom emoji: `:code:` into the draft, or a reaction carrying its picture.
    fn picked_custom(
        &mut self,
        code: String,
        url: String,
        shift: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let literal = format!(":{code}:");
        self.emoji_picker.update(cx, |p, _| p.bump(&literal));
        if self.live {
            let (c, u) = (code.clone(), url.clone());
            let _ = backend::run(async move { backend::actions::bump_custom_emoji(&c, &u) });
        }
        if self.picker_status {
            if let Some(field) = self.status.clone() {
                field.update(cx, |input, cx| input.insert_spaced(&literal, window, cx));
            }
            if !shift {
                self.close_picker(window, cx);
            }
            return;
        }
        match self.picker.clone() {
            Some(id) => {
                let me = self.store.borrow().my_npub.clone();
                let already = self.message(&id).is_some_and(|m| {
                    m.reactions
                        .iter()
                        .any(|r| r.author_id == me && r.emoji == literal)
                });
                if !already {
                    self.react(id, literal, Some(url), cx);
                }
            }
            None => self
                .input
                .update(cx, |input, cx| input.insert_spaced(&literal, window, cx)),
        }
        if !shift {
            self.close_picker(window, cx);
        }
    }

    fn picked(&mut self, emoji: String, shift: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.emoji_picker.update(cx, |p, _| p.bump(&emoji));
        if self.live {
            let e = emoji.clone();
            let _ = backend::run(async move { backend::actions::bump_emoji(&e) });
        }
        if self.picker_status {
            if let Some(field) = self.status.clone() {
                let plain = crate::emoji::plain_text_symbols(&emoji).into_owned();
                field.update(cx, |input, cx| input.insert_spaced(&plain, window, cx));
            }
            if !shift {
                self.close_picker(window, cx);
            }
            return;
        }
        match self.picker.clone() {
            Some(id) => {
                let me = self.store.borrow().my_npub.clone();
                let already = self.message(&id).is_some_and(|m| {
                    m.reactions
                        .iter()
                        .any(|r| r.author_id == me && r.emoji == emoji)
                });
                if !already {
                    self.on_act(id, timeline::Act::ReactWith(emoji), window, cx);
                }
            }
            None => self.input.update(cx, |input, cx| {
                input.insert_spaced(&crate::emoji::plain_text_symbols(&emoji), window, cx)
            }),
        }
        if !shift {
            self.close_picker(window, cx);
        }
    }

    /// Fetch an attachment; its events paint the progress and the result.
    pub fn start_download(
        &mut self,
        msg_id: String,
        att_id: String,
        auto: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(chat) = self.open.clone() else {
            return;
        };
        if self.store.borrow().chat(&chat).is_some_and(|c| self.store.borrow().is_request(c)) {
            if !auto {
                self.show_toast(&t::msg_accept_to_download(), cx);
            }
            return;
        }
        {
            let mut media = self.media.borrow_mut();
            if !media.started.insert(att_id.clone()) {
                return;
            }
            media.failed.remove(&att_id);
        }
        cx.notify();
        if !self.live {
            return;
        }
        let rx = backend::run(backend::attachments::download(
            chat.to_string(),
            msg_id,
            att_id.clone(),
            auto,
        ));
        cx.spawn(async move |this, cx| {
            let _ = rx.await;
            this.update(cx, |this, cx| {
                this.media.borrow_mut().started.remove(&att_id);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A file on this device: shown in its folder, or a held one saved where the user picks.
    fn audio_input(&self, msg_id: &str, att_id: &str) -> Option<crate::audio::AudioInputSpec> {
        let att = self
            .message(msg_id)?
            .attachments
            .into_iter()
            .find(|a| a.id == att_id)?;
        if att.resident || att.path.is_empty() {
            return vector_core::simd::hex::hex_to_bytes_32_checked(&att.id)
                .map(crate::audio::AudioInputSpec::Held);
        }
        let path = std::path::PathBuf::from(&att.path);
        Some(crate::audio::AudioInputSpec::File(if path.is_absolute() {
            path
        } else {
            self.store.borrow().media_root.join(path)
        }))
    }

    fn audio_act(
        &mut self,
        msg: String,
        att: String,
        act: crate::audio::Act,
        cx: &mut Context<Self>,
    ) {
        let Some(input) = self.audio_input(&msg, &att) else {
            return;
        };
        let work = self.media.borrow_mut().audio.act(&msg, &att, input, act);
        if let Some(w) = work {
            self.audio_work(vec![w], cx);
        }
        cx.notify();
    }

    /// A track's cover art, full size in the viewer.
    pub(crate) fn view_art(&mut self, att: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(art) = self.media.borrow().audio.tags(att).and_then(|t| t.cover.clone()) else { return };
        let s = art.size(0);
        let open = crate::viewer::Open { image: art, w: s.width.0 as u32, h: s.height.0 as u32, full: None };
        self.on_act(String::new(), timeline::Act::View(open), window, cx);
    }

    /// A model's source for a new view: its file, or what holds it for this account.
    pub(crate) fn model_src(&self, att: &vector_core::types::Attachment) -> Option<crate::model3d::Src> {
        if (att.resident || att.path.is_empty())
            && let Some(h) = vector_core::simd::hex::hex_to_bytes_32_checked(&att.id)
        {
            return vector_core::media::open(&h).map(crate::model3d::Src::Held);
        }
        let p = std::path::PathBuf::from(&att.path);
        Some(crate::model3d::Src::File(if p.is_absolute() { p } else { self.store.borrow().media_root.join(p) }))
    }

    fn open_model(&mut self, msg: String, att_id: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(att) = self.message(&msg).and_then(|m| m.attachments.into_iter().find(|a| a.id == att_id)) else { return };
        let Some(src) = self.model_src(&att) else { return };
        use crate::model3d::viewer::FileAction;
        let file = Some(match () {
            _ if cfg!(target_os = "android") => FileAction::Share,
            _ if att.resident => FileAction::Save,
            _ => FileAction::Reveal,
        });
        let ext = att.extension.to_ascii_lowercase();
        let viewer = cx.new(|cx| crate::model3d::viewer::ModelViewer::new(src, &ext, att.name.clone(), file, window, cx));
        cx.subscribe_in(&viewer, window, |app, _, e: &crate::model3d::viewer::Event, window, cx| match e {
            crate::model3d::viewer::Event::Closed => {
                if let Some((viewer, ..)) = app.model_viewer.take() {
                    // Its frames leave the atlas with it.
                    let gone: Vec<_> = viewer.update(cx, |v, _| v.images());
                    for image in gone {
                        let _ = window.drop_image(image);
                    }
                }
                window.focus(&app.input.focus_handle(cx), cx);
                cx.notify();
            }
            crate::model3d::viewer::Event::File => {
                if let Some((_, msg, att)) = app.model_viewer.clone() {
                    if cfg!(target_os = "android") {
                        app.hand_out_attachment(msg, att, true, cx);
                    } else {
                        app.reveal_attachment(msg, att, cx);
                    }
                }
            }
        })
        .detach();
        self.model_viewer = Some((viewer, msg, att_id));
        cx.notify();
    }

    /// The clip filling the window, fitted to it on black, its controls as in the row.
    fn video_full_overlay(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let media = self.media.borrow();
        let (att, input) = media.videos.full.clone()?;
        let clip = media.videos.clip(&att)?;
        let view = window.viewport_size();
        let (vw, vh) = (f32::from(view.width), f32::from(view.height));
        let aspect = clip.aspect();
        let w = vw.min(vh * aspect);
        let me = cx.entity().downgrade();
        let key = att.clone();
        let on: crate::video::OnAct = Rc::new(move |a, _, cx| {
            me.update(cx, |app, cx| {
                app.media.borrow_mut().videos.act(&key, input.clone(), a);
                cx.notify();
            })
            .ok();
        });
        Some(
            gpui::deferred(
                div()
                    .absolute()
                    .inset_0()
                    .bg(gpui::black())
                    .occlude()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(crate::video::view(&format!("full-{att}"), clip, false, Some((w, w / aspect)), (0., 0.), on)),
            )
            .with_priority(30)
            .into_any_element(),
        )
    }

    /// Whether every clip that plays is drawn by the open chat's timeline: none fills the window
    /// or floats, and nothing covers the chat.
    fn clips_in_timeline(&self, media: &crate::media::Media) -> bool {
        media.videos.full.is_none()
            && self.open.is_some()
            && self.settings.is_none()
            && self.nexus.is_none()
            && !self.popout.item.as_ref().is_some_and(|i| i.kind == crate::popout::Kind::Video)
    }

    /// A playing clip's next redraw: the next vsync when due within one, else a timer for its
    /// next frame, so a 30 fps clip redraws 30 times a second whatever the display's rate.
    fn clip_wake(&self, due: std::time::Duration, window: &mut Window, cx: &mut Context<Self>) {
        if due <= std::time::Duration::from_millis(6) {
            window.request_animation_frame();
            return;
        }
        let at = web_time::Instant::now() + due;
        if self.clip_wake_at.get().is_some_and(|t| t <= at + std::time::Duration::from_millis(1)) {
            return;
        }
        self.clip_wake_at.set(Some(at));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(due).await;
            this.update(cx, |app, cx| {
                if app.clip_wake_at.get() == Some(at) {
                    app.clip_wake_at.set(None);
                }
                if app.clips_in_timeline(&app.media.borrow()) {
                    crate::pane::notify(&app.panes.timeline, cx);
                } else {
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn video_act(&mut self, msg: String, att: String, act: crate::video::Act, cx: &mut Context<Self>) {
        let embed = att.strip_prefix("embed:").map(|url| match self.media.borrow().embed_videos.get(url) {
            Some(crate::embeds::VideoState::Ready(spec)) => Some(spec.clone()),
            _ => None,
        });
        let input = embed.unwrap_or_else(|| self.audio_input(&msg, &att));
        let to_full = matches!(act, crate::video::Act::Fullscreen);
        self.media.borrow_mut().videos.act(&att, input, act);
        // A clip in the chat redraws the timeline; one going to or from full screen, the app.
        if to_full || !self.clips_in_timeline(&self.media.borrow()) {
            cx.notify();
        } else {
            crate::pane::notify(&self.panes.timeline, cx);
        }
    }

    fn video_work(&mut self, work: Vec<crate::video::Work>, cx: &mut Context<Self>) {
        let held = cx.frame_hold_deadline().is_some();
        for w in work {
            let local = !matches!(&w, crate::video::Work::Probe(_, crate::audio::AudioInputSpec::Stream(_), _));
            let mut rx = crate::video::run(w);
            let this = cx.entity().downgrade();
            // A held frame shows the posters it asked for from disk.
            cx.wait_in_hold(move |cx, deadline| {
                if held && local && let Some(done) = kit::recv_until(&mut rx, deadline) {
                    return this.update(cx, |this, cx| this.video_done(done, cx)).is_ok();
                }
                cx.spawn(async move |cx| {
                    let Ok(done) = rx.await else { return };
                    this.update(cx, |this, cx| this.video_done(done, cx)).ok();
                })
                .detach();
                false
            });
        }
    }

    fn video_done(&mut self, done: crate::video::WorkDone, cx: &mut Context<Self>) {
        let crate::video::WorkDone::Probed(att, info) = done;
        let mut media = self.media.borrow_mut();
        let ok = info.is_some();
        media.videos.probed(att.clone(), info);
        // A video fetched by a tap plays as soon as it can.
        if let Some(url) = att.strip_prefix("embed:")
            && media.embed_autoplay.remove(url)
            && ok
            && let Some(crate::embeds::VideoState::Ready(spec)) = media.embed_videos.get(url)
        {
            let spec = spec.clone();
            media.videos.act(&att, Some(spec), crate::video::Act::Toggle);
        }
        drop(media);
        self.refresh_rows(false);
        cx.notify();
    }

    fn audio_work(&mut self, work: Vec<crate::audio::Work>, cx: &mut Context<Self>) {
        for w in work {
            let rx = crate::audio::run(w);
            cx.spawn(async move |this, cx| {
                let Ok(done) = rx.await else { return };
                this.update(cx, |this, cx| {
                    let mut media = this.media.borrow_mut();
                    match done {
                        crate::audio::WorkDone::Probed(att, ms) => media.audio.probed(att, ms),
                        crate::audio::WorkDone::Loaded(att, res) => media.audio.loaded(&att, res),
                        crate::audio::WorkDone::Tags(att, tags) => media.audio.read_tags(att, tags),
                        crate::audio::WorkDone::Transcribed(att, res) => {
                            if let Some((source, t)) = media.audio.transcribed(&att, res) {
                                this.translations.borrow_mut().put(&crate::translation::voice_key(&att), source, t.from, t.to, t.text);
                            }
                        }
                    }
                    drop(media);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    /// A voice message that ended hands on to the next one in its chat.
    fn on_audio_event(&mut self, name: &str, v: serde_json::Value, cx: &mut Context<Self>) {
        if name == "audio_ended"
            && self.rec.source.is_some()
            && v.get("id").and_then(Value::as_u64) == self.rec.source.map(u64::from)
        {
            self.rec.ended();
        }
        if name == "whisper_download_progress"
            && let Some(d) = self.settings.as_mut().and_then(|s| s.voice.as_mut()).and_then(|v| v.download.as_mut())
        {
            let mb = |k: &str| v.get(k).and_then(Value::as_f64).filter(|b| *b > 0.).map(|b| b / (1024. * 1024.));
            *d = match (mb("downloaded_bytes"), mb("total_bytes")) {
                (Some(a), Some(b)) => t::progress_mb(a, b).into(),
                _ => format!("{}%", v.get("progress").and_then(Value::as_f64).unwrap_or(0.).round()),
            };
        }
        let ended = self.media.borrow_mut().audio.on_event(name, &v);
        cx.notify();
        let Some(att) = ended else { return };
        let floating = self.popout.item.as_ref().filter(|i| i.att == att).map(|i| i.chat.clone());
        let Some(chat) = floating.clone().or_else(|| self.open.as_ref().map(|s| s.to_string())) else { return };
        let next = (|| {
            let store = self.store.borrow();
            let chat = store.chat(&chat)?;
            let at = chat
                .messages
                .iter()
                .position(|m| m.attachments.iter().any(|a| a.id == att))?;
            let voice = |a: &vector_core::Attachment| {
                a.name.is_empty()
                    && (a.downloaded || crate::attachments::held(a))
                    && crate::audio::EXTENSIONS.contains(&a.extension.to_ascii_lowercase().as_str())
            };
            if !chat.messages[at].attachments.iter().any(|a| a.id == att && voice(a)) {
                return None;
            }
            chat.messages.get(at + 1).and_then(|m| {
                m.attachments
                    .iter()
                    .find(|a| voice(a))
                    .map(|a| (m.id.clone(), a.id.clone()))
            })
        })();
        if floating.is_some() {
            match &next {
                Some((msg, att)) => {
                    if let Some(i) = self.popout.item.as_mut() {
                        i.msg = msg.clone();
                        i.att = att.clone();
                    }
                }
                None => {
                    self.popout.close();
                }
            }
        }
        if let Some((msg, att)) = next {
            self.audio_act(msg, att, crate::audio::Act::Toggle, cx);
        }
    }

    fn open_file(&mut self, msg_id: String, att_id: String, cx: &mut Context<Self>) {
        let Some(att) = self
            .message(&msg_id)
            .and_then(|m| m.attachments.into_iter().find(|a| a.id == att_id))
        else {
            return;
        };
        if att.extension.eq_ignore_ascii_case("xdc") {
            self.launch_miniapp(msg_id, att, None, cx);
            return;
        }
        if !att.resident && !att.path.is_empty() {
            let path = std::path::PathBuf::from(&att.path);
            let path = if path.is_absolute() {
                path
            } else {
                self.store.borrow().media_root.join(path)
            };
            cx.reveal_path(&path);
            return;
        }
        if !self.live {
            return;
        }
        let name = if att.name.is_empty() {
            format!("{}.{}", &att.id[..16.min(att.id.len())], att.extension)
        } else {
            att.name.clone()
        };
        self.save_resident(att.id, name, cx);
    }

    /// A file held in the app's own storage, saved where the user picks.
    fn save_resident(&mut self, id: String, name: String, cx: &mut Context<Self>) {
        let Some(hash) = vector_core::simd::hex::hex_to_bytes_32_checked(&id) else {
            return;
        };
        // Show in Gallery sends pictures and videos straight to the public folder; anything else
        // asks where.
        #[cfg(target_os = "android")]
        {
            let public = backend::run(backend::mediaport::saves_public(hash, name.clone()));
            cx.spawn(async move |this, cx| {
                if public.await.unwrap_or(false) {
                    let rx = backend::run(backend::mediaport::save_public(hash, name));
                    let Ok(result) = rx.await else { return };
                    this.update(cx, |this, cx| match result {
                        Ok(folder) => this.show_toast(&t::msg_saved_to(folder), cx),
                        Err(e) => this.notice(&t::msg_save_failed(), e, cx),
                    })
                    .ok();
                    return;
                }
                let Ok(pick) = this.update(cx, |_, cx| cx.prompt_for_new_path(std::path::Path::new(""), Some(&name))) else { return };
                let uri = match pick.await {
                    Ok(Ok(Some(uri))) => uri.to_string_lossy().into_owned(),
                    Ok(Err(e)) => {
                        this.update(cx, |this, cx| this.notice(&t::msg_save_failed(), e.to_string(), cx)).ok();
                        return;
                    }
                    _ => return,
                };
                let rx = backend::run(backend::mediaport::save_document(hash, uri));
                if let Ok(Err(e)) = rx.await {
                    this.update(cx, |this, cx| this.notice(&t::msg_save_failed(), e, cx)).ok();
                }
            })
            .detach();
        }
        #[cfg(target_family = "wasm")]
        {
            let rx = backend::run(async move {
                backend::attachments::bytes(Some(hash), String::new()).await.ok_or(t::msg_file_gone().to_string())
            });
            cx.spawn(async move |this, cx| match rx.await {
                Ok(Ok(bytes)) => backend::webpick::save(&name, &bytes),
                Ok(Err(e)) => {
                    this.update(cx, |this, cx| this.notice(&t::msg_save_failed(), e, cx)).ok();
                }
                Err(_) => {}
            })
            .detach();
        }
        #[cfg(not(any(target_os = "android", target_family = "wasm")))]
        {
            let dir = dirs::download_dir().unwrap_or_else(std::env::temp_dir);
            let pick = cx.prompt_for_new_path(&dir, Some(&name));
            cx.spawn(async move |this, cx| {
                let Ok(Ok(Some(dest))) = pick.await else {
                    return;
                };
                let rx = backend::run(async move {
                    let bytes = backend::attachments::bytes(Some(hash), String::new())
                        .await
                        .ok_or(t::msg_file_gone().to_string())?;
                    tokio::fs::write(&dest, bytes)
                        .await
                        .map_err(|e| e.to_string())
                });
                if let Ok(Err(e)) = rx.await {
                    this.update(cx, |this, cx| this.notice(&t::msg_save_failed(), e.to_string(), cx))
                        .ok();
                }
            })
            .detach();
        }
    }

    /// Mini App cards' summaries and document names, as their instances last stored them.
    fn read_cards(&mut self, topics: Vec<String>, cx: &mut Context<Self>) {
        let rx = backend::run(async move {
            topics
                .into_iter()
                .filter_map(|t| vector_core::db::xdc_state::instance(&t).ok().flatten())
                .map(|i| (i.topic, i.summary, i.document))
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let Ok(cards) = rx.await else { return };
            this.update(cx, |this, cx| {
                let mut media = this.media.borrow_mut();
                let mut changed = false;
                for (topic, summary, document) in cards {
                    let live = media.xdc_live.entry(topic).or_default();
                    changed |= live.summary != summary || live.document != document;
                    (live.summary, live.document) = (summary, document);
                }
                drop(media);
                if changed {
                    this.refresh_rows(false);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Mini App cards' names and icons, read from their packages.
    fn read_packages(&mut self, list: Vec<(String, crate::media::Source)>, cx: &mut Context<Self>) {
        for (att, src) in list {
            let rx = backend::run(async move {
                let file = match src {
                    crate::media::Source::File(p) => p.to_string_lossy().into_owned(),
                    crate::media::Source::Held(h) => vector_core::media::MediaRef::held(&h),
                };
                crate::miniapp::info(file).await
            });
            cx.spawn(async move |this, cx| {
                let Ok(Ok(info)) = rx.await else { return };
                this.update(cx, |this, cx| {
                    this.media.borrow_mut().xdc.insert(att, Some(info));
                    this.refresh_rows(false);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    /// Mini App links' cache probes: a link already fetched for its message shows its card.
    fn probe_xdc_urls(&mut self, list: Vec<(String, String)>, cx: &mut Context<Self>) {
        for (msg, url) in list {
            let key = crate::attachments::xdc_url_key(&msg, &url);
            let rx = backend::run(backend::xdcurl::resolve(url, msg, false));
            cx.spawn(async move |this, cx| {
                let found = rx.await.ok().and_then(Result::ok).flatten();
                this.update(cx, |this, cx| {
                    let mut media = this.media.borrow_mut();
                    if matches!(media.xdc_urls.get(&key), Some(crate::attachments::XdcUrl::Probing)) {
                        media.xdc_urls.insert(key, found.map_or(crate::attachments::XdcUrl::Absent, crate::attachments::XdcUrl::Ready));
                        drop(media);
                        this.refresh_rows(false);
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
    }

    fn fetch_xdc_url(&mut self, msg: String, url: String, cx: &mut Context<Self>) {
        use crate::attachments::XdcUrl;
        if !self.live {
            return;
        }
        let key = crate::attachments::xdc_url_key(&msg, &url);
        {
            let mut media = self.media.borrow_mut();
            if matches!(media.xdc_urls.get(&key), Some(XdcUrl::Fetching | XdcUrl::Ready(_))) {
                return;
            }
            media.xdc_urls.insert(key.clone(), XdcUrl::Fetching);
            media.transfers.insert(url.clone(), Default::default());
        }
        self.refresh_rows(false);
        cx.notify();
        let rx = backend::run(backend::xdcurl::resolve(url.clone(), msg, true));
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err(t::backend_stopped().into()));
            this.update(cx, |this, cx| {
                let mut media = this.media.borrow_mut();
                media.transfers.remove(&url);
                let state = match result {
                    Ok(Some(r)) => XdcUrl::Ready(r),
                    Ok(None) => XdcUrl::Failed(t::miniapp_not_found().into()),
                    Err(e) => XdcUrl::Failed(e),
                };
                media.xdc_urls.insert(key, state);
                drop(media);
                this.refresh_rows(false);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A fetched Mini App link opens as an attachment would, its session keyed to the message.
    fn open_xdc_url(&mut self, msg: String, url: String, cx: &mut Context<Self>) {
        let key = crate::attachments::xdc_url_key(&msg, &url);
        let Some(crate::attachments::XdcUrl::Ready(r)) = self.media.borrow().xdc_urls.get(&key).cloned() else { return };
        if !self.live {
            return;
        }
        let att = vector_core::Attachment {
            id: format!("xdcurl:{key}"),
            extension: "xdc".into(),
            webxdc_topic: Some(r.topic.clone()),
            ..Default::default()
        };
        let src = r.path.to_string_lossy().into_owned();
        self.app_perm_gate(
            backend::market::Ask::File(src.clone()),
            move |this, cx| this.realtime_gate(src.clone(), move |this, cx| this.launch_miniapp_now(msg, src, att, None, cx), cx),
            cx,
        );
    }

    /// A Mini App attachment opens in its own window, keyed to this chat and message.
    fn launch_miniapp(&mut self, msg_id: String, att: vector_core::Attachment, href: Option<String>, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        let file = (!att.resident && !att.path.is_empty()).then(|| {
            let path = std::path::PathBuf::from(&att.path);
            if path.is_absolute() {
                path
            } else {
                self.store.borrow().media_root.join(path)
            }
        });
        let hash = vector_core::simd::hex::hex_to_bytes_32_checked(&att.id);
        let src = match (&file, hash) {
            (Some(f), _) => f.to_string_lossy().into_owned(),
            (None, Some(h)) => vector_core::media::MediaRef::held(&h),
            (None, None) => return self.show_toast(&t::miniapp_gone(), cx),
        };
        self.app_perm_gate(
            backend::market::Ask::File(src.clone()),
            move |this, cx| {
                this.realtime_gate(src.clone(), move |this, cx| this.launch_miniapp_now(msg_id, src, att, href, cx), cx)
            },
            cx,
        );
    }

    fn launch_miniapp_now(&mut self, msg_id: String, file: String, att: vector_core::Attachment, href: Option<String>, cx: &mut Context<Self>) {
        let chat = self.open.as_ref().map(|s| s.to_string()).unwrap_or_default();
        let topic = att.webxdc_topic.clone();
        let key = topic.clone().unwrap_or_else(|| format!("att:{}", att.id));
        let rx = backend::run(crate::miniapp::open(file, chat, msg_id, href, topic));
        cx.spawn(async move |this, cx| {
            let res = rx.await;
            this.update(cx, |this, cx| match res {
                Ok(Err(e)) => this.show_toast(&e, cx),
                Ok(Ok(())) => {
                    this.media.borrow_mut().xdc_live.entry(key).or_default().active = true;
                    this.refresh_rows(false);
                    cx.notify();
                }
                Err(_) => {}
            })
            .ok();
        })
        .detach();
    }

    fn sync_call_meter(&mut self) {
        let live = self.call.live_mic();
        if let Some(a) = self.settings.as_mut().and_then(|s| s.audio.as_mut()) {
            a.call = live;
        }
    }

    /// `promptMicAccess`: where to allow the microphone, and a way there where the OS has one.
    pub(super) fn mic_access(&mut self, cx: &mut Context<Self>) {
        let (text, can_open) = if cfg!(target_os = "macos") {
            (t::call_mic_access_text_macos(), true)
        } else if cfg!(windows) {
            (t::call_mic_access_text_windows(), true)
        } else {
            (t::call_mic_access_text_other(), false)
        };
        let mut p = kit::Popup::notice(t::call_mic_access_title());
        p.text = Some(text);
        if can_open {
            p.confirm = t::call_mic_open_settings();
            p.cancel = Some(t::dialog_cancel());
        }
        self.popup = Some((p, if can_open { PopupAct::OpenMicSettings } else { PopupAct::Notice }));
        cx.notify();
    }

    /// `humanizeUploadError`: a refused upload, titled by the kind of refusal.
    fn upload_failed(&mut self, raw: &str, cx: &mut Context<Self>) {
        let u = crate::uploaderr::humanize(raw);
        let mut p = kit::Popup::notice(u.title);
        p.text = Some(u.body.into());
        p.fine = u.fine.map(Into::into);
        if u.routing {
            let app = cx.entity().downgrade();
            p.link = Some((
                t::upload_open_routing(),
                Rc::new(move |window, cx| {
                    app.update(cx, |app, cx| {
                        app.popup = None;
                        app.open_settings_path("privacy/routing", window, cx);
                    })
                    .ok();
                }),
            ));
        }
        self.popup = Some((p, PopupAct::Notice));
        cx.notify();
    }

    /// Back from the system's battery dialog: Run in Background holds only with its exemption.
    fn battery_answered(&mut self, cx: &mut Context<Self>) {
        use crate::settings::BatteryAsk;
        let Some(b) = self.settings.as_mut().and_then(|s| s.battery.as_mut()) else { return };
        let Some(ask) = b.asked.take() else { return };
        #[cfg(target_os = "android")]
        let exempt = crate::android::battery_exempt();
        #[cfg(not(target_os = "android"))]
        let exempt = true;
        match ask {
            BatteryAsk::Warning => b.warning = !exempt,
            BatteryAsk::Enable if exempt => {
                #[cfg(target_os = "android")]
                crate::android::set_background(true);
            }
            BatteryAsk::Enable => {
                b.enabled = false;
                self.notice(&t::settings_battery_required_title(), t::settings_battery_required().into(), cx);
            }
        }
        cx.notify();
    }

    /// A notice with no icon, escaping `text`: `popupConfirm(title, escapeHtml(e), true)`.
    fn notice_plain(&mut self, title: &str, text: &str, cx: &mut Context<Self>) {
        let mut p = kit::Popup::notice(title.to_string());
        p.icon = None;
        p.text = Some(kit::escape(text).into());
        self.popup = Some((p, PopupAct::Notice));
        cx.notify();
    }

    fn notice(&mut self, title: &str, text: String, cx: &mut Context<Self>) {
        let mut p = kit::Popup::notice(title.to_string());
        p.text = Some(text.into());
        self.popup = Some((p, PopupAct::Notice));
        cx.notify();
    }

    fn answer_popup(&mut self, yes: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some((popup, act)) = self.popup.take() else {
            return;
        };
        cx.notify();
        if let PopupAct::NetKeepRealtime(kind) = act {
            self.use_network(kind, Some(yes), true, cx);
            return;
        }
        #[cfg(target_os = "android")]
        if let PopupAct::Background = act {
            crate::android::set_background(yes);
            if yes {
                crate::android::request_battery_exemption();
            }
            if let Some(s) = self.settings.as_mut() {
                s.battery = crate::settings::Battery::read();
            }
            return;
        }
        if !yes {
            return;
        }
        match act {
            PopupAct::Notice => {}
            #[cfg(target_os = "android")]
            PopupAct::Background => {}
            #[cfg(any(target_os = "android", target_family = "wasm"))]
            PopupAct::Push => self.set_push(true, cx),
            #[cfg(target_family = "wasm")]
            PopupAct::WebNotifications => backend::notify::web_request_permission(),
            PopupAct::OpenMicSettings => {
                if let Err(e) = vector_media::mic_access::open_settings() {
                    self.show_toast(&e, cx);
                }
            }
            PopupAct::MoveRelays { id, relays } => self.move_relays(id, relays, cx),
            PopupAct::NetKeepRealtime(_) => {}
            PopupAct::NetUse(kind) => self.use_network(kind, None, true, cx),
            PopupAct::NetI2pOnly => self.set_i2p_only(true, cx),
            PopupAct::NetOpRemove(i) => self.remove_outproxy(i, cx),
            PopupAct::NetOpReset => self.save_outproxies(None, false, cx),
            PopupAct::OpenWeb(url) => cx.open_url(&url),
            PopupAct::DeleteChannel { community, channel, category } => {
                self.delete_channel(community, channel, category, cx)
            }
            PopupAct::LeaveCommunity { id, name, owner } => {
                if owner
                    && popup
                        .input
                        .as_ref()
                        .is_none_or(|i| i.read(cx).text().trim() != name)
                {
                    self.notice(
                        &t::community_settings_not_deleted(),
                        t::community_settings_not_deleted_text().into(),
                        cx,
                    );
                    return;
                }
                if !self.live {
                    self.store
                        .borrow_mut()
                        .communities
                        .edit()
                        .retain(|c| c.community_id != id);
                    self.leave_community();
                    return;
                }
                let rx = backend::run(backend::community::leave_or_delete(id, owner));
                cx.spawn(async move |this, cx| {
                    let result = rx.await;
                    this.update(cx, |this, cx| match result {
                        Ok(Err(e)) => this.notice(
                            &if owner {
                                t::community_settings_delete_failed()
                            } else {
                                t::community_settings_leave_failed()
                            },
                            e,
                            cx,
                        ),
                        _ => {
                            this.leave_community();
                            this.reload_communities(cx);
                        }
                    })
                    .ok();
                })
                .detach();
            }
            PopupAct::InvitePublic => self.ask_invite_label(window, cx),
            PopupAct::InviteLabel => {
                let label = popup
                    .input
                    .as_ref()
                    .map(|i| i.read(cx).text().trim().to_string())
                    .filter(|l| !l.is_empty());
                self.create_invite_link(label, cx);
            }
            PopupAct::InvitePrivate { token } => self.revoke_invite_link(token, true, cx),
            PopupAct::DeleteRole(role_id) => self.role_op(true, role_id, cx),
            PopupAct::ModRevoke => self.mod_revoke(cx),
            PopupAct::ModRotate => self.mod_rotate(false, cx),
            PopupAct::ModBanRotate => self.mod_rotate(true, cx),
            PopupAct::ActivateRoles => self.role_op(false, String::new(), cx),
            PopupAct::Block { npub } => self.set_blocked(npub, true, cx),
            PopupAct::JoinInvite { key, name } => self.join_by_link(key, name, window, cx),
            PopupAct::BlockRequest { npub } => {
                if self.open.as_deref() == Some(npub.as_str()) {
                    self.open = None;
                }
                self.set_blocked(npub, true, cx);
            }
            PopupAct::RemoveAccount { npub } => self.remove_account(npub, window, cx),
            PopupAct::Unblock { npub } => {
                let from_settings = self.settings.as_ref().is_some_and(|s| s.blocked.is_some());
                if let Some(s) = self.settings.as_mut()
                    && let Some(list) = s.blocked.as_mut()
                {
                    list.retain(|u| u.npub != npub);
                }
                self.set_blocked_toast(npub, false, if from_settings { t::settings_unblocked() } else { t::unblock_user_done() }, cx);
            }
            PopupAct::RemoveWallpaper(chat) => {
                let rx = backend::run(vector_core::db::scoped(async move {
                    vector_core::wallpaper::remove_wallpaper(&chat).await
                }));
                cx.spawn(async move |this, cx| {
                    if let Ok(Err(e)) = rx.await {
                        this.update(cx, |this, cx| this.notice(&t::wallpaper_remove_failed(), e, cx)).ok();
                    }
                })
                .detach();
            }
            PopupAct::DeleteModel(model) => {
                let rx = backend::run(backend::transcribe::delete(model.to_string()));
                cx.spawn(async move |this, cx| {
                    let ok = rx.await.unwrap_or(false);
                    this.update(cx, |this, cx| {
                        if ok {
                            this.show_toast(&t::settings_voice_model_deleted(), cx);
                        }
                        this.load_voice(cx);
                    })
                    .ok();
                })
                .detach();
            }
            PopupAct::ClearStorage => {
                if let Some(s) = self.settings.as_mut() {
                    s.clearing = true;
                }
                let rx = backend::run(backend::storage::clear_all());
                self.after_storage_clear(rx, false, cx);
            }
            PopupAct::DeleteSlice { category, exts } => {
                if let Some(s) = self.settings.as_mut() {
                    s.donut.busy = true;
                }
                let rx = backend::run(backend::storage::clear_category(category, exts));
                self.after_storage_clear(rx, true, cx);
            }
            PopupAct::AddServer => {
                let Some(input) = popup.input else { return };
                let url = input.read(cx).text().trim().to_string();
                if url.is_empty() {
                    return;
                }
                let rx = backend::run(backend::network::add_server(url));
                cx.spawn(async move |this, cx| {
                    let result = rx.await.unwrap_or_else(|_| Err("cancelled".into()));
                    this.update(cx, |this, cx| {
                        if let Err(e) = result {
                            let mut popup = kit::Popup::notice(t::server_add_failed());
                            popup.text = Some(kit::escape(&e).into());
                            this.popup = Some((popup, PopupAct::Notice));
                        }
                        this.load_network(cx);
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
            PopupAct::DisableRelay { url } => self.net_change(
                backend::run(async move {
                    backend::network::toggle_default_relay(url, false)
                        .await
                        .map(|_| ())
                }),
                true,
                cx,
            ),
            PopupAct::RemoveRelay { url } => self.net_change(
                backend::run(async move {
                    backend::network::remove_custom_relay(url).await.map(|_| ())
                }),
                true,
                cx,
            ),
            PopupAct::RemoveServer { url } => self.net_change(
                backend::run(async move { backend::network::remove_server(url).await.map(|_| ()) }),
                true,
                cx,
            ),
            PopupAct::StopKeeping => self.set_keep_media(false, cx),
            PopupAct::KeepPlain => self.set_keep_unencrypted(true, cx),
            PopupAct::Realtime(then) => {
                backend::calls::allow_realtime();
                self.call_go(then, cx);
            }
            PopupAct::RemoveMiniApp { name, pivx } => self.remove_miniapp(name, pivx, cx),
            PopupAct::NexusUninstall(id) => self.nexus_uninstall_confirmed(id, cx),
            PopupAct::RealtimeThen(then) => {
                backend::calls::allow_realtime();
                then(self, cx);
            }
            PopupAct::RemoveMember { community, npub, ban } => self.remove_member(community, npub, ban, cx),
            PopupAct::Logout => {
                let me = self.store.borrow().my_npub.clone();
                self.settings = None;
                self.remove_account_or(me, t::account_logout_failed(), window, cx);
            }
            PopupAct::RenameFolder { id } => {
                if let Some(input) = popup.input {
                    let name = input.read(cx).text().trim().to_string();
                    self.start_edit(move |l| l.rename_folder(&id, &name), cx);
                }
            }
            PopupAct::RailRename(folder) => {
                let name = popup.input.map(|i| i.read(cx).text().trim().to_string()).unwrap_or_default();
                self.rail_rename(folder, name, cx);
            }
            PopupAct::CommunityNickname { community, npub } => {
                let nick = popup
                    .input
                    .map(|i| i.read(cx).text().trim().to_string())
                    .unwrap_or_default();
                self.set_community_nickname(community, npub, nick, cx);
            }
            PopupAct::Nickname { npub } => {
                if let Some(input) = popup.input {
                    let nick = input.read(cx).text().trim().to_string();
                    if !self.blocked_by_sync(cx) {
                        self.set_nickname(npub, nick, cx);
                    }
                }
            }
            PopupAct::Hide(id) => self.hide_message(id, cx),
            PopupAct::Delete { id, failed } => {
                if !self.live {
                    let open = self.open.clone();
                    if let Some(chat) = open.and_then(|o| {
                        self.store
                            .borrow_mut()
                            .chat_mut(&o)
                            .map(|c| c.messages.retain(|m| m.id != id))
                    }) {
                        let _ = chat;
                    }
                    self.refresh_rows(false);
                    return;
                }
                let rx = if failed {
                    backend::run(backend::actions::delete_failed(id))
                } else {
                    backend::run(backend::actions::delete(id))
                };
                self.report(rx, t::msg_delete_failed(), cx);
            }
        }
    }

    /// A draft that grew tells the open chat we are typing, once per lapse. Not while editing,
    /// not for a `/` command, not to a request still waiting, and not to ourselves.
    fn typed(&mut self, cx: &mut Context<Self>) {
        let input = self.input.read(cx);
        let (len, slash) = (input.text().len(), input.text().starts_with('/'));
        let grew = len > std::mem::replace(&mut self.draft_len, len);
        let Some(chat) = self.open.as_ref().map(|s| s.to_string()) else { return };
        if !self.live || !grew || slash || matches!(self.mode, Mode::Edit { .. }) {
            return;
        }
        if self.typing_sent.as_ref().is_some_and(|(id, at)| *id == chat && at.elapsed().as_millis() < data::TYPING_TTL_MS as u128) {
            return;
        }
        {
            let store = self.store.borrow();
            if chat == store.my_npub || store.chats.iter().find(|c| c.id == chat).is_none_or(|c| store.is_request(c)) {
                return;
            }
        }
        self.typing_sent = Some((chat.clone(), web_time::Instant::now()));
        let _ = backend::run(async move {
            if !backend::prefs::sql_bools(&[("send_typing_indicators", true)])[0] {
                return;
            }
            if chat.starts_with("npub1") {
                let _ = vector_core::VectorCore.send_typing(&chat).await;
            } else {
                let _ = vector_core::VectorCore.send_community_typing(&chat).await;
            }
        });
    }

    fn cancel_mode(&mut self, cx: &mut Context<Self>) {
        if matches!(self.mode, Mode::Edit { .. }) {
            self.mode = Mode::Normal;
            self.unhold_edit(cx);
        } else {
            self.mode = Mode::Normal;
        }
        self.picker = None;
        cx.notify();
    }

    /// The composer goes back to what it held before the edit, a reply while its target exists.
    fn unhold_edit(&mut self, cx: &mut Context<Self>) {
        let (text, mode) = self.edit_held.take().unwrap_or((String::new(), Mode::Normal));
        self.input.update(cx, |input, cx| input.set_text(&text, cx));
        if let Mode::Reply { id, .. } = &mode
            && self.message(id).is_some()
        {
            self.mode = mode;
        }
    }

    /// The composer kept as the draft of the chat it belongs to, and cleared for the next.
    fn stash_draft(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.draft_owner.take() else { return };
        let text = self.input.read(cx).text().to_string();
        let mode = std::mem::replace(&mut self.mode, Mode::Normal);
        let held = self.edit_held.take();
        let mut staged = std::mem::take(&mut self.staged);
        staged.retain(|s| s.live());
        if text.is_empty() && mode == Mode::Normal && staged.is_empty() {
            self.drafts.remove(open.as_ref());
        } else {
            self.drafts.insert(open.to_string(), Draft { text, mode, held, tracked: std::mem::take(&mut self.tracked), staged });
        }
        self.input.update(cx, |input, cx| {
            input.set_text("", cx);
            input.set_submit_empty(false);
        });
    }

    /// `id`'s draft back in the composer; a drafted reply only while its target exists.
    fn restore_draft(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.input.read(cx).text().is_empty() {
            return;
        }
        let Some(d) = self.drafts.remove(id) else { return };
        self.input.update(cx, |input, cx| {
            input.set_text(&d.text, cx);
            input.set_submit_empty(!d.staged.is_empty());
        });
        self.staged = d.staged;
        self.tracked = d.tracked;
        self.edit_held = d.held;
        let target = match &d.mode {
            Mode::Reply { id, .. } | Mode::Edit { id } => Some(id.clone()),
            Mode::Normal => None,
        };
        if target.is_some_and(|t| self.message(&t).is_some()) {
            self.mode = d.mode;
        }
    }

    fn send(&mut self, text: String, cx: &mut Context<Self>) {
        let Some(id) = self.open.clone() else { return };
        // Notes to self are yours alone.
        if !std::mem::take(&mut self.secret_pass)
            && id.as_ref() != self.store.borrow().my_npub
            && let Some(kind) = vector_core::secrets::detect(&text)
        {
            return self.open_secret_guard(kind, text, id.to_string(), cx);
        }
        let Some((text, bot)) = self.route_command(&text, cx) else {
            self.input.update(cx, |i, cx| i.set_text(&text, cx));
            return;
        };
        let text = crate::untrack::text(&text);
        let text = crate::mentions::resolve(&text, &std::mem::take(&mut self.tracked));
        self.sync_mentions(cx);
        let mode = std::mem::replace(&mut self.mode, Mode::Normal);
        if let Mode::Edit { id: msg_id } = &mode {
            if self.live {
                let rx = backend::run(backend::actions::edit(id.to_string(), msg_id.clone(), text));
                self.report(rx, t::msg_edit_failed(), cx);
            } else if let Some(m) = self
                .store
                .borrow_mut()
                .chat_mut(&id)
                .and_then(|c| c.messages.iter_mut().find(|m| m.id == *msg_id))
            {
                m.content = text;
                m.edited = true;
            }
            self.unhold_edit(cx);
            self.refresh_rows(false);
            cx.notify();
            return;
        }
        let reply = match &mode {
            Mode::Reply { id, .. } => id.clone(),
            _ => String::new(),
        };
        if bot.is_none() && !vector_core::event_size::text_fits(&text) {
            let path = backend::pasted::hold_named(text.into_bytes(), TYPED_TEXT);
            let file = backend::outbox::Outgoing { path, name: String::new(), compress: false, keep_metadata: false, precompressed: None };
            return self.send_staged_with(id.to_string(), String::new(), reply, Some(file), cx);
        }
        if self.has_staged() && bot.is_none() {
            return self.send_staged(id.to_string(), text, reply, cx);
        }
        if text.trim().is_empty() {
            return;
        }
        if self.live {
            let receiver = id.to_string();
            let used = crate::emoji::in_text(&text);
            let custom = self.emoji_picker.read(cx).customs_in(&text);
            if !used.is_empty() || !custom.is_empty() {
                let _ =
                    backend::run(async move { backend::actions::bump_emoji_batch(used, custom) });
            }
            let unsent = |store: &Store, chat: &str| -> HashSet<String> {
                store
                    .chat(chat)
                    .map(|c| c.messages.iter().filter(|m| m.mine && (m.pending || m.failed)).map(|m| m.id.clone()).collect())
                    .unwrap_or_default()
            };
            let before = unsent(&self.store.borrow(), &receiver);
            let words = text.clone();
            let rx = backend::run(messaging::send(receiver.clone(), text, reply, bot));
            cx.spawn(async move |this, cx| {
                if let Ok(Err(e)) = rx.await {
                    log::warn!("send failed: {e}");
                    this.update(cx, |this, cx| {
                        // A failed bubble offers its own retry; refused before one painted, the words go back.
                        if unsent(&this.store.borrow(), &receiver).is_subset(&before) {
                            this.show_toast(&t::msg_not_sent(e), cx);
                            if this.open.as_deref() == Some(receiver.as_str()) && this.input.read(cx).text().is_empty() {
                                this.input.update(cx, |i, cx| i.set_text(&words, cx));
                            }
                        }
                        cx.notify()
                    })
                    .ok();
                }
            })
            .detach();
            return;
        }
        // Fixtures: a local echo.
        {
            let mut store = self.store.borrow_mut();
            let now = store.now_ms();
            let me = store.my_npub.clone();
            let Some(chat) = store.chat_mut(&id) else {
                return;
            };
            let (text, colors) = vector_core::text_color::extract(&text);
            let addressed_bots = bot.into_iter().filter(|_| !id.starts_with("npub1")).collect();
            let msg = Message {
                addressed_bots,
                id: format!("local-{now}-{}", chat.messages.len()),
                content: text,
                text_spans: colors.into_iter().map(vector_core::text_spans::TextSpan::Color).collect(),
                replied_to: reply,
                at: now,
                mine: true,
                npub: Some(me),
                ..Default::default()
            };
            chat.last_read = msg.id.clone();
            chat.messages.push(msg);
            store.resort();
        }
        self.drop_gap();
        self.refresh_rows(false);
        self.timeline.scroll_to_end();
        cx.notify();
    }
}

impl VectorApp {
    /// The open chat's messages in row order: (row, message id).
    fn message_rows(&self, store: &Store, chat: &str) -> Vec<(usize, String)> {
        let Some(c) = store.chat(chat) else { return Vec::new() };
        self.rows
            .iter()
            .enumerate()
            .filter_map(|(r, row)| match row {
                Row::Message { index, .. } => c.messages.get(*index).map(|m| (r, m.id.clone())),
                _ => None,
            })
            .collect()
    }

    /// The keyboard's message: the one it moved to, else the newest.
    fn cursor_message(&self, store: &Store, chat: &str) -> Option<String> {
        let c = store.chat(chat)?;
        self.msg_cursor
            .clone()
            .filter(|id| self.msg_index.contains_key(id))
            .or_else(|| c.messages.last().map(|m| m.id.clone()))
    }

    /// Up/Down walk the messages, Home/End and Page Up/Down jump; Enter, Shift+F10 or the
    /// Menu key open the message's menu; Escape goes back to the composer.
    fn timeline_key(&mut self, e: &gpui::KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(chat) = self.open.clone() else { return };
        let (rows, at) = {
            let store = self.store.borrow();
            let rows = self.message_rows(&store, &chat);
            let cur = self.cursor_message(&store, &chat);
            let at = cur.and_then(|c| rows.iter().position(|(_, id)| *id == c));
            (rows, at)
        };
        if rows.is_empty() {
            return;
        }
        let last = rows.len() - 1;
        let at = at.unwrap_or(last);
        let k = &e.keystroke;
        let m = &k.modifiers;
        let to = match k.key.as_str() {
            "up" if !m.modified() => Some(at.saturating_sub(1)),
            "down" if !m.modified() => Some((at + 1).min(last)),
            "pageup" => Some(at.saturating_sub(10)),
            "pagedown" => Some((at + 10).min(last)),
            "home" => Some(0),
            "end" => Some(last),
            _ => None,
        };
        if let Some(to) = to {
            self.timeline_ring = true;
            self.msg_cursor = Some(rows[to].1.clone());
            self.timeline.scroll_to_reveal_item(rows[to].0);
            crate::pane::notify(&self.panes.timeline, cx);
            cx.stop_propagation();
            return;
        }
        let menu = k.key == "enter" && !m.modified()
            || k.key == "f10" && m.shift && !m.control && !m.alt && !m.platform
            || matches!(k.key.as_str(), "menu" | "contextmenu" | "apps") && !m.modified();
        if menu {
            let (row, id) = rows[at].clone();
            let at = self
                .timeline
                .bounds_for_item(row)
                .map_or(window.mouse_position(), |b| b.origin + gpui::point(px(64.), b.size.height.min(px(44.)) / 2.));
            self.message_menu(id, at, None, cx);
            cx.stop_propagation();
        } else if k.key == "escape" {
            self.msg_cursor = None;
            window.focus(&self.input.focus_handle(cx), cx);
            crate::pane::notify(&self.panes.timeline, cx);
            cx.stop_propagation();
        }
    }
}

/// See [`VectorApp::menu_keys`]. `key` tells one menu (or submenu) from the next.
struct MenuKeys {
    key: u64,
    focus: gpui::FocusHandle,
    hi: Rc<std::cell::Cell<usize>>,
    scroll: gpui::ScrollHandle,
    back_to: Option<gpui::FocusHandle>,
}

impl VectorApp {
    fn sync_menu_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let key = self.menu.as_ref().map(|(at, items, _)| {
            use std::hash::{Hash, Hasher};
            let mut h = std::hash::DefaultHasher::default();
            (f32::from(at.x).to_bits(), f32::from(at.y).to_bits()).hash(&mut h);
            for i in items {
                i.label.hash(&mut h);
            }
            h.finish()
        });
        match (key, self.menu_keys.as_mut()) {
            (Some(key), Some(k)) if k.key == key => {}
            (Some(key), Some(k)) => {
                k.key = key;
                k.hi.set(usize::MAX);
                k.scroll = gpui::ScrollHandle::new();
            }
            (Some(key), None) => {
                let focus = cx.focus_handle();
                let back_to = kit::take_press_focus().unwrap_or_else(|| window.focused(cx));
                let take = focus.clone();
                window.defer(cx, move |w, cx| w.focus(&take, cx));
                self.menu_keys = Some(MenuKeys { key, focus, hi: Rc::new(std::cell::Cell::new(usize::MAX)), scroll: gpui::ScrollHandle::new(), back_to });
            }
            (None, Some(_)) => {
                let k = self.menu_keys.take().expect("matched Some");
                if k.focus.is_focused(window)
                    && let Some(back) = k.back_to
                {
                    window.defer(cx, move |w, cx| w.focus(&back, cx));
                }
            }
            (None, None) => {}
        }
    }
}

/// How long animations run without input. A window in the background lets them sleep sooner:
/// presenting their frames keeps the GPU driver's working memory (some 230 MB on a Mac) held.
fn animation_idle(active: bool) {
    gpui::set_animation_idle(std::time::Duration::from_secs(if active { 300 } else { 60 }));
}

impl Render for VectorApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(target_family = "wasm")]
        self.mirror_place();
        if std::mem::take(&mut self.translate_auto_due) {
            self.translate_auto_scan(None, cx);
        }
        // Child views (the login screen's) render after this one returns: an ease they start
        // still needs a next frame, which only a display link would otherwise bring.
        let el = div().size_full().child(self.render_root(window, cx)).child(kit::pump_all());
        if kit::easing() {
            window.request_animation_frame();
        }
        safe_area(el, window)
    }
}

/// Clear of the status and navigation bars, the cutout and the keyboard, which the phone draws
/// over the window's edges.
#[cfg(target_os = "android")]
fn safe_area(el: impl IntoElement, window: &Window) -> gpui::AnyElement {
    let safe = window.insets().effective();
    div()
        .size_full()
        .bg(c(APP_BG))
        .pt(safe.top)
        .pr(safe.right)
        .pb(safe.bottom)
        .pl(safe.left)
        .child(el)
        .into_any_element()
}

/// Clear of the notch, the status bar and the home indicator. The page itself shrinks to what
/// the keyboard leaves (web/www/index.html), so the home indicator's inset goes while it is up.
#[cfg(target_family = "wasm")]
fn safe_area(el: impl IntoElement, window: &Window) -> gpui::AnyElement {
    let safe = window.insets().safe_area;
    let global = |k: &str| js_sys::Reflect::get(&js_sys::global(), &k.into()).ok();
    let keyboard = global("__vectorKeyboard").is_some_and(|v| v.is_truthy());
    // A Home Screen app runs under the home indicator: the floor clears the display's corners.
    let floor = px(global("__vectorFloor").and_then(|v| v.as_f64()).unwrap_or(0.) as f32);
    div()
        .size_full()
        .bg(c(APP_BG))
        .pt(safe.top)
        .pr(safe.right)
        .pb(if keyboard { px(0.) } else { safe.bottom.max(floor) })
        .pl(safe.left)
        .child(el)
        .into_any_element()
}

#[cfg(not(any(target_os = "android", target_family = "wasm")))]
fn safe_area<E: IntoElement>(el: E, _: &Window) -> E {
    el
}

impl VectorApp {
    /// Every frame's upkeep, run before the root draws whether it renders or reuses its last
    /// drawing around the panes that changed.
    fn each_draw(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shell = |app: &Self| {
            (
                app.popout.item.is_some(),
                app.popup.is_some(),
                (app.shortcode.is_some(), app.mention.is_some(), app.time_pick.is_some(), app.time_chip.is_some()),
                app.video_window_full,
            )
        };
        let before = shell(self);
        let me = cx.entity().downgrade();
        cx.defer(move |cx| crate::relayinfo::pump(me, cx));
        self.sync_menu_keys(window, cx);
        // The timeline is a cached pane: its cursor ring comes and goes with focus.
        let focused = self.timeline_focus.is_focused(window);
        if focused != self.timeline_focused {
            self.timeline_focused = focused;
            self.timeline_ring = focused && window.last_input_was_keyboard();
            crate::pane::notify(&self.panes.timeline, cx);
        }
        // The chat on screen: Settings, the app hub, a profile or a new chat or Community drawn in
        // its place leave it as surely as opening another.
        let shown = self.open.clone().filter(|_| {
            self.settings.is_none() && self.nexus.is_none() && self.profile.is_none() && self.new_chat.is_none() && self.create_community.is_none()
        });
        self.follow_open(shown.as_ref(), window);
        let customs = self.emoji_picker.read(cx).custom_map(&self.store.borrow());
        for input in std::iter::once(self.input.clone()).chain(self.status.clone()) {
            let customs = customs.clone();
            input.update(cx, |i, cx| i.set_customs(customs, cx));
        }
        let rail_mode = self.rail_mode(window);
        self.vw = f32::from(window.viewport_size().width);
        self.vh = f32::from(window.viewport_size().height);
        let slim = self.vw < slim_ops::WIDE_MIN;
        crate::theme::set_slim(slim);
        let list_full = clamp_list_w(self.list_pref, self.vw, rail_mode.width());
        LIST_W_BITS.store((list_full - 1.).to_bits(), std::sync::atomic::Ordering::Relaxed);
        if let Some(v) = &self.community
            && v.search.read(cx).look().size != crate::community::member_search_look(slim).size
        {
            v.search.update(cx, |t, cx| t.set_look(crate::community::member_search_look(slim), cx));
        }
        self.is_slim = slim;
        self.archive.slim = slim;
        if let Some(s) = self.settings.as_mut() {
            s.narrow = f32::from(window.viewport_size().width) <= 600.;
            s.phone = f32::from(window.viewport_size().width) <= 520.;
            if s.slim_geo.borrow_mut().step(&s.slim_scroll) {
                window.request_animation_frame();
            }
        }
        if let Some(s) = self.settings.as_mut()
            && s.slim != slim
        {
            s.slim = slim;
            s.search.update(cx, |t, cx| t.set_look(settings_search_look(slim), cx));
        }
        self.bar_update(window, cx);
        self.video_tick(window, cx);
        if self.media.borrow_mut().audio.tick() || self.rec.animating() {
            window.request_animation_frame();
        }
        {
            let tl = self.timeline.clone();
            let view = tl.viewport_bounds();
            let glide = |d: f32| tl.scroll_by(px(d));
            if self.media.borrow_mut().audio.follow(false, None, f32::from(view.top()), f32::from(view.bottom()), glide) {
                window.request_animation_frame();
            }
        }
        self.catch_up_read(window, cx);
        if self.media.borrow_mut().pressed() {
            self.sweep_pictures(false, window, cx);
        }
        {
            let mut media = self.media.borrow_mut();
            media.videos.scale = window.scale_factor();
            crate::media::set_scale(window.scale_factor());
            // `profilewatch.js`: who was drawn goes to the profile queue in batches, top first.
            if self.live && !self.profile_flush && crate::profilewatch::has_pending() {
                self.profile_flush = true;
                cx.spawn(async move |this, cx| {
                    loop {
                        cx.background_executor().timer(std::time::Duration::from_millis(500)).await;
                        let npubs = crate::profilewatch::take();
                        if !npubs.is_empty() {
                            let _ = backend::run(vector_core::profile::sync::queue_visible_profiles(npubs));
                        }
                        if !crate::profilewatch::has_pending() {
                            break;
                        }
                    }
                    this.update(cx, |this, _| this.profile_flush = false).ok();
                })
                .detach();
            }
            // Rows whose linked picture just loaded are taller now: only those are measured again.
            let grown = media.take_settled_rows();
            if !grown.is_empty() {
                let rows: Vec<usize> = grown.iter().filter_map(|id| self.row_of(id)).collect();
                for ix in &rows {
                    self.timeline.remeasure_items(*ix..*ix + 1);
                }
                if !rows.is_empty() {
                    crate::pane::notify(&self.panes.timeline, cx);
                }
            }
            // A clip in the chat ticks in the timeline pane, so its frames redraw it alone.
            if !self.clips_in_timeline(&media) {
                if let Some(due) = media.videos.tick() {
                    self.clip_wake(due, window, cx);
                }
                for old in std::mem::take(&mut media.videos.retired) {
                    let _ = window.drop_image(old.clone());
                    media.videos.recycle(old);
                }
            }
            // A clip filling the window takes the screen too, and gives it back as it found it.
            match (media.videos.full.is_some(), self.video_window_full) {
                (true, None) => {
                    let was = window.is_fullscreen();
                    if !was {
                        window.toggle_fullscreen();
                    }
                    self.video_window_full = Some(!was);
                }
                (false, Some(ours)) => {
                    if ours && window.is_fullscreen() {
                        window.toggle_fullscreen();
                    }
                    self.video_window_full = None;
                }
                _ => {}
            }
            media.models.scale = window.scale_factor();
            media.models.active = window.is_window_active() && !gpui::animations_asleep();
            media.models.front = self.model_viewer.is_some();
            // In a chat the timeline pane asks for its models' frames, so they redraw it alone.
            if let Some(due) = media.models.tick()
                && media.models.front
            {
                crate::model3d::stage::ask(window, cx, due);
            }
            for old in media.models.retired.drain(..) {
                let _ = window.drop_image(old);
            }
        }
        if let Some(s) = self.scanner.as_mut() {
            self.retired_frames.append(&mut s.retired);
        }
        for old in self.retired_frames.drain(..) {
            let _ = window.drop_image(old);
        }
        {
            let store = self.store.borrow();
            if let Some(due) = store.typing_due() {
                gpui::wake_window_in(window, cx, due);
            }
            // Wide rows ask for this themselves, only while one is on screen.
            if self.is_slim && (self.open.is_none() || self.slim.drawer) && store.anyone_typing() {
                gpui::wake_window_in(window, cx, BREATH);
            }
        }
        self.revoke_outlived_archives();
        if self.mini_animating() || self.archive.animating() || self.nexus.as_ref().is_some_and(|n| n.animating()) {
            window.request_animation_frame();
        }
        match self.rec.due() {
            Some(crate::recorder::Due::Locked) => self.rec.locked(),
            Some(crate::recorder::Due::Idle) => self.rec.idle(),
            None => {}
        }
        let now = web_time::Instant::now();
        self.staged.retain(|s| !s.spent(now));
        self.send_shown = !self.input.read(cx).text().trim().is_empty() || self.has_staged();
        self.sync_wallpaper(cx);
        if self.wallpaper.moving() {
            window.request_animation_frame();
        }
        if (self.shortcode.is_some()
            || self.mention.is_some()
            || self.time_pick.is_some()
            || self.time_chip.is_some())
            && !self.input.focus_handle(cx).is_focused(window)
        {
            self.close_popups(cx);
        }
        if matches!(self.screen, Screen::Main)
            && let Some(a) = self.pending_link.take()
        {
            cx.defer_in(window, move |app, window, cx| {
                app.open_deep_link(a, window, cx)
            });
        }
        #[cfg(target_os = "android")]
        if matches!(self.screen, Screen::Main) && self.live && self.popup.is_none() {
            match crate::android::offer_notifications() {
                Some(crate::android::Offer::Push) => {
                    let mut p = kit::Popup::notice(t::settings_push_offer_title());
                    p.text = Some(t::settings_push_offer_text());
                    p.icon = Some("icons/vector_bell.svg");
                    p.confirm = t::settings_push_allow();
                    p.cancel = Some(t::settings_push_not_now());
                    self.popup = Some((p, PopupAct::Push));
                }
                Some(crate::android::Offer::Background) => {
                    let mut p = kit::Popup::notice(t::settings_background_offer_title());
                    p.text = Some(t::settings_background_offer_text());
                    p.confirm = t::dialog_confirm();
                    p.cancel = Some(t::dialog_cancel());
                    self.popup = Some((p, PopupAct::Background));
                }
                None => {}
            }
        }
        self.scan_invites(cx);
        if window.focused(cx).is_none() {
            window.focus(&self.root_focus, cx);
        }
        // The chrome pane stands for what the root draws itself.
        // Panes draw through closures the root's last render made: a data change anywhere renders
        // the root again. Only motion (scroll, hover) and animation frames reuse it.
        let shape = self.shape();
        if shape.0 != self.drawn_shape.0 {
            // Another screen: every pane draws through new closures.
            window.rerender_all();
        } else if shape.1 != self.drawn_shape.1 {
            // Another chat: the panes whose closures hold it, and the list that marks it.
            let p = &self.panes;
            for pane in [&p.chat, &p.timeline, &p.members, &p.overlay, &p.veil, &p.side] {
                window.rerender(pane.entity_id());
            }
            window.rerender(cx.entity_id());
        } else if shell(self) != before || window.data_changed() || window.view_redraws(self.panes.chrome.entity_id()) {
            window.rerender(cx.entity_id());
        }
    }

    /// What decides which panes the root draws, then which chat their closures hold.
    fn shape(&self) -> (u64, u64) {
        use std::hash::{Hash, Hasher};
        let hash = |v: &dyn Fn(&mut std::collections::hash_map::DefaultHasher)| {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            v(&mut h);
            h.finish()
        };
        (
            hash(&|h| {
                (
                    self.community.as_ref().map(|v| v.id.as_str()),
                    (self.settings.is_some(), self.nexus.is_some(), self.profile.is_some(), self.new_chat.is_some()),
                    (self.create_community.is_some(), self.start.is_some(), self.is_slim, self.open.is_some()),
                )
                    .hash(h)
            }),
            hash(&|h| self.open.as_deref().hash(h)),
        )
    }

    fn render_root(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        #[cfg(feature = "devctl")]
        let _timed = crate::devctl::Timed::start();
        if !self.draw_hooked {
            self.draw_hooked = true;
            let me = cx.entity().downgrade();
            window.on_each_draw(move |window, cx| {
                me.update(cx, |app, cx| app.each_draw(window, cx)).ok();
            });
            // A reused root skips its own pump: eases built at layout still ask for frames.
            window.after_each_prepaint(|window, _| {
                if kit::easing() {
                    window.request_refresh_frame();
                }
            });
            window.cache_root(true);
            self.each_draw(window, cx);
        }
        self.drawn_shape = self.shape();
        let rail_mode = self.rail_mode(window);
        let slim = self.is_slim;
        let list_full = clamp_list_w(self.list_pref, self.vw, rail_mode.width());
        let popout = self.popout_view(window, cx);
        if self.voice.full {
            let me = self.store.borrow().my_npub.clone();
            let ch = self.voice.session.as_ref().map(|s| s.channel_id.clone());
            if ch.and_then(|ch| self.voice.viewing(&ch, &me)).is_none() {
                self.voice.full = false;
            }
        }
        let launch = self.launch_view(cx);
        let pick = self.nexus_picker_view(cx);
        let perm = self.perm_prompt_view(cx);
        let publish = self.publish_view(window, cx);
        let root = div()
            .track_focus(&self.root_focus)
            .on_action(cx.listener(|_, _: &crate::composer::Tab, window, cx| keyboard_step(false, window, cx)))
            .on_action(cx.listener(|_, _: &crate::composer::TabBack, window, cx| keyboard_step(true, window, cx)))
            .on_action(cx.listener(|_, _: &crate::composer::Copy, _, cx| {
                if let Some(text) = crate::select::text() {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                }
            }))
            .capture_key_down(cx.listener(|app, e: &gpui::KeyDownEvent, window, cx| {
                // An open dropdown has focus and answers its own keys.
                // i18n-exempt: key context names
                if window.context_stack().iter().any(|k| k.contains("Select") || k.contains("Menu")) {
                    return;
                }
                // Cmd/Ctrl+K searches every chat, Cmd/Ctrl+F the open one, from wherever focus is.
                let m = &e.keystroke.modifiers;
                let primary = if cfg!(target_os = "macos") { m.platform && !m.control } else { m.control && !m.platform };
                if primary && !m.alt && !m.shift && matches!(e.keystroke.key.as_str(), "k" | "f") && matches!(app.screen, Screen::Main) {
                    let here = e.keystroke.key == "f" && app.open.is_some();
                    app.open_search(here, window, cx);
                    cx.stop_propagation();
                    return;
                }
                if app.voice_key(e, cx) {
                    cx.stop_propagation();
                    return;
                }
                // The message list walks with the plain keys and Escape.
                // i18n-exempt: key context name
                if window.context_stack().iter().any(|k| k.contains("Timeline")) {
                    return;
                }
                if e.keystroke.key == "escape"
                    && app.menu.is_none()
                    && app.popup.is_none()
                    && app.channel_editor.is_some()
                {
                    app.on_channel_editor(crate::chaneditor::Act::Close, window, cx);
                    cx.stop_propagation();
                    return;
                }
                // `/` finds an app in the Nexus, unless something is being typed into.
                if e.keystroke.key == "/"
                    && !e.keystroke.modifiers.modified()
                    && app.menu.is_none()
                    && app.popup.is_none()
                    && let Some(n) = app.nexus.as_ref()
                    && !window.context_stack().iter().any(|k| k.contains("TextInput"))
                {
                    let focus = n.search.focus_handle(cx);
                    window.focus(&focus, cx);
                    cx.stop_propagation();
                    return;
                }
                if app.popup_key(e, window, cx) {
                    cx.stop_propagation();
                    return;
                }
                if e.keystroke.key == "escape" && app.search.is_some() && app.viewer.is_none() {
                    app.on_search(crate::search::Act::Close, window, cx);
                    cx.stop_propagation();
                    return;
                }
                if e.keystroke.key == "escape"
                    && (app.escape_overlay() || app.escape_panel(window, cx) || app.nexus_escape(window, cx))
                {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(c(APP_BG))
            .font_family(INTER)
            .lang_fonts()
            .text_color(c(TEXT))
            .text_size(px(16.))
            .line_height(px(24.));
        match &self.screen {
            Screen::Booting(since) => {
                let since = *since;
                return root
                    .when(self.downgrade.is_none(), |d| d.child(div().absolute().inset_0().child(crate::login::booting(since, window))))
                    .child(div().absolute().inset_0().child(chrome(window, true, false)))
                    .children(self.downgrade.as_ref().map(|(now, needs)| crate::downgrade::render(now, needs)));
            }
            Screen::Login(view) => {
                return root
                    .child(div().absolute().inset_0().child(view.clone()))
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .child(chrome(window, true, false)),
                    )
                    .child(self.security.clone())
                    .children(self.qr_scanner_view(window, cx))
                    .children(self.popup.as_ref().map(|(p, _)| {
                        let app = cx.entity().downgrade();
                        gpui::deferred(kit::popup(p, move |yes, window, cx| {
                            app.update(cx, |app, cx| app.answer_popup(yes, window, cx)).ok();
                        }))
                        .with_priority(15)
                    }));
            }
            Screen::Main => {
                if let Some((view, at)) = &mut self.login_out {
                    // The fade starts once the account is in the store, so the screen it uncovers
                    // is whole; a store that takes too long is uncovered anyway.
                    if !self.booted && self.login_at.elapsed() < BOOT_WAIT {
                        *at = web_time::Instant::now();
                    }
                    let t = at.elapsed().as_secs_f32() / 0.5;
                    if t < 1. {
                        window.request_animation_frame();
                        let shown = 1. - kit::bezier(0.46, 0.03, 0.52, 0.96)(t);
                        return root
                            .child(div().absolute().inset_0().opacity(shown).child(gpui::pass_through(view.clone(), true)))
                            .child(div().absolute().top_0().left_0().right_0().child(chrome(window, true, false)));
                    }
                    self.login_out = None;
                }
                if self.intro.get_or_insert_with(web_time::Instant::now).elapsed().as_secs_f32() < 0.5 {
                    window.request_animation_frame();
                }
            }
        }
        self.chat_in.frame();
        self.profile_in.frame();
        if let Some(view) = &self.reauth {
            return root
                .child(div().absolute().inset_0().child(view.clone()))
                .child(div().absolute().top_0().left_0().right_0().child(chrome(window, true, false)));
        }
        let store = self.store.clone();
        let store = store.borrow();
        let no_messages = !store
            .chats
            .iter()
            .any(|c| store.listed(c) && !store.is_request(c));
        if no_messages != self.viktor.is_some() {
            self.viktor = no_messages.then(|| {
                static GREETED: std::sync::atomic::AtomicBool =
                    std::sync::atomic::AtomicBool::new(false);
                let greet = !GREETED.swap(true, std::sync::atomic::Ordering::Relaxed);
                cx.new(|cx| crate::viktor::Viktor::new(146., greet, cx))
            });
        }
        let net_dialog = self
            .settings
            .as_ref()
            .and_then(|s| s.dialog.as_ref().map(|d| (d, &s.book)))
            .map(|(d, book)| {
                let app = cx.entity().downgrade();
                let on: crate::netdialog::OnAct = std::rc::Rc::new(move |act, window, cx| {
                    app.update(cx, |app, cx| app.on_net(act, window, cx)).ok();
                });
                crate::netdialog::view(d, book, &on, window, cx)
            });
        let popup_gone = kit::popup_gone(&self.fades.popup, self.popup.is_some(), window);
        let popup = self.popup.as_ref().map(|(p, _)| {
            let app = cx.entity().downgrade();
            kit::popup(p, move |yes, window, cx| {
                app.update(cx, |app, cx| app.answer_popup(yes, window, cx))
                    .ok();
            })
        }).or(popup_gone);
        let on_community: crate::community::OnAct = {
            let app = cx.entity().downgrade();
            Rc::new(move |act, window, cx| {
                app.update(cx, |app, cx| app.on_community(act, window, cx))
                    .ok();
            })
        };
        let root = root.on_drop(cx.listener(|app, paths: &gpui::ExternalPaths, window, cx| {
            app.open_paths_preview(paths.paths().to_vec(), window, cx);
        }));
        let net_info = self.net_info.map(|kind| {
            let (a, b) = (cx.entity().downgrade(), cx.entity().downgrade());
            crate::netinfo::modal(
                kind,
                true,
                crate::netinfo::Extras { narrow: self.vw <= 480., ..Default::default() },
                move |_, cx| {
                    a.update(cx, |app, cx| {
                        app.net_info = None;
                        cx.notify();
                    })
                    .ok();
                },
                move |key, w, cx| {
                    b.update(cx, |app, cx| app.net_act(crate::routing::NetAct::Link(key), w, cx)).ok();
                },
            )
        });
        root.children(net_dialog)
            .children(net_info.map(|p| gpui::deferred(p).with_priority(14)))
            .children(popup.map(|p| gpui::deferred(p).with_priority(15)))
            .children(self.perf_view(cx).map(|p| gpui::deferred(p).with_priority(15)))
            .children(self.perf_progress().map(|p| gpui::deferred(p).with_priority(15)))
            .children(self.processing.clone().map(|t| gpui::deferred(kit::processing(t)).with_priority(16)))
            .children(self.rekey.as_ref().map(|r| {
                if r.animating() {
                    window.request_animation_frame();
                }
                gpui::deferred(crate::rekey::view(r)).with_priority(16)
            }))
            .child(self.security.clone())
            .child(chrome(window, false, rail_mode.collapsed && !slim).children(self.update_banner(cx)))
            .child(if slim {
                let main = self.slim_main(&store, &on_community, window, cx);
                match self.nexus_ghost(f32::from(window.viewport_size().width), window, cx) {
                    Some(g) => div()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .flex_col()
                        .relative()
                        .child(main)
                        .child(div().absolute().top_0().bottom_0().left_0().right_0().child(g))
                        .into_any_element(),
                    None => main,
                }
            } else {
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .when(self.create_community.is_none(), |row| {
                        row.child(gpui::deferred(self.list_resizer(rail_mode.width(), list_full, cx)).with_priority(1))
                    })
                    .child(
                        div().w(px(rail_mode.width())).flex_shrink_0().h_full().opacity(self.intro_ease().0).child(crate::pane::cached(
                            &self.panes.rail,
                            gpui::StyleRefinement::default().size_full(),
                            |app, window, cx| app.rail_pane(window, cx),
                            cx,
                        )),
                    )
                    .when(self.settings.is_some(), |row| {
                        let width = f32::from(window.viewport_size().width) - rail_mode.width();
                        row.child(div().flex_1().min_w_0().h_full().child(self.settings_cached(Some(width), cx)))
                    })
                    .when(self.settings.is_none() && self.nexus.is_some(), |row| {
                        let width = f32::from(window.viewport_size().width) - rail_mode.width();
                        row.child(div().flex_1().min_w_0().h_full().children(self.nexus_view(width, cx)))
                    })
                    // Creating a Community has nothing to do with the list beside it: it takes
                    // everything right of the rail.
                    .when(self.settings.is_none() && self.nexus.is_none() && self.create_community.is_none(), |row| {
                        let rise = self.intro_ease().1;
                        row.child(
                            div()
                                .w(px(list_w()))
                                .flex_shrink_0()
                                .h_full()
                                .relative()
                                .top(px(50. * (1. - rise)))
                                .opacity(rise)
                                .child(crate::pane::cached(
                                    &self.panes.side,
                                    gpui::StyleRefinement::default().size_full(),
                                    |app, window, cx| {
                                        // The call's channel rows glow with its voices while that Community is open.
                                        if let Some(ch) = app.voice.session.as_ref().filter(|s| app.community.as_ref().is_some_and(|v| v.id == s.community_id)).map(|s| s.channel_id.clone())
                                            && app.voice.tick_glow(&ch, &app.store.borrow().my_npub, app.live)
                                            && window.is_window_active()
                                            && !gpui::animations_asleep()
                                        {
                                            app.arm_glows(window, cx);
                                        }
                                        app.side_pane(cx)
                                    },
                                    cx,
                                )),
                        )
                    })
                    .when(self.settings.is_none() && self.nexus.is_none(), |row| {
                        row.child(match (&self.profile, self.open.clone()) {
                            _ if self.create_community.is_some() => {
                                let app = cx.entity().downgrade();
                                let on: crate::createcommunity::OnAct =
                                    Rc::new(move |act, window, cx| {
                                        app.update(cx, |app, cx| {
                                            app.on_create_community(act, window, cx)
                                        })
                                        .ok();
                                    });
                                let width = f32::from(window.viewport_size().width) - rail_mode.width();
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .h_full()
                                    .child(crate::createcommunity::view(
                                        self.create_community.as_ref().unwrap(),
                                        &store,
                                        width,
                                        &on,
                                        cx,
                                    ))
                                    .into_any_element()
                            }
                            _ if self.new_chat.is_some() => {
                                let app = cx.entity().downgrade();
                                let on: crate::newchat::OnAct = Rc::new(move |act, window, cx| {
                                    app.update(cx, |app, cx| app.on_new_chat(act, window, cx))
                                        .ok();
                                });
                                let width =
                                    f32::from(window.viewport_size().width) - rail_mode.width() - list_w();
                                let nc = self.new_chat.as_ref().unwrap();
                                let invite = crate::newchat::invite_key(nc.filter.read(cx).text())
                                    .map(|k| {
                                        self.invite_previews
                                            .get(&k)
                                            .cloned()
                                            .unwrap_or(crate::newchat::Preview::Loading)
                                    })
                                    .or_else(|| {
                                        crate::newchat::go_link(nc.filter.read(cx).text())
                                            .map(crate::newchat::Preview::Go)
                                    });
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .h_full()
                                    .child(crate::newchat::view(
                                        nc,
                                        &store,
                                        width,
                                        invite.as_ref(),
                                        &on,
                                        cx,
                                    ))
                                    .into_any_element()
                            }
                            (Some(p), _) => {
                                let app = cx.entity().downgrade();
                                let on: crate::profile::OnAct = Rc::new(move |act, window, cx| {
                                    app.update(cx, |app, cx| app.on_profile(act, window, cx))
                                        .ok();
                                });
                                let t = self.profile_in.shown(0.4, window);
                                let el = crate::profile::pane(&store, &self.media, p, &on, window, cx);
                                let fade = kit::bezier(0., 0., 0.58, 1.)(t);
                                div().flex_1().min_w_0().h_full().flex().relative().child(el).children(kit::veil(fade)).into_any_element()
                            }
                            (None, Some(id)) => {
                                if self.chat_in.enter() {
                                    window.redraw_now(self.panes.veil.entity_id());
                                }
                                let el = match self
                                .community
                                .as_ref()
                                .filter(|v| v.panel)
                                .and_then(|v| Some((v, store.community(&v.id)?)))
                            {
                                Some(_) => div()
                                    .flex_1()
                                    .min_w_0()
                                    .h_full()
                                    .flex()
                                    .child(self.chat_cached(id.clone(), cx))
                                    .child(crate::pane::cached(
                                        &self.panes.members,
                                        gpui::StyleRefinement::default().w(px(240.)).flex_shrink_0().h_full(),
                                        move |app, window, cx| app.members_pane(&id, window, cx),
                                        cx,
                                    ))
                                    .into_any_element(),
                                None => self.chat_cached(id, cx),
                            };
                                let veil = crate::pane::cached(
                                    &self.panes.veil,
                                    gpui::StyleRefinement::default().absolute().inset_0(),
                                    |app, window, _| {
                                        let t = app.chat_in.at(0.25);
                                        if t < 1. {
                                            window.request_animation_frame();
                                        }
                                        kit::veil(kit::bezier(0.46, 0.03, 0.52, 0.96)(t)).map_or_else(|| div().into_any_element(), |v| v.into_any_element())
                                    },
                                    cx,
                                );
                                div().flex_1().min_w_0().h_full().flex().relative().child(el).child(veil).into_any_element()
                            }
                            (None, None) => empty_pane(self.viktor.clone()).into_any_element(),
                        })
                    })
                    .children(
                        crate::theme::chat_backdrop()
                            .filter(|_| self.open.is_some() && self.wallpaper_key().is_none())
                            .and_then(|b| Some(theme_backdrop(b, Some(self.chat_box.get()?)))),
                    )
                    .children({
                        let rail = rail_mode.width();
                        self.nexus_ghost(f32::from(window.viewport_size().width) - rail, window, cx)
                            .map(|g| div().absolute().top_0().bottom_0().left(px(rail)).right_0().child(g))
                    })
                .into_any_element()
            })
            .children(self.switcher.as_ref().filter(|_| slim).map(|s| {
                let app = cx.entity().downgrade();
                let on: crate::switcher::OnAct = Rc::new(move |act, window, cx| {
                    app.update(cx, |app, cx| app.on_switcher(act, window, cx)).ok();
                });
                let vp = window.viewport_size();
                let hang = self.profile.is_none();
                let (top, left) = if hang { (CHROME_H + 52., 8.) } else { (CHROME_H + 60., 0.) };
                let anchor = if hang { crate::switcher::Anchor::Hang } else { crate::switcher::Anchor::Under };
                crate::switcher::view(s, top, left, (f32::from(vp.width), f32::from(vp.height)), anchor, &on)
            }))
            .children(self.switcher.as_ref().filter(|_| self.switcher_up && self.profile.is_none() && !slim).map(|s| {
                let app = cx.entity().downgrade();
                let on: crate::switcher::OnAct = Rc::new(move |act, window, cx| {
                    app.update(cx, |app, cx| app.on_switcher(act, window, cx)).ok();
                });
                let vp = window.viewport_size();
                // `innerHeight - chip.top + 6`: the chip is 54px under 8px of padding.
                crate::switcher::view(s, 0., 8., (f32::from(vp.width), f32::from(vp.height)), crate::switcher::Anchor::Up(8. + 54. + 6.), &on)
            }))
            .children(
                self.switcher
                    .as_ref()
                    .filter(|_| self.profile.is_some() && !slim)
                    .map(|s| {
                        let app = cx.entity().downgrade();
                        let on: crate::switcher::OnAct = Rc::new(move |act, window, cx| {
                            app.update(cx, |app, cx| app.on_switcher(act, window, cx))
                                .ok();
                        });
                        crate::switcher::view(
                            s,
                            CHROME_H + 60.,
                            rail_mode.width() + list_w(),
                            (f32::from(window.viewport_size().width), f32::from(window.viewport_size().height)),
                            crate::switcher::Anchor::Under,
                            &on,
                        )
                    }),
            )
            .children(self.status_view(&store, window, cx))
            .children(self.qr_view(window, cx))
            .children(self.qr_scanner_view(window, cx))
            .children(self.search_view(window, cx))
            .children({
                crate::tilt::want(self.badge_card.is_some());
                self.badge_card.as_ref()
            }.map(|card| {
                if card.opened.elapsed().as_secs_f32() < 0.45 {
                    window.request_animation_frame();
                }
                let app = cx.entity().downgrade();
                let size = window.viewport_size();
                gpui::deferred(crate::badgecard::view(
                    card,
                    window,
                    cx,
                    move |ev, window, cx| {
                        app.update(cx, |app, cx| {
                            use crate::badgecard::Ev;
                            match ev {
                                Ev::Close => app.badge_card = None,
                                Ev::Pointer(_) | Ev::Leave if crate::tilt::current().is_some() => {}
                                Ev::Pointer(p) => {
                                    if let Some(card) = app.badge_card.as_mut() {
                                        let x =
                                            (f32::from(p.x) - f32::from(size.width) / 2.) / 179.;
                                        let y =
                                            (f32::from(p.y) - f32::from(size.height) / 2.) / 230.;
                                        card.tilt = gpui::point(x.clamp(-1., 1.), y.clamp(-1., 1.));
                                    }
                                }
                                Ev::Leave => {
                                    if let Some(card) = app.badge_card.as_mut() {
                                        card.tilt = gpui::Point::default();
                                    }
                                }
                            }
                            let _ = window;
                            cx.notify();
                        })
                        .ok();
                    },
                ))
                .with_priority(12)
            }))
            .children(self.pack_details_view(f32::from(window.viewport_size().width) <= 480., cx))
            .children(popout)
            .children(launch)
            .children(pick)
            .children(publish)
            .children(perm)
            .children(self.toast_view(window))
            .children(
                // Above the search panel, which a result's picture opens it from.
                self.viewer
                    .clone()
                    .map(|v| gpui::deferred(div().absolute().inset_0().child(v)).with_priority(if self.search.is_some() { 12 } else { 10 })),
            )
            .children(
                self.model_viewer
                    .as_ref()
                    .map(|(v, _, _)| gpui::deferred(div().absolute().inset_0().child(v.clone())).with_priority(10)),
            )
            .children(
                self.file_preview
                    .clone()
                    .map(|v| gpui::deferred(div().absolute().inset_0().child(v)).with_priority(9)),
            )
            .children(self.cropper.as_ref().map(|(v, _)| {
                gpui::deferred(div().absolute().inset_0().child(v.clone())).with_priority(11)
            }))
            .children(self.pack_crop.as_ref().map(|(v, _)| {
                gpui::deferred(div().absolute().inset_0().child(v.clone())).with_priority(11)
            }))
            .children(self.comm_crop.as_ref().map(|(v, _, _)| {
                gpui::deferred(div().absolute().inset_0().child(v.clone())).with_priority(14)
            }))
            .child({
                let chrome = self.panes.chrome.clone();
                let mut style = gpui::StyleRefinement::default();
                style.position = Some(gpui::Position::Absolute);
                crate::pane::cached(&chrome, style, |_, _, _| div().into_any_element(), cx)
            })
            .children({
                let app = cx.entity().downgrade();
                let on: crate::call::OnAct = Rc::new(move |act, window, cx| {
                    app.update(cx, |app, cx| app.on_call(act, window, cx)).ok();
                });
                let a = self.call_audio.unwrap_or_default();
                let proc_ = crate::call::Processing {
                    auto_gain: a.auto_gain,
                    echo_cancel: a.echo_cancel,
                    noise_suppress: a.noise_suppress,
                };
                // The peer's glow follows their voice every frame while it is lit.
                if self.call.tick_glow(self.live) && window.is_window_active() && !gpui::animations_asleep() {
                    self.arm_glows(window, cx);
                }
                crate::call::render(
                    &self.call,
                    &self.store.borrow(),
                    &proc_,
                    &self.call_seen,
                    window.viewport_size(),
                    CHROME_H,
                    &on,
                )
            })
            .children(self.screen_pick.as_ref().map(|p| {
                let app = cx.entity().downgrade();
                let on: crate::screenpick::OnAct = Rc::new(move |act, _, cx| {
                    app.update(cx, |app, cx| app.on_screen_pick(act, cx)).ok();
                });
                crate::screenpick::render(p, window.viewport_size(), &on)
            }))
            .children(self.edit_history.as_ref().map(|h| {
                let app = cx.entity().downgrade();
                let close: crate::edithistory::OnClose = Rc::new(move |_, cx| {
                    app.update(cx, |app, cx| {
                        app.edit_history = None;
                        cx.notify();
                    })
                    .ok();
                });
                let app = cx.entity().downgrade();
                let toggle: crate::edithistory::OnToggle = Rc::new(move |i, _, cx| {
                    app.update(cx, |app, cx| {
                        if let Some(h) = app.edit_history.as_mut()
                            && !h.open.remove(&i)
                        {
                            h.open.insert(i);
                        }
                        cx.notify();
                    })
                    .ok();
                });
                crate::edithistory::render(h, &store, &self.media, window.viewport_size(), &close, &toggle)
            }))
            .children(self.reaction_popups(&store, window, cx))
            .children(self.secret_guard.as_ref().map(|g| {
                let app = cx.entity().downgrade();
                let on: crate::secretguard::OnAnswer = Rc::new(move |a, window, cx| {
                    app.update(cx, |app, cx| app.secret_answer(a, window, cx)).ok();
                });
                crate::secretguard::render(g, &on)
            }))
            .children(self.mini_profile.as_ref().map(|m| {
                let app = cx.entity().downgrade();
                let on: crate::miniprofile::OnAct = Rc::new(move |act, window, cx| {
                    app.update(cx, |app, cx| app.on_mini(act, window, cx)).ok();
                });
                crate::miniprofile::render(m, &store, kit::safe_size(window), &self.anchors, &on)
            }))
            .children({
                let me = store.my_npub.clone();
                crate::voice::fullscreen(&self.voice, &store, &self.voice_seen, &me, window.viewport_size(), CHROME_H, &self.on_voice_handler(cx))
                    .map(|e| gpui::deferred(div().absolute().inset_0().child(e)).with_priority(7))
            })
            .children({
                // The call's own stage on screen carries the same controls.
                let on_stage = self.voice.session.as_ref().is_some_and(|s| self.open.as_deref() == Some(s.channel_id.as_str()));
                (self.call.id.is_none() && !on_stage)
                    .then(|| {
                        crate::voice::bar(&self.voice, &store, self.call.pos, CHROME_H + 10., &self.on_voice_handler(cx))
                            .map(|bar| gpui::deferred(div().absolute().inset_0().child(bar)).with_priority(7))
                    })
                    .flatten()
            })
            .children(
                self.fades.invite_details
                    .track(self.invite_details.as_ref(), window)
                    .and_then(|(id, shown)| store.invites.iter().find(|i| i.community_id == id).map(|inv| (inv, shown)))
                    .map(|(inv, shown)| {
                        let (a, b) = (inv.community_id.clone(), inv.community_id.clone());
                        let el = kit::closing(shown, || crate::community::invite_details(
                            &store,
                            inv,
                            Box::new(cx.listener(|app, _, _, cx| {
                                app.invite_details = None;
                                cx.notify();
                            })),
                            Box::new(cx.listener(move |app, _, window, cx| {
                                app.answer_invite(a.clone(), true, window, cx)
                            })),
                            Box::new(cx.listener(move |app, _, window, cx| {
                                app.answer_invite(b.clone(), false, window, cx)
                            })),
                        ));
                        if shown < 1. { kit::faded(el, shown, 13) } else { el.into_any_element() }
                    }),
            )
            .children(self.embed_modal.as_ref().map(|m| {
                let app = cx.entity().downgrade();
                let send: crate::embeds::Send = Rc::new(move |act, window, cx| {
                    app.update(cx, |app, cx| app.on_embed(act, window, cx)).ok();
                });
                let env = crate::embeds::Env {
                    store: &store,
                    media: &self.media,
                    clock: self.started.elapsed().as_secs_f32(),
                    send,
                    modal: true,
                };
                let el = crate::embeds::modal(m, &env, f32::from(window.viewport_size().height));
                let quoted = std::mem::take(&mut self.media.borrow_mut().embeds.queue);
                if !quoted.is_empty() {
                    let app = cx.entity().downgrade();
                    cx.defer(move |cx| {
                        app.update(cx, |app, cx| app.fetch_embeds(quoted, cx)).ok();
                    });
                }
                el
            }))
            .children(self.invite.as_ref().map(|m| {
                let app = cx.entity().downgrade();
                let on: crate::invite::OnAct = Rc::new(move |act, window, cx| {
                    app.update(cx, |app, cx| app.on_invite(act, window, cx))
                        .ok();
                });
                let filter = m.filter.read(cx).text().to_string();
                crate::invite::view(m, &store, &filter, (f32::from(window.viewport_size().width), f32::from(window.viewport_size().height)), &on)
            }))
            .children(self.comm_settings.as_ref().map(|m| {
                let compact = f32::from(window.viewport_size().width) <= 760.;
                let app = cx.entity().downgrade();
                let on: crate::commsettings::OnAct = Rc::new(move |act, window, cx| {
                    app.update(cx, |app, cx| app.on_comm_settings(act, window, cx))
                        .ok();
                });
                crate::commsettings::view(m, &store, compact, &on, cx).into_any_element()
            }).or_else(|| {
                self.fades.comm_settings.fading(window, |m, shown, window| {
                    let compact = f32::from(window.viewport_size().width) <= 760.;
                    let on: crate::commsettings::OnAct = Rc::new(|_, _, _| {});
                    kit::faded(crate::commsettings::view(m, &store, compact, &on, cx), shown, 12)
                })
            }))
            .children(self.channel_editor.as_ref().map(|m| {
                let app = cx.entity().downgrade();
                let on: crate::chaneditor::OnAct = Rc::new(move |act, window, cx| {
                    app.update(cx, |app, cx| app.on_channel_editor(act, window, cx))
                        .ok();
                });
                crate::chaneditor::view(m, &store, f32::from(window.viewport_size().width), &on, cx)
            }))
            .children(self.moderation.as_ref().map(|m| {
                let app = cx.entity().downgrade();
                let on: crate::moderation::OnAct = Rc::new(move |act, window, cx| {
                    app.update(cx, |app, cx| app.on_moderation(act, window, cx))
                        .ok();
                });
                crate::moderation::view(m, &store, f32::from(window.viewport_size().width), &on, cx).into_any_element()
            }).or_else(|| {
                self.fades.moderation.fading(window, |m, shown, window| {
                    let on: crate::moderation::OnAct = Rc::new(|_, _, _| {});
                    kit::faded(crate::moderation::view(m, &store, f32::from(window.viewport_size().width), &on, cx), shown, 12)
                })
            }))
            .children(self.poll_compose.as_ref().map(|m| {
                let app = cx.entity().downgrade();
                let on: crate::pollcompose::OnAct = Rc::new(move |act, window, cx| {
                    app.update(cx, |app, cx| app.on_poll_compose(act, window, cx)).ok();
                });
                crate::pollcompose::view(m, &on, cx).into_any_element()
            }).or_else(|| {
                self.fades.poll.fading(window, |m, shown, _| {
                    let on: crate::pollcompose::OnAct = Rc::new(|_, _, _| {});
                    kit::faded(crate::pollcompose::view(m, &on, cx), shown, 13)
                })
            }))
            .children(self.create_channel.as_ref().map(|m| {
                let app = cx.entity().downgrade();
                let on: crate::createchannel::OnAct = Rc::new(move |act, window, cx| {
                    app.update(cx, |app, cx| app.on_create_channel(act, window, cx))
                        .ok();
                });
                crate::createchannel::view(m, &on, window, cx).into_any_element()
            }).or_else(|| {
                self.fades.ccm.fading(window, |m, shown, window| {
                    let on: crate::createchannel::OnAct = Rc::new(|_, _, _| {});
                    kit::faded(crate::createchannel::view(m, &on, window, cx), shown, 13)
                })
            }))
            .children(self.start.is_some().then(|| {
                let app = cx.entity().downgrade();
                let on: crate::startmenu::OnAct = Rc::new(move |act, window, cx| {
                    app.update(cx, |app, cx| app.on_start(act, window, cx)).ok();
                });
                let menu = crate::pane::cached(
                    &self.panes.start,
                    gpui::StyleRefinement::default().size_full(),
                    move |app, window, cx| match app.start.as_ref() {
                        Some(sm) => crate::startmenu::render(sm, &app.store.borrow(), window, &on, cx),
                        None => div().into_any_element(),
                    },
                    cx,
                );
                gpui::deferred(div().absolute().inset_0().child(menu)).with_priority(8)
            }))
            .children(self.video_full_overlay(window, cx))
            .children(self.menu.as_ref().map(|(at, items, _)| {
                let pick = cx.entity().downgrade();
                let close = pick.clone();
                let slide = pick.clone();
                kit::context_menu(
                    *at,
                    items,
                    move |ix, window, cx| {
                        pick.update(cx, |app, cx| app.on_menu(ix, window, cx)).ok();
                    },
                    move |ix, v, _, cx| {
                        slide.update(cx, |app, cx| app.on_menu_slide(ix, v, cx)).ok();
                    },
                    self.menu_sliding.clone(),
                    self.menu_keys.as_ref().map(|k| (k.focus.clone(), k.hi.clone(), k.scroll.clone())),
                    kit::safe_size(window).height,
                    move |_, cx| {
                        close
                            .update(cx, |app, cx| {
                                app.menu = None;
                                cx.notify();
                            })
                            .ok();
                    },
                )
            }))
            .child(
                gpui::canvas(|_, _, _| {}, |_, _, window, _| {
                    window.on_mouse_event(|_: &gpui::MouseDownEvent, phase, window, cx| {
                        if phase.capture() {
                            kit::note_press();
                            kit::note_press_focus(window.focused(cx));
                        }
                    })
                })
                .absolute()
                .size_0(),
            )
    }
}

impl VectorApp {
    /// `.chrome-update`: a find is announced in the title strip until it is acted on.
    fn update_banner(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        if cfg!(target_os = "android") {
            return None;
        }
        let version = match (&self.updates.phase, &self.updates.found) {
            (crate::settings::UpdPhase::Available, Some((v, _))) => v.clone(),
            _ => return None,
        };
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h_full()
                .flex()
                .justify_center()
                .child(
                    div()
                        .id("chrome-update")
                        .h_full()
                        .px(px(12.))
                        .flex()
                        .items_center()
                        .text_size(px(13.))
                        .text_color(c(crate::theme::PRIMARY))
                        .cursor_pointer()
                        .hover(|d| d.underline())
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_settings("updates", window, cx)
                        }))
                        .child(t::settings_update_banner(version.as_str())),
                ),
        )
    }
}

/// Tab and Shift+Tab walk every button, as a browser does. The first press turns the stops on,
/// so they exist from the next frame.
fn keyboard_step(back: bool, window: &mut Window, cx: &mut gpui::App) {
    let step = move |window: &mut Window, cx: &mut gpui::App| {
        if back { window.focus_prev(cx) } else { window.focus_next(cx) }
    };
    if window.auto_tab_stops() {
        step(window, cx);
    } else {
        window.set_auto_tab_stops(Some(c(PRIMARY)));
        window.refresh();
        window.on_next_frame(step);
    }
}

// ── #window-chrome ──────────────────────────────────────────────────────────────────────

/// The title strip; over the login screens it is only its controls, on the same art. A phone's
/// window has no strip.
fn chrome(window: &Window, login: bool, mark_only: bool) -> gpui::Div {
    if cfg!(any(target_os = "android", target_family = "wasm")) {
        return div();
    }
    let maximized = window.is_maximized();
    let ctl = |id: &'static str, icon: &'static str, area: WindowControlArea, hover: u32| {
        let tip = match area {
            WindowControlArea::Min => t::window_minimize(),
            WindowControlArea::Max if maximized => t::window_restore(),
            WindowControlArea::Max => t::window_maximize(),
            _ => t::window_close(),
        };
        div()
            .id(id)
            .tip(tip)
            .w(px(37.))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .text_color(white_a(0.7))
            .hover(move |s| s.bg(c(hover)).text_color(c(0xffffff)))
            // Minimise acts here on Windows too, so it can go to the tray instead.
            .when(area != WindowControlArea::Min, |d| d.window_control_area(area))
            // Only Windows hit-tests control areas: elsewhere the click acts here.
            .when(!cfg!(windows) || area == WindowControlArea::Min, |d| {
                d.on_click(move |_, window, cx| match area {
                    WindowControlArea::Min => crate::tray::minimize(window, cx),
                    WindowControlArea::Max => window.zoom_window(),
                    WindowControlArea::Close => crate::tray::close(window, cx),
                    WindowControlArea::Drag => {}
                })
            })
            .child(svg().path(icon).size(px(10.)).text_color(white_a(0.7)))
    };
    div()
        .relative()
        .h(px(CHROME_H))
        .flex_shrink_0()
        .flex()
        .items_center()
        .when(!login, |d| {
            d.bg(c(CHROME_BG)).border_b_1().border_color(c(DIVIDER))
        })
        .child(
            div()
                .id("chrome-drag")
                .flex_1()
                .h_full()
                .window_control_area(WindowControlArea::Drag)
                .on_mouse_down(MouseButton::Left, |e, window, _| {
                    if e.click_count == 2 {
                        window.titlebar_double_click();
                    } else {
                        window.start_window_move();
                    }
                })
                .when(!login, |d| {
                    d.child(
                        div()
                            .relative()
                            .child(
                                img("ui/logo-mark.svg")
                                    .absolute()
                                    .left(px(12.))
                                    .top(px(5.5))
                                    .w(px(12.))
                                    .h(px(20.)),
                            )
                            .when(!mark_only, |d| d.child(
                                crate::pic::img_fit("ui/logo-typeface.svg", 92.)
                                    .absolute()
                                    .left(px(32.))
                                    .top(px(9.5))
                                    .w(px(92.))
                                    .h(px(12.)),
                            )),
                    )
                }),
        )
        .child(
            div()
                .flex()
                .h_full()
                .child(
                    div()
                        .id("chrome-help")
                        .w(px(37.))
                        .mr(px(8.))
                        .h_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(|_, _, cx| cx.open_url("https://docs.vectorapp.io"))
                        .tip(t::help())
                        .child(
                            svg()
                                .path("ui/chrome-help.svg")
                                .size(px(16.))
                                .text_color(c(CHROME_HELP)),
                        ),
                )
                .child(ctl(
                    "chrome-min",
                    "ui/chrome-min.svg",
                    WindowControlArea::Min,
                    HOVER,
                ))
                .child(ctl(
                    "chrome-max",
                    if maximized {
                        "ui/chrome-restore.svg"
                    } else {
                        "ui/chrome-max.svg"
                    },
                    WindowControlArea::Max,
                    HOVER,
                ))
                .child(ctl(
                    "chrome-close",
                    "ui/chrome-close.svg",
                    WindowControlArea::Close,
                    0xe81123,
                )),
        )
}

// ── #navbar (widescreen rail) ────────────────────────────────────────────────────────────

pub(crate) fn avatar(store: &Store, npub: &str, size: f32) -> AnyElement {
    match store.avatar_path(npub) {
        Some(path) => crate::pic::img_face(path, size).object_fit(gpui::ObjectFit::Cover)
            .face()
            .size(px(size))
            .rounded_full()
            .flex_shrink_0()
            .into_any_element(),
        None => img("icons/user-placeholder.svg")
            .size(px(size))
            .rounded_full()
            .flex_shrink_0()
            .into_any_element(),
    }
}

fn rail_label(text: SharedString) -> impl IntoElement {
    // .ws-rail-group-label
    div()
        .h(px(24.))
        .px(px(16.))
        .font_family(RUBIK)
        .text_size(px(15.))
        .text_color(white_a(0.38))
        .child(text)
}

/// A corner dot cut out of what it sits on by a ring in the rail's colour.
fn slim_badge(color: gpui::Hsla) -> gpui::Div {
    div()
        .absolute()
        .size(px(14.))
        .rounded_full()
        .bg(c(0x090909))
        .flex()
        .items_center()
        .justify_center()
        .child(div().size(px(10.)).rounded_full().bg(color))
}

/// `(collapsed, locked)`: whether the rail is down to tiles, and whether the window forced it.
#[derive(Clone, Copy)]
struct RailMode {
    collapsed: bool,
    locked: bool,
}

impl RailMode {
    fn width(self) -> f32 {
        if self.collapsed { RAIL_SLIM_W } else { RAIL_W }
    }
}

/// Main Menu off: the sidebar's own tabs (`#navbar`'s Profile, Chat, Bookmarks, Mini Apps,
/// Settings), and your row opens your profile instead of the menu.
pub(crate) struct Navbar {
    pub active: &'static str,
    pub chat_badge: usize,
    pub update_dot: bool,
    pub on: Rc<dyn Fn(&'static str, &mut Window, &mut gpui::App)>,
}

const NAV_TABS: [(&str, fn() -> SharedString, &str); 5] = [
    ("profile", t::start_profile, "icons/user-circle.svg"),
    ("chat", t::start_chat, "icons/chats.svg"),
    ("bookmarks", t::start_bookmarks, "icons/bookmark-fill.svg"),
    ("miniapps", t::start_miniapps, "icons/grid-fill.svg"),
    ("settings", t::start_settings, "icons/settings.svg"),
];

fn nav_tabs(nav: &Navbar, slim: bool) -> impl IntoElement {
    div().pt(px(6.)).flex().flex_col().gap(px(2.)).children(NAV_TABS.iter().map(|&(id, label, icon)| {
        let label = label();
        let on = nav.on.clone();
        let active = nav.active == id;
        let badge = (id == "chat" && nav.chat_badge > 0).then_some(nav.chat_badge);
        let dot = id == "settings" && nav.update_dot;
        div()
            .id(SharedString::from(format!("{id}-btn")))
            .relative()
            .mx(px(8.))
            .h(px(40.))
            .flex_shrink_0()
            .rounded(px(6.))
            .flex()
            .items_center()
            .gap(px(11.))
            .pl(px(if slim { 6. } else { 14. }))
            .pr(px(10.))
            .cursor_pointer()
            .when(active, |d| d.bg(white_a(0.045)))
            .hover(|d| d.bg(white_a(0.045)))
            .when(slim, |d| d.tip(label.clone()))
            .on_click(move |_, w, cx| on(id, w, cx))
            .child(svg().path(icon).size(px(28.)).flex_shrink_0().text_color(c(0xffffff)))
            .when(!slim, |d| {
                d.child(
                    div()
                        .font_family(RUBIK)
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(14.))
                        .text_color(c(0xffffff))
                        .whitespace_nowrap()
                        .child(label),
                )
            })
            .children(badge.filter(|_| !slim).map(|n| {
                div()
                    .ml_auto()
                    .min_w(px(19.))
                    .px(px(6.))
                    .rounded(px(10.))
                    .bg(c(PRIMARY))
                    .text_color(c(0x000000))
                    .text_size(px(11.))
                    .font_weight(FontWeight::BOLD)
                    .line_height(px(19.))
                    .text_center()
                    .child(crate::pings::text(n))
            }))
            .when(dot || (slim && badge.is_some()), |d| {
                d.child(div().absolute().top(px(16.)).right(px(10.)).size(px(8.)).rounded_full().bg(c(PRIMARY)))
            })
    }))
}

#[allow(clippy::too_many_arguments)]
fn rail(
    store: &Store,
    shared: &Shared,
    replays: bool,
    folders: &HashSet<String>,
    open: Option<&SharedString>,
    active: Option<&str>,
    voice: &HashMap<String, bool>,
    mode: RailMode,
    on_c: &crate::community::OnAct,
    on_me: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
    on_collapse: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
    navbar: Option<Navbar>,
) -> impl IntoElement {
    let slim = mode.collapsed;
    let unread: Vec<&SerializableChat> = store
        .chats
        .iter()
        .filter(|c| {
            store.listed(c)
                && store.unread_count(c) > 0
                && open.is_none_or(|o| *o != c.id)
                && !store.is_request(c)
        })
        .take(3)
        .collect();
    let any_unread = store
        .chats
        .iter()
        .any(|c| store.listed(c) && store.unread_count(c) > 0);

    // .ws-rail-messages.is-home
    let home = active.is_none();
    let messages = if slim {
        let on = on_c.clone();
        div()
            .h(px(61.))
            .flex()
            .items_center()
            .border_b_1()
            .border_color(c(DIVIDER))
            .child(
                div()
                    .id("ws-rail-messages")
                    .relative()
                    .size(px(45.))
                    .mx_auto()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(!home, |d| d.cursor_pointer())
                    .on_click(move |_, window, cx| on(crate::community::Act::Home, window, cx))
                    .on_mouse_down(gpui::MouseButton::Right, {
                        let on = on_c.clone();
                        move |e, window, cx| {
                            cx.stop_propagation();
                            on(crate::community::Act::MessagesMenu(e.position), window, cx)
                        }
                    })
                    .child(svg().path("ui/rail-mail.svg").w(px(33.)).h(px(27.)).text_color(c(0xffffff)))
                    .when(any_unread, |d| d.child(slim_badge(c(PRIMARY)).top(px(2.)).left(px(32.)))),
            )
    } else { div().pt(px(16.)).px(px(8.)).child(
        div()
            .id("ws-rail-messages")
            .h(px(40.))
            .rounded(px(6.))
            .when(home, |d| d.bg(c(RAIL_TILE)))
            .when(!home, |d| {
                d.cursor_pointer().hover(|d| d.bg(white_a(0.045)))
            })
            .on_click({
                let on = on_c.clone();
                move |_, window, cx| on(crate::community::Act::Home, window, cx)
            })
            .on_mouse_down(gpui::MouseButton::Right, {
                let on = on_c.clone();
                move |e, window, cx| {
                    cx.stop_propagation();
                    on(crate::community::Act::MessagesMenu(e.position), window, cx)
                }
            })
            .flex()
            .items_center()
            .justify_center()
            .gap(px(11.))
            .child(
                svg()
                    .path("ui/rail-mail.svg")
                    .w(px(25.))
                    .h(px(20.5))
                    .text_color(c(0xffffff)),
            )
            .child(
                div()
                    .relative()
                    .font_family(RUBIK)
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(px(14.))
                    .text_color(c(0xffffff))
                    .child(t::rail_messages())
                    .when(any_unread, |d| {
                        d.child(
                            div()
                                .absolute()
                                .left(px(67.4))
                                .top(px(-1.))
                                .size(px(8.))
                                .rounded_full()
                                .bg(c(PRIMARY)),
                        )
                    }),
            ),
    ) };

    // #ws-rail-dms
    let dms_slim = (slim && navbar.is_none() && !unread.is_empty()).then(|| {
        div().mt(px(6.)).flex().flex_col().gap(px(8.)).children(unread.iter().map(|chat| {
            let id = chat.id.clone();
            let on = on_c.clone();
            div()
                .id(SharedString::from(format!("rail-{}", chat.id)))
                .motion_host()
                .relative()
                .size(px(45.))
                .mx_auto()
                .rounded_full()
                .cursor_pointer()
                .on_click(move |_, w, cx| on(crate::community::Act::Dm(id.clone()), w, cx))
                .child(avatar(store, &chat.id, 45.))
                .child(
                    slim_badge(match (crate::pings::badge(store, chat), chat.muted) {
                        (0, _) => white_a(0.9),
                        (_, true) => white_a(0.45),
                        _ => c(PRIMARY),
                    })
                    .top(px(-2.))
                    .right(px(-2.)),
                )
        }))
    });
    let dms = (!slim && navbar.is_none() && !unread.is_empty()).then(|| {
        div()
            .mt(px(10.))
            .child(rail_label(t::rail_new_messages()))
            .children(unread.iter().map(|chat| {
                let (id, on) = (chat.id.clone(), on_c.clone());
                div()
                    .id(SharedString::from(format!("rail-{}", chat.id)))
                    .motion_host()
                    .cursor_pointer()
                    .hover(|d| d.bg(white_a(0.045)))
                    .on_click(move |_, w, cx| on(crate::community::Act::Dm(id.clone()), w, cx))
                    .mx(px(8.))
                    .h(px(31.))
                    .rounded(px(10.))
                    .flex()
                    .items_center()
                    .px(px(8.))
                    .gap(px(10.))
                    .child(avatar(store, &chat.id, 26.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_family(RUBIK)
                            .text_size(px(14.))
                            .text_color(c(0xffffff))
                            .child(store.name(&chat.id)),
                    )
                    // A number for a room still set to tell you everything; otherwise a dot.
                    .child(match crate::pings::badge(store, chat) {
                        0 => div().size(px(7.)).mr(px(5.)).rounded_full().bg(white_a(0.32)),
                        n => div()
                            .flex_shrink_0()
                            .min_w(px(19.))
                            .px(px(6.))
                            .rounded(px(10.))
                            .bg(if chat.muted { white_a(0.16) } else { c(PRIMARY) })
                            .text_color(if chat.muted { white_a(0.75) } else { c(0x000000) })
                            .text_size(px(11.))
                            .font_weight(FontWeight::BOLD)
                            .line_height(px(19.))
                            .text_center()
                            .child(crate::pings::text(n)),
                    })
            }))
    });

    // #ws-rail-spaces
    let spaces = if slim {
        let on = on_c.clone();
        // Padding, not margin: a scroll never reaches its child's margin.
        div()
            .pt(px(6.))
            .pb(px(6.))
            .when(dms_slim.is_some(), |d| {
                d.child(div().pt(px(6.)).child(div().mx(px(16.)).h(px(1.)).bg(c(DIVIDER))))
            })
            .child(crate::rail::render_slim(store, &store.rail, folders, active, RAIL_SLIM_W, voice, on_c))
            .child(
                div()
                    .id("rail-create-community")
                    .tip(t::rail_create_community())
                    .size(px(45.))
                    .mx_auto()
                    .mt(px(2.))
                    .rounded(px(8.5))
                    .border_1()
                    .border_dashed()
                    .border_color(white_a(0.22))
                    .cursor_pointer()
                    .hover(|d| d.bg(white_a(0.04)))
                    .on_click(move |_, w, cx| on(crate::community::Act::Create, w, cx))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(svg().path("ui/plus-thin.svg").size(px(20.)).text_color(c(PRIMARY))),
            )
    } else { div()
        .pt(px(16.))
        .pb(px(6.))
        .child(div().mx(px(16.)).h(px(1.)).bg(c(DIVIDER)))
        .child(div().pt(px(16.)).child(rail_label(t::rail_communities())))
        .child(crate::rail::render(store, shared, replays, &store.rail, folders, active, voice, on_c))
        .child(
            div()
                .id("rail-create-community")
                .cursor_pointer()
                .hover(|d| d.bg(white_a(0.04)))
                .on_click({
                    let on = on_c.clone();
                    move |_, w, cx| on(crate::community::Act::Create, w, cx)
                })
                .mx(px(8.))
                .h(px(31.))
                .rounded(px(10.))
                .flex()
                .items_center()
                .px(px(8.))
                .gap(px(10.))
                .child(
                    div()
                        .flex_none()
                        .size(px(26.))
                        .rounded(px(4.9))
                        .border_1()
                        .border_dashed()
                        .border_color(white_a(0.22))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            svg()
                                .path("ui/plus-thin.svg")
                                .size(px(14.))
                                .text_color(c(PRIMARY)),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .font_family(RUBIK)
                        .text_size(px(14.))
                        .text_color(white_a(0.55))
                        .child(t::rail_create_community()),
                ),
        ) };

    let on_me: Rc<dyn Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App)> = match &navbar {
        Some(n) => {
            let on = n.on.clone();
            Rc::new(move |_, w, cx| on("profile", w, cx))
        }
        None => Rc::new(on_me),
    };
    let (on_me1, on_me2) = (on_me.clone(), on_me);
    // Without the Main Menu the row's parts each go somewhere, as `AccountRow` in Tauri.
    let parts = navbar.as_ref().map(|n| n.on.clone());
    let me = store.me();
    let my_name = me.map(|p| store.name(&p.id)).unwrap_or_default();
    let status = me.map(crate::profile::status_title).filter(|t| !t.is_empty());

    div()
        .w(px(mode.width()))
        .flex_shrink_0()
        .h_full()
        .flex()
        .flex_col()
        .bg(c(RAIL_BG))
        .border_r_1()
        .border_color(c(DIVIDER))
        .child(
            // #ws-rail-shortcuts
            // Messages and the unread DMs hold still; only the Communities scroll.
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .border_b_1()
                .border_color(c(DIVIDER))
                .child(div().flex_shrink_0().child(messages).children(dms).children(dms_slim))
                .child(div().id("ws-rail-shortcuts").flex_1().min_h_0().overflow_y_scroll().edge_fade(px(24.)).child(spaces)),
        )
        .children(navbar.as_ref().map(|n| nav_tabs(n, slim)))
        .when(mode.locked, |d| d.child(div().mt(px(10.)).mb(px(2.))))
        .when(!mode.locked, |d| {
            // #ws-rail-collapse
            d.child(
                div()
                    .id("ws-rail-collapse")
                    .tip(if slim { t::rail_expand() } else { t::rail_collapse_tip() })
                    .mt(px(10.))
                    .mb(px(2.))
                    .when(slim, |d| d.w(px(40.)).mx_auto().rounded(px(12.)).justify_center())
                    .when(!slim, |d| d.mx(px(8.)).rounded(px(6.)))
                    .h(px(40.))
                    .opacity(0.4)
                    .hover(move |d| {
                        let d = d.opacity(1.);
                        if slim { d } else { d.bg(white_a(0.045)) }
                    })
                    .cursor_pointer()
                    .on_click(on_collapse)
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .when(!slim, |d| d.ml(px(14.)))
                            .size(px(28.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                svg()
                                    .path("icons/chevron-double-left.svg")
                                    .size(px(28.))
                                    .text_color(c(0xffffff))
                                    .with_transformation(kit::turn(
                                        "ws-rail-collapse",
                                        slim,
                                        std::f32::consts::PI,
                                        0.18,
                                        kit::bezier(0.33, 1., 0.68, 1.),
                                    )),
                            ),
                    )
                    .when(!slim, |d| {
                        d.child(
                            div()
                                .ml(px(11.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_size(px(14.))
                                .text_color(c(TEXT))
                                .child(t::rail_collapse()),
                        )
                    })
                    // `ws-rail-toggle-in`: a fade, as the rail's width jumps when it unlocks.
                    .with_animation(
                        "ws-rail-toggle-in",
                        gpui::Animation::new(std::time::Duration::from_millis(400)).with_easing(kit::bezier(0.25, 0.1, 0.25, 1.)),
                        |d, t| d.opacity(0.4 * t),
                    ),
            )
        })
        .when(slim, |d| {
            // #ws-rail-account, collapsed: the avatar alone, where the expanded chip puts it.
            d.child(
                div().pt(px(8.)).pb(px(8.)).child(
                    div()
                        .id("ws-rail-account")
                        .motion_host()
                        .cursor_pointer()
                        .on_click(move |e, w, cx| on_me1(e, w, cx))
                        .w(px(40.))
                        .h(px(54.))
                        .mx_auto()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(avatar(store, &store.my_npub, 38.)),
                ),
            )
        })
        .when(!slim, |d| d.child(
            // #ws-rail-account .account
            div().p(px(8.)).pt(px(8.)).child(
                div()
                    .id("ws-rail-account")
                    .motion_host()
                    .cursor_pointer()
                    .on_click(move |e, w, cx| on_me2(e, w, cx))
                    .group("ws-rail-account")
                    .h(px(54.))
                    .rounded(px(12.))
                    .bg(c(RAIL_TILE))
                    .flex()
                    .items_center()
                    .px(px(9.))
                    .gap(px(10.))
                    .child(match parts.clone() {
                        Some(on) => div()
                            .id("account-avatar-container")
                            .on_click(move |_, w, cx| {
                                cx.stop_propagation();
                                on("switch", w, cx);
                            })
                            .child(avatar(store, &store.my_npub, 38.))
                            .into_any_element(),
                        None => avatar(store, &store.my_npub, 38.).into_any_element(),
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .truncate()
                                    .font_weight(FontWeight::BOLD)
                                    .text_size(px(14.))
                                    .line_height(px(19.))
                                    .text_color(c(0xffffff))
                                    .child(my_name),
                            )
                            .child(
                                div()
                                    .id("account-status")
                                    .when_some(parts.clone(), |d, on| {
                                        d.on_click(move |_, w, cx| {
                                            cx.stop_propagation();
                                            on("status", w, cx);
                                        })
                                    })
                                    .mt(px(1.5))
                                    .truncate()
                                    .text_size(px(12.))
                                    .line_height(px(16.))
                                    .text_color(white_a(0.4))
                                    .child(match status {
                                        Some(_) if crate::profile::status_has_emoji(store, &store.my_npub) => crate::profile::status(
                                            store,
                                            &store.my_npub,
                                            crate::inline::Look::new(INTER, 12., 16., white_a(0.4)),
                                        )
                                        .into_any_element(),
                                        Some(s) => s.into_any_element(),
                                        None => t::rail_set_status().into_any_element(),
                                    }),
                            ),
                    )
                    .when_some(parts, |d, on| {
                        d.child(
                            div()
                                .id("ws-account-caret")
                                .tip(t::rail_switch_account())
                                .ml(px(-6.))
                                .p(px(4.))
                                .flex_none()
                                .on_click(move |_, w, cx| {
                                    cx.stop_propagation();
                                    on("switch", w, cx);
                                })
                                .child(
                                    svg()
                                        .path("ui/caret-down.svg")
                                        .w(px(10.))
                                        .h(px(6.))
                                        .text_color(white_a(0.4))
                                        .group_hover("ws-rail-account", |s| s.text_color(white_a(0.75))),
                                ),
                        )
                    }),
            ),
        ))
}

// ── #chats ──────────────────────────────────────────────────────────────────────────────

fn chat_list(
    app: &VectorApp,
    shared: &Shared,
    store: &Store,
    open: Option<SharedString>,
    (requests, slid, no_messages): (bool, bool, bool),
    cx: &mut Context<VectorApp>,
) -> impl IntoElement {
    let (mut dot_messages, mut dot_requests) = (false, store.has_invites());
    let mut ids: Vec<usize> = Vec::new();
    for (i, chat) in store.chats.iter().enumerate() {
        if !store.listed(chat) {
            continue;
        }
        let request = store.is_request(chat);
        if store.unread_count(chat) > 0 {
            if request {
                dot_requests = true;
            } else {
                dot_messages = true;
            }
        }
        if request == requests {
            ids.push(i);
        }
    }
    fn pick(
        to_requests: bool,
        cx: &mut Context<VectorApp>,
    ) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static {
        cx.listener(move |app, _: &gpui::ClickEvent, _, cx| {
            app.requests_tab = to_requests;
            app.tab_slid = true;
            cx.notify();
        })
    }
    let (to_messages, to_requests) = (pick(false, cx), pick(true, cx));
    let tab = |id: &'static str, label: SharedString, on: bool, dot: bool, click| {
        div()
            .id(id)
            .flex_1()
            .h(px(40.))
            .flex()
            .items_center()
            .justify_center()
            .font_family(RUBIK)
            .text_size(px(14.))
            .font_weight(if on {
                FontWeight::BOLD
            } else {
                FontWeight::MEDIUM
            })
            .text_color(if on { c(0xffffff) } else { white_a(0.38) })
            .when(!on, |d| {
                d.cursor_pointer()
                    .hover(|s| s.text_color(white_a(0.75)))
                    .on_click(click)
            })
            .child(div().relative().child(label).when(dot && !on, |d| {
                d.child(
                    div()
                        .absolute()
                        .top(px(-1.))
                        .right(px(-9.))
                        .size(px(8.))
                        .rounded_full()
                        .bg(c(ACCENT)),
                )
            }))
    };
    // .cc-tab-bar: slides between the halves, but never on the first paint.
    let half = (list_w() - 23.) / 2.;
    let to = if requests { half } else { 0. };
    let bar = div()
        .absolute()
        .bottom(px(-1.))
        .w(px(half))
        .h(px(2.))
        .bg(c(PRIMARY));
    let bar = if slid {
        bar.with_animation(
            SharedString::from(format!("cc-tab-bar-{requests}")),
            gpui::Animation::new(std::time::Duration::from_millis(240))
                .with_easing(crate::kit::bezier(0.2, 0.8, 0.2, 1.)),
            move |d, t| d.left(px(half - to + (2. * to - half) * t)),
        )
        .into_any_element()
    } else {
        bar.left(px(to)).into_any_element()
    };
    let invites: Vec<AnyElement> = if requests {
        store
            .invites
            .iter()
            .filter(|i| {
                !store
                    .profiles
                    .get(i.inviter.as_str())
                    .is_some_and(|p| p.is_blocked)
            })
            .map(|inv| {
                let id = inv.community_id.clone();
                let (a, b, d) = (id.clone(), id.clone(), id);
                crate::community::invite_row(
                    &store,
                    inv,
                    Box::new(cx.listener(move |app, _, window, cx| {
                        app.open_invite_details(d.clone(), window, cx)
                    })),
                    Box::new(cx.listener(move |app, _, window, cx| {
                        app.answer_invite(a.clone(), true, window, cx)
                    })),
                    Box::new(cx.listener(move |app, _, window, cx| {
                        app.answer_invite(b.clone(), false, window, cx)
                    })),
                )
                .into_any_element()
            })
            .collect()
    } else {
        Vec::new()
    };
    let (rows, forced) = chatlist_ops::rows(store, &ids, &app.archive, !invites.is_empty());
    app.sync_chatlist(&rows, store);
    let archive_row = rows
        .first()
        .filter(|r| **r == chatlist_ops::Row::Archive)
        .map(|_| app.archive_row(store, &ids, forced, cx));
    let has_archive = rows.first() == Some(&chatlist_ops::Row::Archive) || ids.iter().any(|&i| store.is_archived(&store.chats[i]));
    let empty = if !ids.is_empty() || !invites.is_empty() {
        None
    } else if requests {
        // .cc-empty
        Some(
            div()
                .mx(px(24.))
                .my(px(28.))
                .text_size(px(14.))
                .line_height(px(20.))
                .text_center()
                .text_color(white_a(0.45))
                .child(t::chats_requests_empty())
                .into_any_element(),
        )
    } else {
        no_messages.then(|| get_started(list_w() - 14., cx).into_any_element())
    };
    let pin_keys: Rc<Vec<String>> = Rc::new(
        rows.iter()
            .filter_map(|r| match r {
                chatlist_ops::Row::Chat { idx, archived: false, .. } => store.chats.get(*idx),
                _ => None,
            })
            .filter(|c| store.pin_rank(&c.id).is_some())
            .map(|c| c.id.clone())
            .collect(),
    );
    let rows = Rc::new(rows);
    let archive_row = RefCell::new(archive_row);
    let store = shared.clone();
    let view = cx.entity().downgrade();
    let state = app.chatlist.clone();
    let notice = app.net_view.as_ref().and_then(|v| crate::routing::notice(v, app.net_stranded));
    let noticed = notice.is_some();
    div()
        .w(px(list_w()))
        .flex_shrink_0()
        .h_full()
        .flex()
        .flex_col()
        .bg(c(LIST_BG))
        .border_r_1()
        .border_color(c(DIVIDER))
        .children(notice.map(|n| {
            crate::routing::notice_line(n, cx.listener(|app, _: &gpui::ClickEvent, window, cx| app.open_settings_path("privacy/routing", window, cx)))
        }))
        .child(
            // .chatlist-head
            div()
                .mt(px(if noticed { 0. } else { 22. }))
                .ml(px(15.))
                .mr(px(12.))
                .h(px(36.))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c(0xffffff))
                        .child(t::chats_title()),
                )
                .child(
                    div()
                        .id("chatlist-new")
                        .tip(t::chats_new_tip())
                        .size(px(32.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(white_a(0.12))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(|app, _, _, cx| {
                            let b = app.new_btn.get().unwrap_or_default();
                            app.show_menu(
                                gpui::point(b.left(), b.bottom() + px(6.)),
                                vec![
                                    (kit::MenuItem::new(t::chats_new_message(), "chat-circle").lead(), MenuAct::NewMessage),
                                    (kit::MenuItem::new(t::chats_new_community(), "users-multi").lead(), MenuAct::NewCommunity),
                                ],
                                cx,
                            );
                        }))
                        .child({
                            let probe = app.new_btn.clone();
                            gpui::canvas(move |b, _, _| probe.set(Some(b)), |_, _, _, _| {}).absolute().size_full()
                        })
                        .child(
                            svg()
                                .path("ui/plus-thin.svg")
                                .size(px(16.))
                                .text_color(c(ICON_MUTED)),
                        ),
                ),
        )
        .child(
            // .cc-tabs
            div()
                .mt(px(10.))
                .mx(px(11.))
                .flex()
                .border_b_1()
                .border_color(white_a(0.2))
                .relative()
                // i18n-exempt: element ids
                .child(tab("Messages", t::chats_tab_messages(), !requests, dot_messages, to_messages))
                // i18n-exempt: element ids
                .child(tab("Requests", t::chats_tab_requests(), requests, dot_requests, to_requests))
                .child(bar),
        )
        .children(empty)
        .when(!invites.is_empty(), |d| {
            d.child(div().pt(px(6.)).flex().flex_col().children(invites))
        })
        .child(
            div()
                .id("chatlist-scroll")
                .flex_1()
                .min_h_0()
                .pt(px(6.))
                .on_scroll(cx.listener(move |app, e: &gpui::ScrollEvent, _, cx| {
                    app.archive_wheel(e, forced, has_archive, cx);
                    app.archive_scrolled(forced);
                }))
                .child(
                    list(state, move |i, _, _| {
                        let Some(row) = rows.get(i).copied() else {
                            return div().into_any_element();
                        };
                        let chatlist_ops::Row::Chat { idx, archived, last } = row else {
                            return archive_row.borrow_mut().take().unwrap_or_else(|| div().into_any_element());
                        };
                        let st = store.borrow();
                        let Some(chat) = st.chats.get(idx) else {
                            return div().into_any_element();
                        };
                        let id = gpui::ElementId::NamedInteger("chat-row".into(), slim_ops::str_hash(&chat.id));
                        let chat_id = chat.id.clone();
                        // Its "2m"-style time ages with the clock, which notifies nothing.
                        let minute = data::ago_key(st.now_ms(), chat.messages.last().map_or(0, |m| m.at));
                        // Opening a chat moves the open-row bar, which a replay would leave behind.
                        let key = minute ^ u64::from(open.as_deref() == Some(chat.id.as_str())) << 63;
                        drop(st);
                        let (store, open, view, pin_keys) = (store.clone(), open.clone(), view.clone(), pin_keys.clone());
                        // A row redraws when the list's data changes; a scroll only moves its last drawing.
                        let row = gpui::keyed(id, key, gpui::StyleRefinement::default().w(px(list_w() - 9.)).h(px(ROW_PITCH)), move |window, cx| {
                            let store = store.borrow();
                            // Inside the row, so its breath redraws this row alone.
                            if !store.typers(&chat_id).is_empty() {
                                gpui::wake_window_in(window, cx, BREATH);
                            }
                            match store.chats.get(idx).filter(|c| c.id == chat_id) {
                                Some(chat) => wide_chat_row(&store, chat, open.as_deref(), archived, &view, &pin_keys),
                                None => div().into_any_element(),
                            }
                        });
                        if archived && last {
                            div()
                                .pb(px(6.))
                                .child(div().pb(px(6.)).border_b_1().border_color(white_a(0.06)).child(row))
                                .into_any_element()
                        } else {
                            row.into_any_element()
                        }
                    })
                    .size_full()
                    .pb(px(if app.is_slim { 16. } else { 8. }))
                    .edge_fade(px(24.)),
                )
                .child(kit::pump()),
        )
}

/// `.chatlist-get-started`: the empty list's first step, which rides the New Chat button.
/// `width` is the card's own: its second line shows from 290px, as the container query does.
fn get_started(width: f32, cx: &mut Context<VectorApp>) -> impl IntoElement {
    div().pt(px(6.)).px(px(7.)).child(
        div()
            .id("chatlist-get-started")
            .relative()
            .overflow_hidden()
            .h(px(50.))
            .flex()
            .items_center()
            .gap(px(10.))
            .rounded_full()
            .border_1()
            .border_color(crate::theme::ta(crate::theme::ACCENT, 0.5))
            .bg(c(0x000000))
            .cursor_pointer()
            .on_click(cx.listener(|app, _, window, cx| app.open_new_chat(window, cx)))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(gpui::relative(0.35))
                    .right_0()
                    .rounded_r_full()
                    .bg(gpui::linear_gradient(
                        90.,
                        gpui::linear_color_stop(crate::theme::ta(crate::theme::ACCENT, 0.), 0.),
                        gpui::linear_color_stop(crate::theme::ta(crate::theme::ACCENT, 0.3), 1.),
                    )),
            )
            .child(
                div()
                    .ml(px(5.))
                    .size(px(38.))
                    .flex_shrink_0()
                    .rounded_full()
                    .border_1()
                    .border_color(c(0x191919))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        svg()
                            .path("icons/add-user.svg")
                            .size(px(17.))
                            .text_color(c(ACCENT)),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .pr(px(12.))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(15.))
                            .line_height(px(18.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(c(0xf7f4f4))
                            .child(t::chats_get_started()),
                    )
                    .when(width >= 290., |d| {
                        d.child(
                            div()
                                .mt(px(1.))
                                .truncate()
                                .text_size(px(12.))
                                .line_height(px(14.))
                                .text_color(white_a(0.7))
                                .child(t::chats_get_started_text()),
                        )
                    }),
            ),
    )
}

/// `.chatlist-contact` (ChatlistRow.svelte).
/// The chat list's last-message line (`chatPreviewText`).
/// `.typing-strip`: who is typing in the open chat, in the room the last row keeps clear
/// above the composer.
fn typing_strip(store: &Store, chat: &str, fade: f32, window: &Window) -> Option<AnyElement> {
    const FACES: usize = 3;
    let typers = store.typers(chat);
    if typers.is_empty() {
        return None;
    }
    let names: Vec<String> = if typers.len() > 3 { Vec::new() } else { typers.iter().map(|n| crate::kit::escape(&store.name(n))).collect() };
    let name = |i: usize| names.get(i).map_or("", String::as_str);
    let line = crate::t::typing_strip(typers.len(), name(0), name(1), name(2));
    let strong = gpui::HighlightStyle { font_weight: Some(FontWeight::SEMIBOLD), color: Some(c(0xffffff).into()), ..Default::default() };
    let (said, _) = crate::kit::untag(&line);
    let text = div().min_w_0().overflow_hidden().whitespace_nowrap().child(crate::kit::rich_with(&line, strong)).spoken(said);
    Some(
        div()
            .id("typing-strip")
            .status()
            .absolute()
            .bottom_0()
            .left_0()
            .right_0()
            .h(px(58.))
            .pt(px(32.))
            .px(px(16.))
            .flex()
            .items_start()
            .gap(px(7.))
            .text_size(px(12.5))
            .line_height(px(18.))
            .text_color(white_a(0.55))
            .when(fade > 0., |d| {
                d.child(
                    div().absolute().top_0().bottom_0().left_0().right(px(10.)).opacity(fade).bg(gpui::linear_gradient(
                        180.,
                        gpui::linear_color_stop(ca(3, 3, 3, 0.), 0.),
                        gpui::linear_color_stop(c(0x030303), 1.),
                    )),
                )
            })
            .child(div().flex().flex_shrink_0().children(typers.iter().take(FACES).enumerate().map(|(i, n)| {
                div()
                    .size(px(18.))
                    .rounded_full()
                    .shadow(vec![gpui::BoxShadow { color: c(0x030303), offset: gpui::point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(1.), inset: false }])
                    .when(i > 0, |d| d.ml(px(-6.)))
                    .child(avatar(store, n, 18.))
            })))
            .child(gpui::img(gpui::ImageSource::Render(typing_dots(window.scale_factor()))).id("typing-dots").size(px(18.)).flex_shrink_0())
            .child(text)
            .into_any_element(),
    )
}

/// `.chat-messages::before`: a theme's picture over the whole window (`position: fixed`), faint
/// and covering. Drawn within `bounds`, less `hole` (the chat pane, which lays it under its
/// messages itself).
fn theme_backdrop((png, opacity): (&'static [u8], f32), hole: Option<gpui::Bounds<gpui::Pixels>>) -> impl IntoElement {
    thread_local! {
        static DECODED: RefCell<Option<(usize, Arc<gpui::RenderImage>)>> = const { RefCell::new(None) };
    }
    let image = DECODED.with_borrow_mut(|held| {
        if let Some((_, image)) = held.as_ref().filter(|(at, _)| *at == png.as_ptr() as usize) {
            return Some(image.clone());
        }
        let img = image::load_from_memory_with_format(png, image::ImageFormat::Png).ok()?.to_rgba8();
        let image = Arc::new(gpui::RenderImage::new(vec![image::Frame::new(crate::media::to_bgra(img))]));
        *held = Some((png.as_ptr() as usize, image.clone()));
        Some(image)
    });
    div().absolute().inset_0().opacity(opacity).children(image.map(|image| {
        gpui::canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let whole = gpui::Bounds::new(gpui::Point::default(), window.viewport_size());
                let cover = gpui::ObjectFit::Cover.get_bounds(whole, image.size(0));
                let parts = match hole {
                    None => vec![bounds],
                    Some(h) => vec![
                        gpui::Bounds::from_corners(whole.origin, gpui::point(h.left(), whole.bottom())),
                        gpui::Bounds::from_corners(gpui::point(h.right(), whole.top()), whole.bottom_right()),
                        gpui::Bounds::from_corners(gpui::point(h.left(), whole.top()), gpui::point(h.right(), h.top())),
                        gpui::Bounds::from_corners(gpui::point(h.left(), h.bottom()), gpui::point(h.right(), whole.bottom())),
                    ],
                };
                for part in parts {
                    let _ = window.paint_image(part, cover, gpui::Corners::default(), image.clone(), 0, false);
                }
            },
        )
        .size_full()
    }))
}

/// `typing-wave`: three dots, each up 1.5px and fully lit at 30% of a 1.2s beat.
fn typing_dots(scale: f32) -> Arc<gpui::RenderImage> {
    crate::sprite::strip("typing-wave", scale, 18, &crate::sprite::times(1.2, 20.), 1.2, |t, buf, k| {
        for i in 0..3 {
            let p = ((t - i as f32 * 0.15) / 1.2).rem_euclid(1.);
            let w = if p < 0.3 { p / 0.3 } else if p < 0.6 { 1. - (p - 0.3) / 0.3 } else { 0. };
            let w = w * w * (3. - 2. * w);
            crate::sprite::disc(buf, (2. + 7. * i as f32) * k, (9. - 1.5 * w) * k, 2. * k, 0xffffff, 0.7 * (0.45 + 0.55 * w));
        }
    })
}

/// The typing preview's 6s breath steps at 10 fps: smooth at that pace, a third the redraws.
const BREATH: std::time::Duration = std::time::Duration::from_millis(100);

fn preview_line(store: &Store, chat: &SerializableChat, color: gpui::Hsla) -> AnyElement {
    preview_line_at(store, chat, color, 13., 18.)
}

fn preview_line_at(store: &Store, chat: &SerializableChat, color: gpui::Hsla, size: f32, line: f32) -> AnyElement {
    let typers = store.typers(&chat.id);
    let group = chat.chat_type != vector_core::ChatType::DirectMessage;
    if let Some(text) = data::typing_text(&typers, group, |n| store.name(n)) {
        // `.typing-indicator-text`: white into grey, breathing over 6s.
        let phase = (crate::attachments::EPOCH.elapsed().as_secs_f32() / 6.).fract();
        return div()
            .overflow_hidden()
            .text_size(px(size))
            .line_height(px(line))
            .child(crate::kit::gradient_text_in(&text, 0., phase, c(0xffffff), c(0x808080)))
            .into_any_element();
    }
    let look = crate::inline::Look::new(RUBIK, size, line, color);
    let Some(m) = chat.messages.last() else {
        let text = match chat.metadata.get_member_count() {
            _ if !group => t::chats_preview_start(),
            Some(n) => t::chats_preview_members(n),
            None => t::chats_preview_empty(),
        };
        let atom = crate::inline::Atom::Text { text, look: look.clone(), kind: crate::inline::Kind::Plain };
        return crate::inline::inline(vec![atom], look).into_any_element();
    };
    let plain = |text: SharedString| crate::inline::Atom::Text { text, look: look.clone(), kind: crate::inline::Kind::Plain };
    let mine = |body: SharedString| if m.mine { t::chats_preview_mine(body.as_ref()) } else { body };
    let atoms = if m.pending {
        vec![plain(t::chats_preview_sending())]
    } else if store.payments.contains_key(&m.id) {
        vec![plain(mine(t::chats_preview_payment()))]
    } else if m.content.is_empty() && !m.attachments.is_empty() {
        vec![plain(mine(t::chats_preview_sent(data::file_type(&m.attachments[0].extension).1.as_ref())))]
    } else {
        let (before, _, after) = if m.mine {
            crate::kit::around(&t::chats_preview_mine("<body></body>"), "body")
        } else {
            Default::default()
        };
        let mut v = Vec::new();
        if !before.is_empty() {
            v.push(plain(before.into()));
        }
        let content = crate::texttime::localize(
            &m.content,
            &m.text_spans,
            (store.now_ms() / 1000) as f64,
        );
        let content = store.resolve_mentions(&content, store.community_of(&chat.id).map(|c| c.community_id.as_str()));
        let mut atoms = crate::preview::atoms(&crate::embeds::for_preview(&content), usize::MAX, &look);
        if !m.emoji_tags.is_empty() {
            let media = crate::media::shared();
            let custom = |code: &str, _: f32| {
                let tag = m.emoji_tags.iter().find(|t| t.shortcode == code)?;
                Some(media.borrow_mut().custom(&timeline::emoji_source(store, &tag.url), false))
            };
            atoms = crate::preview::with_customs(atoms, &custom);
            // Emoji alone close up, as the timeline's jumbo row does: chained ones form a picture.
            let only_emoji = atoms.iter().all(|a| match a {
                crate::inline::Atom::Text { text, .. } => text.trim().is_empty(),
                _ => true,
            });
            if only_emoji {
                atoms.retain(|a| !matches!(a, crate::inline::Atom::Text { .. }));
            }
        }
        v.extend(atoms);
        if !after.is_empty() {
            v.push(plain(after.into()));
        }
        v
    };
    crate::inline::inline(atoms, look)
        .single_line()
        .held()
        .into_any_element()
}

/// One row of the wide chat list, with its taps and, pinned, its drag.
fn wide_chat_row(store: &Store, chat: &SerializableChat, open: Option<&str>, archived: bool, view: &gpui::WeakEntity<VectorApp>, pin_keys: &Rc<Vec<String>>) -> AnyElement {
    let active = open == Some(chat.id.as_str());
    let id: SharedString = chat.id.clone().into();
    let (open_view, menu_view, menu_id) = (view.clone(), view.clone(), chat.id.clone());
    let pinned = store.pin_rank(&chat.id).is_some();
    let mut row = chat_row(store, chat, active, pinned)
        .on_click(move |_, window, cx| {
            let id = id.clone();
            open_view
                .update(cx, |app, cx| {
                    app.open_chat(id, window, cx);
                    cx.notify();
                })
                .ok();
        })
        .on_mouse_down(MouseButton::Right, move |e, _, cx| {
            let (id, at) = (menu_id.clone(), e.position);
            menu_view.update(cx, |app, cx| app.chat_row_menu(id, at, cx)).ok();
        });
    if pinned && !archived {
        let name = store.name(&chat.id).into();
        row = chatlist_ops::pin_draggable(row, chat.id.clone(), name, pin_keys.clone(), view.clone());
    }
    row.into_any_element()
}

fn chat_row(store: &Store, chat: &SerializableChat, active: bool, pinned: bool) -> gpui::Stateful<gpui::Div> {
    let unread = store.unread_count(chat) > 0 && !active;
    let badge = if active { 0 } else { crate::pings::badge(store, chat) };
    let (name_color, name_weight) = match (unread, active) {
        (true, _) => (c(0xffffff), FontWeight::BOLD),
        (false, true) => (c(0xffffff), FontWeight::NORMAL),
        _ => (white_a(0.75), FontWeight::NORMAL),
    };
    let preview_color = if active {
        white_a(0.85)
    } else if unread {
        c(PREVIEW_UNREAD)
    } else {
        ca(160, 160, 160, 0.5)
    };
    let last = chat.messages.last().map(|m| m.at).unwrap_or(0);
    div()
        .id(SharedString::from(format!("row-{}", chat.id)))
        .motion_host()
        .h(px(ROW_PITCH))
        .w(px(list_w() - 9.))
        .pb(px(4.))
        .child(
            div()
                .relative()
                .h(px(50.))
                .flex()
                .items_center()
                .pl(px(12.))
                .child(
                    kit::StateBar {
                        key: SharedString::from(format!("row-bar-{}", chat.id)),
                        left: -1.,
                        width: 3.,
                        edge: true,
                        radius: 3.,
                        tick: kit::Tick::Frac(0.35),
                        full: kit::Full::Inset(5.),
                    }
                    .view(active, active, c(PRIMARY)),
                )
                .child(avatar(store, &chat.id, 40.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h(px(40.))
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .h(px(20.))
                                .pl(px(10.))
                                .pr(px(15.))
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .child(
                                    div()
                                        .min_w_0()
                                        .truncate()
                                        .font_family(RUBIK)
                                        .text_size(px(15.))
                                        .line_height(px(20.))
                                        .font_weight(name_weight)
                                        .text_color(name_color)
                                        .child(store.name(&chat.id)),
                                )
                                .when(store.profiles.get(&chat.id).is_some_and(|p| p.bot), |d| {
                                    d.child(svg().path("icons/bot.svg").size(px(14.)).flex_shrink_0().text_color(c(ACCENT)))
                                })
                                .when(pinned, |d| {
                                    d.child(svg().path("icons/pin.svg").size(px(14.)).flex_shrink_0().text_color(c(ACCENT)))
                                })
                                .when(badge > 0, |d| d.child(crate::pings::row_pill(badge).ml_auto())),
                        )
                        .child(
                            div()
                                .mt(px(-4.))
                                .h(px(24.))
                                .pr(px(10.))
                                .flex()
                                .items_center()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .ml(px(10.))
                                        .mr(px(8.))
                                        .overflow_hidden()
                                        .child(preview_line(store, chat, preview_color)),
                                )
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .text_size(px(11.))
                                        .text_color(c(LIST_TIME))
                                        .child(data::time_ago(store.now_ms(), last)),
                                ),
                        ),
                ),
        )
}

// ── .chat ───────────────────────────────────────────────────────────────────────────────

fn empty_pane(viktor: Option<Entity<crate::viktor::Viktor>>) -> AnyElement {
    if let Some(viktor) = viktor {
        return div()
            .flex_1()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .child(intro(viktor))
            .into_any_element();
    }
    div()
        .flex_1()
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .child(img("icons/vector-logo.svg").w(px(128.)).h(px(132.)).opacity(0.1))
        .child(
            div()
                .mt(px(14.))
                .text_size(px(14.))
                .line_height(px(24.))
                .text_color(white_a(0.35))
                .child(t::welcome_pick()),
        )
        .into_any_element()
}

/// `.chatlist-intro` in the empty conversation pane: Viktor's welcome, pointing at the Hub.
fn intro(viktor: Entity<crate::viktor::Viktor>) -> impl IntoElement {
    let html = t::welcome_text();
    let (before, rest) = html.split_once("<link>").unwrap_or((&html, ""));
    let (inside, after) = rest.split_once("</link>").unwrap_or((rest, ""));
    let text = format!("{before}{inside}{after}");
    let link = before.len()..before.len() + inside.len();
    let accent = gpui::HighlightStyle {
        color: Some(c(ACCENT)),
        ..Default::default()
    };
    let words = gpui::InteractiveText::new(
        "intro-text",
        gpui::StyledText::new(text).with_highlights([(link.clone(), accent)]),
    )
    .on_click(vec![link], |_, _, cx| {
        cx.open_url("https://vectorapp.io/hub")
    });
    div()
        .max_w(px(448.))
        .px(px(24.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(18.))
        .text_center()
        .child(viktor)
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .mb(px(10.))
                        .text_size(px(24.))
                        .line_height(px(29.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c(0xf7f4f4))
                        .child(t::welcome_title()),
                )
                .child(
                    div()
                        .text_size(px(15.))
                        .line_height(px(15. * 1.55))
                        .text_color(white_a(0.55))
                        .child(words),
                ),
        )
        .with_animation(
            "intro-in",
            gpui::Animation::new(std::time::Duration::from_millis(400))
                .with_easing(kit::bezier(0.22, 1., 0.36, 1.)),
            |d, t| d.opacity(t).mt(px(8. * (1. - t))),
        )
}

impl VectorApp {
    fn dm_header(
        &self,
        store: &Store,
        id: &SharedString,
        papered: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let id = id.clone();
        let notes = store.my_npub.as_str() == id.as_ref();
        let subtext = if notes {
            t::chat_notes_subtitle().to_string()
        } else if store.stream_hidden(&id) {
            String::new()
        } else {
            store.profiles.get(id.as_ref()).map(|p| crate::profile::status_title(p)).unwrap_or_default()
        };
        let name_row = div()
            .id("chat-header-info")
            .motion_live()
            .when(!notes, |d| {
                let id = id.to_string();
                d.cursor_pointer().on_click(cx.listener(move |app, _, _, cx| app.open_profile(id.clone(), cx)))
            })
            .flex()
            .items_center()
            .gap(px(6.))
            .min_w_0()
            .max_w_full()
            .child(if notes { div().into_any_element() } else { avatar(store, &id, 22.).into_any_element() })
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_family(RUBIK)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(18.72))
                    .line_height(px(24.))
                    .text_color(c(TEXT))
                    .child(if notes { t::chat_notes().to_string() } else { store.name(&id) }),
            );
        let menu = !notes || store.chat(&id).is_some();
        // The header's grid: centred while the name fits, else it takes the room up to the buttons.
        let actions_w = 40. * ((!notes) as u8 + menu as u8) as f32 + 10.;
        div()
            .h(px(61.))
            .flex_shrink_0()
            .relative()
            .map(|d| crate::theme::chat_header_ground(d, papered))
            .flex()
            .justify_center()
            .map(|d| {
                if subtext.is_empty() {
                    d.items_center()
                        .child(div().flex_1())
                        .child(div().px(px(10.)).min_w_0().flex().child(name_row.mt(px(5.))))
                        .child(div().flex_1().min_w(px(actions_w)))
                } else {
                    d.child(
                        div()
                            .pt(px(9.))
                            .max_w(gpui::relative(0.6))
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(name_row)
                            .child(
                                div()
                                    .max_w_full()
                                    .overflow_hidden()
                                    .opacity(0.8)
                                    .child(if !notes && crate::profile::status_has_emoji(store, &id) {
                                        crate::profile::status(store, &id, crate::inline::Look::new(INTER, 14., 24., c(TEXT))).into_any_element()
                                    } else {
                                        crate::inline::emoji_line(&subtext, crate::inline::Look::new(INTER, 14., 24., c(TEXT)), 17., 1.).into_any_element()
                                    }),
                            ),
                    )
                }
            })
            .child(
                div()
                    .absolute()
                    .right(px(10.))
                    .top(px(10.))
                    .flex()
                    .when(!notes, |d| {
                        let peer = id.to_string();
                        d.child(
                            div()
                                .id("chat-call")
                                .aria_label(t::chat_call())
                                .size(px(40.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .on_click(cx.listener(move |app, _, _, cx| {
                                    app.with_realtime_consent(CallGo::Start(peer.clone()), cx)
                                }))
                                .child(
                                    svg()
                                        .path("ui/call.svg")
                                        .size(px(22.))
                                        .text_color(c(ICON_MUTED)),
                                ),
                        )
                    })
                    .when(!self.is_slim, |d| d.child(crate::search::button(cx.listener(|app, _, window, cx| app.open_search(true, window, cx)))))
                    .when(menu, |d| d.child({
                        let probe = self.chat_menu_btn.clone();
                        let chat = id.to_string();
                        div()
                            .id("chat-menu")
                            .tip(t::chat_options())
                            .relative()
                            .size(px(40.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .on_click(cx.listener(move |app, _, _, cx| app.open_chat_menu(chat.clone(), cx)))
                            .child(
                                gpui::canvas(move |b, _, _| probe.set(Some(b)), |_, _, _, _| {})
                                    .absolute()
                                    .size_full(),
                            )
                            .child(
                                svg()
                                    .path("ui/menu-dots.svg")
                                    .size(px(28.))
                                    .text_color(c(ICON_MUTED)),
                            )
                    })),
            )
    }

    /// Under the header's ⋯, as `showContextMenu` places it.
    fn chat_menu_at(&self) -> gpui::Point<gpui::Pixels> {
        let b = self.chat_menu_btn.get().unwrap_or_default();
        gpui::point(b.right(), b.bottom() + px(4.))
    }

    /// What the open chat's wallpaper layer should show: a staged pick, else the chat's own
    /// unless backgrounds are off or it is a request's.
    fn wallpaper_key(&self) -> Option<crate::wallpaper::Key> {
        self.wallpaper_look().map(|(k, _)| k)
    }

    /// What sizes the chat pane besides the window: a member list beside it, the phone layout.
    fn chat_layout(&self) -> (bool, bool) {
        (self.community.as_ref().is_some_and(|v| v.panel), self.is_slim)
    }

    /// The open chat's wallpaper and how far it is dimmed (100 = not at all).
    fn wallpaper_look(&self) -> Option<(crate::wallpaper::Key, u8)> {
        let id = self.open.as_ref()?;
        // Before the pane's first layout, the size its layout had last time; never seen, unknown
        // (0×0), when only a saved bake can show.
        let size = match self.chat_box.get() {
            Some(b) => (f32::from(b.size.width).round() as u32, f32::from(b.size.height).round() as u32),
            None => self.chat_margins.borrow().get(&self.chat_layout()).map_or((0, 0), |(w, h)| ((self.vw - w).round() as u32, (self.vh - h).round() as u32)),
        };
        if let Some(p) = self.wallpaper.preview.as_ref().filter(|p| p.chat == id.as_ref()) {
            return Some((crate::wallpaper::Key { path: p.path.clone(), ts: p.ts, blur: p.blur, size, stored: false }, p.dim.min(100)));
        }
        let store = self.store.borrow();
        let chat = store.chat(id)?;
        let streaming = store.streamer.on && store.streamer.hide_wallpapers;
        if !self.chat_bg || streaming || chat.wallpaper_path.is_empty() || store.is_request(chat) {
            return None;
        }
        let key = crate::wallpaper::Key {
            path: store.media_root.join(&chat.wallpaper_path),
            ts: chat.wallpaper_ts,
            blur: chat.wallpaper_blur.min(30),
            size,
            stored: true,
        };
        Some((key, chat.wallpaper_dim.min(100)))
    }

    /// Clear away the bakes of wallpapers no chat shows any more (see [`crate::wallpaper::sweep`]).
    fn sweep_wallpapers(&mut self, cx: &mut Context<Self>) {
        let live: Vec<crate::wallpaper::Key> = {
            let store = self.store.borrow();
            store
                .chats
                .iter()
                .filter(|c| !c.wallpaper_path.is_empty())
                .map(|c| crate::wallpaper::Key {
                    path: store.media_root.join(&c.wallpaper_path),
                    ts: c.wallpaper_ts,
                    blur: c.wallpaper_blur.min(30),
                    size: (0, 0),
                    stored: true,
                })
                .collect()
        };
        let home = vector_core::db::account_dir(&self.store.borrow().my_npub).ok().map(|d| crate::wallpaper::account_bakes(&d.join("wallpapers")));
        let disk = crate::wallpaper::sweep(&mut self.wallpaper, &live, home);
        cx.background_executor().spawn(async move { disk() }).detach();
    }

    fn sync_wallpaper(&mut self, cx: &mut Context<Self>) {
        // Once the chats are in: swept against none, every bake would go.
        if !self.wallpaper.swept_once && self.open.is_some() {
            self.wallpaper.swept_once = true;
            self.sweep_wallpapers(cx);
        }
        let want = self.wallpaper_key();
        let waiting = want.is_some();
        if let Some(job) = self.wallpaper.want(want) {
            self.bake_wallpaper(job, cx);
        } else if waiting && !self.wallpaper.waking && let Some(left) = self.wallpaper.settles_in() {
            self.wallpaper.waking = true;
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(left).await;
                this.update(cx, |this, cx| {
                    this.wallpaper.waking = false;
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    fn bake_wallpaper(&mut self, job: crate::wallpaper::Job, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let (key, decoded, image) = cx.background_executor().spawn(async move { crate::wallpaper::bake(job) }).await;
            this.update(cx, |this, cx| {
                if let Some(next) = this.wallpaper.baked(key, decoded, image) {
                    this.bake_wallpaper(next, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// `startWallpaperChange`: pick a picture, stage it, and open the sliders.
    fn pick_wallpaper(&mut self, chat: String, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            filters: crate::pickers::wallpaper(),
            prompt: None,
        });
        let live = self.live;
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else { return };
            let paths = cx.background_executor().spawn(async move { crate::picked::on_disk(paths) }).await;
            let Some(path) = paths.into_iter().next() else { return };
            let picked = path.to_string_lossy().to_string();
            if live {
                this.update(cx, |this, cx| {
                    this.processing = Some(t::wallpaper_processing().into());
                    cx.notify();
                })
                .ok();
            }
            let staged = if live {
                let chat = chat.clone();
                backend::run(vector_core::db::scoped(async move {
                    vector_core::wallpaper::prepare_wallpaper_preview(&chat, &picked)
                        .await
                        .map(|p| (std::path::PathBuf::from(p.path), p.was_animated, p.recommended_dim))
                }))
                .await
                .unwrap_or_else(|_| Err("cancelled".into()))
            } else {
                Ok((path, false, crate::wallpaper::DEFAULT_DIM))
            };
            this.update(cx, |this, cx| {
                this.processing = None;
                match staged {
                    Ok((path, animated, recommended)) => this.stage_wallpaper(chat, path, animated, recommended, cx),
                    Err(e) => this.notice(&t::wallpaper_bad_image(), e, cx),
                }
            })
            .ok();
        })
        .detach();
    }

    /// `applyWallpaperPreview`: a re-pick keeps the chat's settings; a first takes the
    /// suggested brightness.
    fn stage_wallpaper(&mut self, chat: String, path: std::path::PathBuf, animated: bool, recommended: u8, cx: &mut Context<Self>) {
        use crate::wallpaper::{DEFAULT_BLUR, Preview};
        let (blur, dim) = match self.store.borrow().chat(&chat).filter(|c| !c.wallpaper_path.is_empty()) {
            Some(c) => (c.wallpaper_blur, c.wallpaper_dim),
            None => (DEFAULT_BLUR, recommended),
        };
        // device-clock: a cache key, never compared with a time.
        let ts = chrono::Utc::now().timestamp_millis() as u64;
        self.wallpaper.preview = Some(Preview { chat, path, blur, dim, ts });
        self.wallpaper.busy = false;
        self.wallpaper.label = t::wallpaper_edit_mode().into();
        self.wallpaper.set_editing(true);
        if animated {
            let mut popup = kit::Popup::notice(t::wallpaper_static_title());
            popup.text = Some(t::wallpaper_static_text());
            self.popup = Some((popup, PopupAct::Notice));
        }
        cx.notify();
    }

    fn wallpaper_slider(&mut self, blur: bool, value: u8, cx: &mut Context<Self>) {
        if let Some(p) = self.wallpaper.preview.as_mut() {
            if blur {
                p.blur = value.min(30);
            } else {
                p.dim = value.clamp(10, 100);
            }
            cx.notify();
        }
    }

    /// `confirmWallpaperChange`: send the staged picture with its settings.
    fn save_wallpaper(&mut self, cx: &mut Context<Self>) {
        let Some(p) = self.wallpaper.preview.as_ref() else { return };
        if self.wallpaper.busy {
            return;
        }
        let (chat, blur, dim) = (p.chat.clone(), p.blur, p.dim);
        self.wallpaper.busy = true;
        self.wallpaper.label = t::wallpaper_uploading().into();
        let rx = if self.live {
            backend::run(vector_core::db::scoped(async move {
                vector_core::wallpaper::publish_wallpaper(&chat, blur, dim).await
            }))
        } else {
            let (tx, rx) = futures::channel::oneshot::channel();
            let _ = tx.send(Ok(()));
            rx
        };
        cx.spawn(async move |this, cx| {
            let res = rx.await.unwrap_or_else(|_| Err("cancelled".into()));
            this.update(cx, |this, cx| {
                this.wallpaper.busy = false;
                this.wallpaper.label = t::wallpaper_edit_mode().into();
                match res {
                    Ok(()) => {
                        this.wallpaper.preview = None;
                        this.wallpaper.set_editing(false);
                        if !this.chat_bg {
                            let mut popup = kit::Popup::notice(t::wallpaper_hidden_title());
                            popup.text = Some(t::wallpaper_hidden_text());
                            this.popup = Some((popup, PopupAct::Notice));
                        }
                    }
                    Err(e) => this.notice_plain(&t::wallpaper_not_sent(), &e, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// `cancelWallpaperChange`: drop the staged picture.
    fn cancel_wallpaper(&mut self, cx: &mut Context<Self>) {
        let Some(p) = self.wallpaper.preview.take() else { return };
        self.wallpaper.set_editing(false);
        if self.live {
            let chat = p.chat;
            let _ = backend::run(vector_core::db::scoped(async move {
                let _ = vector_core::wallpaper::cancel_wallpaper_preview(&chat).await;
            }));
        }
        cx.notify();
    }

    /// Send held for 500ms opens the timer picker rather than sending.
    fn send_press(&mut self, cx: &mut Context<Self>) {
        let n = self.send_held.map_or(0, |n| n + 1);
        self.send_held = Some(n);
        self.send_long = false;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(500)).await;
            this.update(cx, |app, cx| {
                if app.send_held == Some(n) {
                    app.send_long = true;
                    app.open_send_timer(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// The timer picker, from a right-click or a long press on Send.
    fn open_send_timer(&mut self, cx: &mut Context<Self>) {
        let Some(chat) = self.open.clone() else { return };
        let b = self.send_btn.get().unwrap_or_default();
        self.open_self_destruct(chat.to_string(), gpui::point(b.right(), b.bottom() + px(4.)));
        cx.notify();
    }

    /// `buildChatMenuItems`: what the open chat's ⋯ offers.
    fn open_chat_menu(&mut self, chat: String, cx: &mut Context<Self>) {
        let mut items = vec![kit::MenuItem::new(t::search_in_chat(), "search"), kit::MenuItem::new(t::chat_menu_self_destruct(), "clock")];
        let mut acts = vec![MenuAct::SearchHere, MenuAct::SelfDestruct(chat.clone())];
        if backend::translate::translator().is_some() {
            let on = backend::translate::auto(&chat);
            items.push(kit::MenuItem { hint: on.then(|| "\u{2713}".into()), ..kit::MenuItem::new(t::chat_menu_auto_translate(), "globe") });
            acts.push(MenuAct::AutoTranslate(chat.clone()));
        }
        let community = self.store.borrow().community_of(&chat).map(|c| c.community_id.clone());
        if let Some(community) = community
            && self.community_caps(&community).contains("manage_channels")
        {
            items.push(kit::MenuItem::new(t::chat_menu_edit_channel(), "edit"));
            acts.push(MenuAct::EditChannel {
                community,
                channel: chat.clone(),
                category: false,
            });
        }
        let papered = self.store.borrow().chat(&chat).map(|c| !c.wallpaper_path.is_empty());
        if let Some(papered) = papered.filter(|_| self.store.borrow().community_of(&chat).is_none()) {
            items.push(kit::MenuItem::new(t::chat_menu_wallpaper_change(), "image"));
            acts.push(MenuAct::ChangeWallpaper(chat.clone()));
            if papered {
                items.push(kit::MenuItem::new(t::chat_menu_wallpaper_remove(), "trash"));
                acts.push(MenuAct::RemoveWallpaper(chat));
            }
        }
        self.menu_trail.clear();
        self.menu = Some((self.chat_menu_at(), items, acts));
        cx.notify();
    }

    /// The timer's durations, the current one ticked; a pick applies to the next send.
    fn open_self_destruct(&mut self, chat: String, at: gpui::Point<gpui::Pixels>) {
        let options: [(SharedString, Option<u64>); 8] = [
            (t::self_destruct_permanent(), None),
            (t::self_destruct_weeks(1), Some(604_800)),
            (t::self_destruct_days(1), Some(86_400)),
            (t::self_destruct_hours(6), Some(21_600)),
            (t::self_destruct_hours(1), Some(3_600)),
            (t::self_destruct_minutes(5), Some(300)),
            (t::self_destruct_seconds(60), Some(60)),
            (t::self_destruct_seconds(10), Some(10)),
        ];
        let current = if self.live { vector_core::self_destruct::chat_duration_secs(&chat) } else { self.self_destruct };
        let items = options
            .iter()
            .map(|(label, secs)| kit::MenuItem {
                label: label.clone(),
                hint: (*secs == current).then(|| "\u{2713}".into()),
                ..Default::default()
            })
            .collect();
        let acts = options.iter().map(|(_, secs)| MenuAct::SetSelfDestruct(chat.clone(), *secs)).collect();
        self.menu_trail.clear();
        self.menu = Some((at, items, acts));
    }

    /// Speaking glows step every frame while any is lit: their shadows are restyled in the
    /// presented frame, so nothing renders, lays out or paints for them.
    pub(super) fn arm_glows(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.glows_armed.replace(true) {
            return;
        }
        let app = cx.entity().downgrade();
        window.on_next_frame(move |window, cx| {
            app.update(cx, |app, cx| {
                app.glows_armed.set(false);
                let me = app.store.borrow().my_npub.clone();
                let channel = app.voice.session.as_ref().map(|s| s.channel_id.clone());
                // Fixtures: VECTOR_GLOW_UNFOCUSED lets a test window measure them behind another app.
                let shown = window.is_window_active() || cfg!(feature = "devctl") && std::env::var_os("VECTOR_GLOW_UNFOCUSED").is_some();
                let mut lit = channel.is_some_and(|ch| app.voice.tick_glow(&ch, &me, app.live));
                lit |= app.call.tick_glow(app.live);
                window.present_live();
                if lit && shown && !gpui::animations_asleep() {
                    app.arm_glows(window, cx);
                }
            })
            .ok();
        });
    }

    /// Streaming animations step in the presented frame, each at its own pace: no render,
    /// layout or paint unless something else asks for one.
    pub(super) fn arm_streams(&self, due: std::time::Duration, window: &mut Window, cx: &mut Context<Self>) {
        if self.streams_armed.replace(true) {
            return;
        }
        let app = cx.entity().downgrade();
        let step = move |window: &mut Window, cx: &mut gpui::App| {
            app.update(cx, |app, cx| {
                app.streams_armed.set(false);
                let moving = window.is_window_active() && !gpui::animations_asleep() && gpui::animations_held().is_none();
                let probe = gpui::draw_stats::probe_start();
                let mut media = app.media.borrow_mut();
                media.mark_streams_seen(window);
                let next = media.tick_streams(moving);
                window.present_live();
                gpui::draw_stats::probe_since("stream_step", probe);
                for old in media.stream_retired.drain(..) {
                    let _ = window.drop_image(old);
                }
                drop(media);
                if let Some(due) = next {
                    app.arm_streams(due, window, cx);
                }
            })
            .ok();
        };
        // A frame early, so the swap lands on the frame it is due for.
        match due.checked_sub(std::time::Duration::from_millis(8)) {
            None => window.on_next_frame(step),
            Some(wait) => {
                cx.spawn_in(window, async move |_, cx| {
                    cx.background_executor().timer(wait).await;
                    cx.update(|window, _| window.on_next_frame(step)).ok();
                })
                .detach();
            }
        }
    }

    /// The chat's 3D models step in the presented frame once they have faded in: no render,
    /// layout or paint while they turn.
    pub(super) fn arm_models(&self, due: std::time::Duration, window: &mut Window, cx: &mut Context<Self>) {
        if self.models_armed.replace(true) {
            return;
        }
        let app = cx.entity().downgrade();
        let step = move |window: &mut Window, cx: &mut gpui::App| {
            app.update(cx, |app, cx| {
                app.models_armed.set(false);
                let mut media = app.media.borrow_mut();
                let models = &mut media.models;
                models.active = window.is_window_active() && !gpui::animations_asleep();
                models.mark_seen(window);
                let next = models.tick();
                window.present_live();
                for old in models.retired.drain(..) {
                    let _ = window.drop_image(old);
                }
                let live = models.all_live();
                drop(media);
                match next {
                    Some(due) if live => app.arm_models(due, window, cx),
                    Some(_) => crate::pane::notify(&app.panes.timeline, cx),
                    None => {}
                }
            })
            .ok();
        };
        match due.checked_sub(std::time::Duration::from_millis(8)) {
            None => window.on_next_frame(step),
            Some(wait) => {
                cx.spawn_in(window, async move |_, cx| {
                    cx.background_executor().timer(wait).await;
                    cx.update(|window, _| window.on_next_frame(step)).ok();
                })
                .detach();
            }
        }
    }

    fn on_voice_handler(&self, cx: &mut Context<Self>) -> crate::voice::OnAct {
        let app = cx.entity().downgrade();
        Rc::new(move |act, window, cx| {
            app.update(cx, |app, cx| app.on_voice(act, window, cx)).ok();
        })
    }

    fn fixture_lock(&mut self, lock: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut store = self.store.borrow_mut();
        let now = store.now_ms() / 1000;
        let me = store.my_npub.clone();
        if lock == "blocked" {
            let Some(frank) = store.profiles.iter().find(|(_, p)| p.name == "frank").map(|(n, _)| n.clone()) else { return };
            if let Some(p) = store.profiles.edit().get_mut(&frank) {
                p.is_blocked = true;
            }
            drop(store);
            self.open_chat(frank.into(), window, cx);
            return;
        }
        for c in store.communities.edit().iter_mut() {
            match lock {
                "dissolved" => c.dissolved = true,
                "perms" => c.channels.iter_mut().for_each(|ch| ch.my_permissions = Some("0".into())),
                "writer" => c.channels.iter_mut().for_each(|ch| (ch.restricted, ch.can_post) = (true, false)),
                _ => {}
            }
        }
        if lock == "timeout" {
            let ids: Vec<String> = store.communities.iter().map(|c| c.community_id.clone()).collect();
            for id in ids {
                store.timeouts.entry(id).or_default().insert(me.clone(), data::Timeout { from: now - 600, until: now + 3 * 3600 });
            }
        }
    }

    /// The chat list, or the open Community's channels.
    fn side_pane(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let el = self.side_pane_inner(cx);
        // Custom emoji in the list's previews load here, and repaint this pane as they land.
        crate::media::pump(&self.media, self.panes.side.downgrade(), self.live, cx);
        el
    }

    fn side_pane_inner(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let store = self.store.clone();
        let store = store.borrow();
        let on_community = self.on_community_act(cx);
        let no_messages = self.viktor.is_some();
        match self
            .community
            .as_ref()
            .and_then(|v| Some((v, store.community(&v.id)?)))
        {
            Some((view, com)) => crate::community::sidebar(
                &store,
                view,
                com,
                self.open.as_deref(),
                self.raid
                    .get(&com.community_id)
                    .is_some_and(|r| r.0 || r.1 > 0),
                self.community_caps(&com.community_id).contains("manage_channels"),
                &on_community,
                (&self.voice, &self.on_voice_handler(cx), &self.anchors),
                list_w(),
                false,
                false,
            )
            .into_any_element(),
            None => chat_list(
                self,
                &self.store,
                &store,
                self.open.clone().or_else(|| self.profile.as_ref().and_then(|p| p.back.clone())),
                (self.requests_tab, self.tab_slid, no_messages),
                cx,
            )
            .into_any_element(),
        }
    }

    /// Settings as a pane of its own; `width` for the wide layout, None for slim.
    pub(super) fn settings_cached(&mut self, width: Option<f32>, cx: &mut Context<Self>) -> AnyElement {
        crate::pane::cached(
            &self.panes.settings,
            gpui::StyleRefinement::default().size_full(),
            move |app, _, cx| {
                let Some(settings) = app.settings.as_ref() else { return div().into_any_element() };
                let me = cx.entity().downgrade();
                let on: crate::settings::OnAct = Rc::new(move |act, window, cx| {
                    me.update(cx, |app, cx| app.on_settings(act, window, cx)).ok();
                });
                match width {
                    Some(width) => crate::settings::view(settings, width, &on, cx).into_any_element(),
                    None => crate::settings::slim_view(settings, &on, cx).into_any_element(),
                }
            },
            cx,
        )
    }

    /// What floats over the timeline and moves with its scroll, as a pane of its own: a scroll
    /// redraws it and the timeline, not the chat around them.
    fn overlay_cached(&self, id: SharedString, listed: bool, bare: bool, cx: &mut Context<Self>) -> AnyElement {
        crate::pane::cached(
            &self.panes.overlay,
            gpui::StyleRefinement::default().absolute().inset_0(),
            move |app, window, cx| {
                let store = app.store.clone();
                let store = store.borrow();
                let bar = (listed && bare).then(|| crate::scrollbar::render(&app.bar, window, app.bar_on(cx)));
                let back = (app.return_shown && listed && bare).then(|| {
                    let me = cx.entity().downgrade();
                    crate::scrollbar::return_button(
                        app.unread_below,
                        Rc::new(move |_, cx| {
                            me.update(cx, |app, cx| {
                                app.unread_below = 0;
                                app.to_tail();
                                cx.notify();
                            })
                            .ok();
                        }),
                    )
                });
                let pill = app
                    .unread_jump
                    .as_ref()
                    .filter(|j| j.chat == id && listed && app.row_of(&j.anchor).is_none())
                    .map(|j| unread_jump_pill(j, cx));
                div()
                    .size_full()
                    .relative()
                    .children(bar)
                    .children(back)
                    .children(pill)
                    .children(typing_strip(&store, &id, app.typing_fade, window))
                    .into_any_element()
            },
            cx,
        )
    }

    pub(super) fn chat_cached(&mut self, id: SharedString, cx: &mut Context<Self>) -> AnyElement {
        self.chat_cached_as(id, false, cx)
    }

    /// The chat pane, `sliding` while it moves in.
    pub(super) fn chat_cached_as(&mut self, id: SharedString, sliding: bool, cx: &mut Context<Self>) -> AnyElement {
        let style = gpui::StyleRefinement::default().flex_1().min_w_0().h_full();
        let build = move |app: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            app.locate_go_pills(cx);
            let store = app.store.clone();
            let store = store.borrow();
            let on_community = app.on_community_act(cx);
            div()
                .size_full()
                .flex()
                .child(app.chat_pane(&store, id.clone(), &on_community, window, cx))
                .into_any_element()
        };
        if sliding {
            crate::pane::sliding(&self.panes.chat, style, build, cx)
        } else {
            crate::pane::cached(&self.panes.chat, style, build, cx)
        }
    }

    fn members_pane(&mut self, id: &str, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let store = self.store.clone();
        let store = store.borrow();
        let on_community = self.on_community_act(cx);
        match self.community.as_ref().and_then(|v| Some((v, store.community(&v.id)?))) {
            Some((view, com)) => {
                crate::community::members_panel(&store, &self.store, id, view, com, &on_community, &self.anchors, f32::from(window.viewport_size().height), cx).into_any_element()
            }
            None => div().into_any_element(),
        }
    }

    /// The rail, as its own pane: a hover there redraws only the rail.
    fn rail_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let store = self.store.clone();
        let store = store.borrow();
        let rail_mode = self.rail_mode(window);
        let on_community = self.on_community_act(cx);
        rail(
            &store,
            &self.store,
            window.keyed_replays(),
            &self.rail_open,
            self.open.as_ref(),
            self.community.as_ref().map(|v| v.id.as_str()),
            &store.communities.iter().filter_map(|c| Some((c.community_id.clone(), self.voice.badge(&store, &c.community_id)?))).collect(),
            rail_mode,
            &on_community,
            {
                let app = cx.entity().downgrade();
                move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut gpui::App| {
                    app.update(cx, |app, cx| {
                        app.toggle_start(window, cx);
                    })
                    .ok();
                }
            },
            cx.listener(|app, _: &gpui::ClickEvent, _, cx| {
                app.rail_pref = !app.rail_pref;
                backend::device::set("ws_rail_collapsed", app.rail_pref.to_string());
                cx.notify();
            }),
            (!self.start_menu_on()).then(|| {
                let app = cx.entity().downgrade();
                let me = store.my_npub.clone();
                Navbar {
                    active: if self.settings.is_some() {
                        "settings"
                    } else if self.nexus.is_some() {
                        "miniapps"
                    } else if self.profile.as_ref().is_some_and(|p| p.npub == me) {
                        "profile"
                    } else if self.open.as_deref() == Some(me.as_str()) {
                        "bookmarks"
                    } else {
                        "chat"
                    },
                    chat_badge: store
                        .chats
                        .iter()
                        .filter(|c| store.listed(c) && store.unread_count(c) > 0 && !store.is_request(c))
                        .count(),
                    update_dot: false,
                    on: Rc::new(move |id, window, cx| {
                        app.update(cx, |app, cx| app.nav_to(id, window, cx)).ok();
                    }),
                }
            }),
        ).into_any_element()
    }

    fn on_community_act(&self, cx: &mut Context<Self>) -> crate::community::OnAct {
        let app = cx.entity().downgrade();
        Rc::new(move |act, window, cx| {
            app.update(cx, |app, cx| app.on_community(act, window, cx)).ok();
        })
    }

    /// The open chat's message list, drawn as a pane of its own so typing in the composer
    /// leaves it as it was.
    fn timeline_list(
        &self,
        store: &Store,
        id: SharedString,
        staged_voice: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        crate::select::next_pass();
        let rows_store = self.store.clone();
        let rows_id = id.clone();
        let rows = self.rows.clone();
        let msg_index = self.msg_index.clone();
        let revealed = self.revealed.clone();
        let translations = self.translations.clone();
        let clock = self.started.elapsed().as_secs_f32();
        let app = cx.entity().downgrade();
        let app_media = app.clone();
        let on_act: timeline::OnAct = Rc::new(move |msg_id, act, window, cx| {
            let msg_id = msg_id.to_string();
            app.update(cx, |app, cx| app.on_act(msg_id, act, window, cx))
                .ok();
        });
        let hovered = self.hovered.clone();
        let swiped = self.reply_swipe.as_ref().and_then(|s| Some((s.id.clone(), s.frame(window)?)));
        // The head of the hovered message's streak: its avatar moves for any row of the streak.
        let hover_head = hovered.as_ref().and_then(|h| {
            let at = *self.msg_index.get(h)?;
            let r = self.rows.iter().position(|r| matches!(r, Row::Message { index, .. } if *index == at))?;
            self.rows[..=r].iter().rev().find_map(|r| match r {
                Row::Message { index, first: true, .. } => Some(*index),
                _ => None,
            })
        });
        let picker = self.picker.clone();
        let replying = match &self.mode {
            Mode::Reply { id, .. } => Some(id.clone()),
            _ => None,
        };
        let fail_reasons = self.fail_reasons.clone();
        let delete_meta = self.delete_meta.clone();
        let media = self.media.clone();
        let live = self.live;
        let invites = Rc::new(self.invite_previews.clone());
        let polls = Rc::new((self.poll_picks.clone(), self.poll_voting.clone()));
        let rules: Option<Rc<crate::mentions::Rules>> = store
            .community_of(&id)
            .map(|c| match store.mention_rules.get(&c.community_id) {
                Some(r) => Rc::new(r.clone()),
                // Fixtures answer as the mock does: anyone may ping everyone.
                None => Rc::new(crate::mentions::Rules { anyone: !self.live, ..Default::default() }),
            });
        // A row that is never painted gives up after 4 s.
        let jumped = self
            .jumped
            .clone()
            .filter(|(_, asked, shown)| match shown.get() {
                Some(t) => t.elapsed().as_secs_f32() < 1.5,
                None => asked.elapsed().as_secs_f32() < 4.,
            });
        let arrived = self.arrived.clone().filter(|(_, t)| t.elapsed().as_secs_f32() < 0.75);
        let cmd_names = self.command_names();
        // `.history-edge.alone`: a chat with nothing yet has its beginning mid-view.
        let anchors = self.anchors.clone();
        // 3px border, 12px padding and the 56px gutter on the left; 12px and the body's 12px on the right.
        let vw = f32::from(window.viewport_size().width);
        // Width-sized media drawn at a stale width would jump a frame later; slim's timeline is the window's width.
        let layout = (self.is_slim, self.community.as_ref().map(|v| v.panel));
        let measured = f32::from(self.timeline.viewport_bounds().size.width);
        let timeline_w = if self.is_slim {
            vw
        } else if measured > 0. {
            self.timeline_w.borrow_mut().insert(layout, measured);
            measured
        } else {
            self.timeline_w.borrow().get(&layout).copied().unwrap_or(measured)
        };
        let content_w = (timeline_w - 95.).max(0.);
        // Slim's header floats 60px over a list padded 75px; a voice stage takes that place in flow.
        let top_pad = {
            let top = if self.is_slim && !staged_voice { 15. } else { 12. };
            if store.chat(&id).is_some_and(|chat| store.is_request(chat)) { top + 56. } else { top }
        };
        let app = cx.entity().downgrade();
        let scroller = self.timeline.clone();
        let cursor = (self.timeline_ring && self.timeline_focus.is_focused(window)).then(|| self.cursor_message(store, &id)).flatten();
        let row_rows = rows.clone();
        let (rows_media, rows_jumped) = (media.clone(), jumped.clone());
        // Builds row `i`'s context and hands it on; false when the row is gone.
        let rows_view: Rc<dyn Fn(usize, f32, &mut dyn FnMut(&timeline::Ctx, &Row, bool)) -> bool> =
            Rc::new(move |i, scale, f| {
                let rows = &row_rows;
                let rows_store = rows_store.borrow();
                let (Some(chat), Some(row)) = (rows_store.chat(&rows_id), rows.get(i)) else {
                    return false;
                };
                if matches!(row, Row::Message { index, .. } if *index >= chat.messages.len()) {
                    return false;
                }
                let revealed = revealed.borrow();
                let translations = translations.borrow();
                let fail_reasons = fail_reasons.borrow();
                let delete_meta = delete_meta.borrow();
                let ctx = timeline::Ctx {
                    by_id: &msg_index,
                    anchors: &anchors,
                    rules: rules.as_deref(),
                    store: &rows_store,
                    chat,
                    revealed: &revealed,
                    clock,
                    on_act: on_act.clone(),
                    hovered: hovered.as_deref(),
                    hover_head,
                    replying: replying.as_deref(),
                    picker: picker.as_deref(),
                    fail_reasons: &fail_reasons,
                    delete_meta: &delete_meta,
                    media: &rows_media,
                    scale,
                    held: rows_store.is_request(chat),
                    invites: &invites,
                    jumped: rows_jumped
                        .as_ref()
                        .map(|(id, _, shown)| (id.as_str(), shown.get().map_or(0., |t| t.elapsed().as_secs_f32()))),
                    commands: cmd_names.as_deref(),
                    content_w,
                    vw,
                    cursor: cursor.as_deref(),
                    swiped: swiped.as_ref().map(|(id, s)| (id.as_str(), *s)),
                    poll_picks: &polls.0,
                    poll_voting: &polls.1,
                    translations: &translations,
                };
                // A divider's 10px margins stand in for the row's own above it.
                let after_message = i > 0 && matches!(rows[i - 1], Row::Message { .. });
                f(&ctx, row, after_message);
                true
            });
        // Starts what the rows just built asked for: decodes, fetches, probes.
        let drain: Rc<dyn Fn(&mut gpui::App)> = Rc::new(move |cx| {
            crate::media::pump(&media, app_media.clone(), live, cx);
            let packs = std::mem::take(&mut media.borrow_mut().packs.queue);
            if !packs.is_empty() {
                let app = app_media.clone();
                cx.defer(move |cx| {
                    app.update(cx, |app, cx| app.fetch_packs(packs, cx)).ok();
                });
            }
            let embeds = std::mem::take(&mut media.borrow_mut().embeds.queue);
            if !embeds.is_empty() {
                let app = app_media.clone();
                cx.defer(move |cx| {
                    app.update(cx, |app, cx| app.fetch_embeds(embeds, cx)).ok();
                });
            }
            let metas = std::mem::take(&mut media.borrow_mut().meta_queue);
            if live {
                for (chat, msg) in metas {
                    let _ = backend::run(backend::unfurl::fetch_msg_metadata(chat, msg));
                }
            }
            let clips = std::mem::take(&mut media.borrow_mut().videos.queue);
            if !clips.is_empty() {
                let app = app_media.clone();
                cx.defer(move |cx| {
                    app.update(cx, |app, cx| app.video_work(clips, cx)).ok();
                });
            }
            let videos = std::mem::take(&mut media.borrow_mut().embed_video_queue);
            if !videos.is_empty() {
                let app = app_media.clone();
                cx.defer(move |cx| {
                    app.update(cx, |app, cx| {
                        for v in videos {
                            app.fetch_embed_video(v, cx);
                        }
                    })
                    .ok();
                });
            }
            let previews = std::mem::take(&mut media.borrow_mut().embed_preview_queue);
            if !previews.is_empty() && live {
                let app = app_media.clone();
                cx.defer(move |cx| {
                    app.update(cx, |app, cx| {
                        for v in previews {
                            app.fetch_embed_preview(v, cx);
                        }
                    })
                    .ok();
                });
            }
            let links = std::mem::take(&mut media.borrow_mut().xdc_url_queue);
            if !links.is_empty() && live {
                let app = app_media.clone();
                cx.defer(move |cx| {
                    app.update(cx, |app, cx| app.probe_xdc_urls(links, cx)).ok();
                });
            }
            let cards = std::mem::take(&mut media.borrow_mut().xdc_card_queue);
            if !cards.is_empty() && live {
                let app = app_media.clone();
                cx.defer(move |cx| {
                    app.update(cx, |app, cx| app.read_cards(cards, cx)).ok();
                });
            }
            let packages = std::mem::take(&mut media.borrow_mut().xdc_queue);
            if !packages.is_empty() && live {
                let app = app_media.clone();
                cx.defer(move |cx| {
                    app.update(cx, |app, cx| app.read_packages(packages, cx)).ok();
                });
            }
            let probes = std::mem::take(&mut media.borrow_mut().audio.queue);
            if !probes.is_empty() {
                let app = app_media.clone();
                cx.defer(move |cx| {
                    app.update(cx, |app, cx| app.audio_work(probes, cx)).ok();
                });
            }
            for (msg, att) in std::mem::take(&mut media.borrow_mut().size_queue) {
                let _ = backend::run(backend::attachments::probe_size(msg, att));
            }
            let autos = std::mem::take(&mut media.borrow_mut().auto_queue);
            if !autos.is_empty() {
                let app = app_media.clone();
                cx.defer(move |cx| {
                    app.update(cx, |app, cx| {
                        for (msg, att) in autos {
                            app.start_download(msg, att, true, cx);
                        }
                    })
                    .ok();
                });
            }
        });
        // The width a row is measured at: the list's, once it has laid out.
        let row_w = self.timeline.viewport_bounds().size.width;
        let list = list(self.timeline.clone(), move |i, window, cx| {
            let mut jumped_here = false;
            let mut arrived_row = None;
            let mut ident = None;
            let found = rows_view(i, window.scale_factor(), &mut |ctx, row, after_message| {
                let chat = ctx.chat;
                if ctx.jumped.is_some_and(|(id, _)| {
                    chat.messages
                        .get(match row {
                            Row::Message { index, .. } => *index,
                            _ => usize::MAX,
                        })
                        .is_some_and(|m| m.id == id)
                }) {
                    if let Some((_, _, shown)) = &jumped
                        && shown.get().is_none()
                    {
                        shown.set(Some(web_time::Instant::now()));
                    }
                    jumped_here = true;
                }
                arrived_row = match (&arrived, row) {
                    (Some((id, _)), Row::Message { index, .. }) => Some(chat.messages.get(*index).is_some_and(|m| &m.id == id)),
                    _ => Some(false),
                };
                use std::hash::{Hash, Hasher};
                let mut h = std::collections::hash_map::DefaultHasher::new();
                let mut key = 0;
                match row {
                    Row::Message { index, first, run, shown } => {
                        let id = chat.messages.get(*index).map(|m| m.id.as_str());
                        id.hash(&mut h);
                        (first, run, shown).hash(&mut h);
                        id.map(|id| ctx.translations.rev(id)).hash(&mut h);
                        if let Some(m) = chat.messages.get(*index) {
                            for a in &m.attachments {
                                ctx.translations.rev(&crate::translation::voice_key(&a.id)).hash(&mut h);
                            }
                        }
                        // Hover redraws only the rows it shows on: the one under the pointer and its streak's head.
                        key = (id.is_some() && ctx.hovered == id) as u64 | ((ctx.hover_head == Some(*index)) as u64) << 1;
                    }
                    Row::System { index, count } => (1u8, index, count).hash(&mut h),
                    _ => (2u8, i).hash(&mut h),
                }
                after_message.hash(&mut h);
                ident = Some((h.finish(), key));
            });
            if !found {
                return div().into_any_element();
            }
            if jumped_here {
                window.request_animation_frame();
            }
            let id = ident.map(|(ident, _)| gpui::ElementId::NamedInteger("tl-row".into(), ident));
            // Under `GPUI_NO_REPLAY` rows draw as plain elements, so an A/B shows layout too.
            let el = match ident.filter(|_| row_w > px(0.) && !gpui::no_replay()) {
                // A row redraws when the timeline's data changes; a scroll only moves its last drawing.
                Some((_, key)) => {
                    let (view, drain) = (rows_view.clone(), drain.clone());
                    gpui::keyed_measured(id.unwrap_or_else(|| "tl-row".into()), key, row_w, move |window, cx| {
                        let mut el = None;
                        view(i, window.scale_factor(), &mut |ctx, row, after_message| el = Some(timeline_row(ctx, row, after_message)));
                        drain(cx);
                        el.unwrap_or_else(|| div().into_any_element())
                    })
                    .into_any_element()
                }
                None => {
                    let mut el = None;
                    rows_view(i, window.scale_factor(), &mut |ctx, row, after_message| el = Some(timeline_row(ctx, row, after_message)));
                    let el = el.unwrap_or_else(|| div().into_any_element());
                    // Under the id a keyed row has, so its state (hover above all) carries across.
                    match id {
                        Some(id) => div().id(id).child(el).into_any_element(),
                        None => el,
                    }
                }
            };
            // `SlideIn`: over 0.75 s from 100px left, growing from its bottom-left corner.
            let el = match (&arrived, arrived_row) {
                (Some((_, at)), Some(true)) => {
                    window.request_animation_frame();
                    let t = kit::bezier(0.46, 0.03, 0.52, 0.96)((at.elapsed().as_secs_f32() / 0.75).min(1.));
                    let grown = gpui::zoom(el).origin(0., 1.).scale(t).opacity(t);
                    div().w_full().relative().left(px(-100. * (1. - t))).child(grown).into_any_element()
                }
                _ => el,
            };
            // `.chat-rows > *:last-child`: clear of the typing strip.
            let el = if i + 1 == rows.len() {
                div().pb(px(33.)).child(el).into_any_element()
            } else {
                el
            };
            // The list's top padding scrolls with it, so rows pass under the header's fade.
            let el = if i == 0 { div().pt(px(top_pad)).child(el).into_any_element() } else { el };
            drain(cx);
            el
        })
        .size_full();
        div()
            .id("timeline")
            .role(gpui::Role::List)
            .aria_label(t::chat_timeline())
            .track_focus(&self.timeline_focus)
            .key_context("Timeline") // i18n-exempt: key context
            .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, window, cx| this.timeline_key(e, window, cx)))
            .size_full()
            .relative()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseDownEvent, window, cx| {
                    let ring = std::mem::take(&mut this.timeline_ring);
                    if crate::select::press(e.position, e.click_count, window) == Some(true) || ring {
                        crate::pane::notify(&this.panes.timeline, cx);
                    }
                }),
            )
            .child(list)
            .child(
                gpui::canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        let (app, scroller) = (app.clone(), scroller.clone());
                        // While a selection is dragged the pointer may leave the list: it still
                        // follows, and scrolls the list when held past an edge.
                        window.on_mouse_event(move |e: &gpui::MouseMoveEvent, phase, window, cx| {
                            if !phase.bubble() || !crate::select::dragging() {
                                return;
                            }
                            if e.pressed_button != Some(MouseButton::Left) {
                                crate::select::release();
                                return;
                            }
                            let edge = px(24.);
                            if e.position.y < bounds.top() + edge {
                                scroller.scroll_by(e.position.y - bounds.top() - edge);
                            } else if e.position.y > bounds.bottom() - edge {
                                scroller.scroll_by(e.position.y - bounds.bottom() + edge);
                            }
                            if crate::select::drag(e.position, window) {
                                app.update(cx, |this, cx| crate::pane::notify(&this.panes.timeline, cx)).ok();
                            }
                        });
                        window.on_mouse_event(|e: &gpui::MouseUpEvent, phase, _, _| {
                            if phase.bubble() && e.button == MouseButton::Left {
                                crate::select::release();
                            }
                        });
                    },
                )
                .absolute()
                .inset_0(),
            )
            .into_any_element()
    }

    /// `onWindowResumed` and the scroll's own catch-up: the open chat, in front and at its newest,
    /// reads what arrived while the user was away or scrolled up.
    fn catch_up_read(&mut self, window: &Window, cx: &mut Context<Self>) {
        let pinned = self.gap.is_none() && self.timeline.is_following_tail();
        backend::notify::set_pinned(pinned);
        if !(self.live && pinned && window.is_window_active()) {
            return;
        }
        let Some(id) = self.open.clone() else { return };
        let store = self.store.borrow();
        let unread = store.chat(&id).filter(|c| c.unread_from.is_empty()).map_or(0, crate::data::unread_count);
        let newest = store.chat(&id).and_then(|c| c.messages.last()).map(|m| m.id.clone());
        let theirs = store.chat(&id).and_then(|c| crate::data::newest_theirs(&c.messages));
        drop(store);
        if unread == 0 || newest.is_none() || self.read_sent == newest {
            return;
        }
        self.read_sent = newest;
        let rx = backend::run(messaging::mark_as_read(id.to_string(), theirs));
        cx.spawn(async move |this, cx| {
            let _ = rx.await;
            this.update(cx, |this, cx| this.refresh_unread(cx)).ok();
        })
        .detach();
    }

    fn timeline_cached(&self, id: SharedString, staged_voice: bool, cx: &mut Context<Self>) -> AnyElement {
        crate::pane::cached(
            &self.panes.timeline,
            gpui::StyleRefinement::default().size_full(),
            move |app, window, cx| {
                // A scroll back to the newest redraws this pane alone.
                app.catch_up_read(window, cx);
                {
                    let mut media = app.media.borrow_mut();
                    if !media.models.front
                        && let Some(due) = media.models.tick()
                    {
                        if media.models.all_live() {
                            app.arm_models(due, window, cx);
                        } else {
                            crate::model3d::stage::ask(window, cx, due);
                        }
                    }
                    if media.any_streams() {
                        app.arm_streams(std::time::Duration::ZERO, window, cx);
                    }
                    for old in media.stream_retired.drain(..) {
                        let _ = window.drop_image(old);
                    }
                    if app.clips_in_timeline(&media) {
                        if let Some(due) = media.videos.tick() {
                            app.clip_wake(due, window, cx);
                        }
                        for old in std::mem::take(&mut media.videos.retired) {
                            let _ = window.drop_image(old.clone());
                            media.videos.recycle(old);
                        }
                    }
                }
                let store = app.store.clone();
                let store = store.borrow();
                app.timeline_list(&store, id.clone(), staged_voice, window, cx)
            },
            cx,
        )
    }

    /// The composer's text grows only while the messages above keep a strip: on a short window
    /// (a voice stage open, say) it scrolls inside instead of pushing its buttons off the pane.
    fn fit_composer(&self, cx: &mut Context<Self>) {
        const COMPOSER_MAX: f32 = 126.;
        const MSGS_MIN: f32 = 40.;
        let (Some(pane), Some(msgs), Some(comp)) = (self.chat_box.get(), self.msgs_box.get(), self.composer_box.get()) else { return };
        let Some(field) = self.input.read(cx).laid_out_height() else { return };
        let (pane_bottom, msgs_top) = (f32::from(pane.bottom()), f32::from(msgs.top()));
        // Between the messages and the composer (a reply bar), and the composer less its text.
        let between = (f32::from(comp.top()) - f32::from(msgs.bottom())).max(0.);
        let fixed = (f32::from(comp.size.height) - f32::from(field)).max(0.);
        let room = pane_bottom - msgs_top - MSGS_MIN - between - fixed;
        let max = room.clamp(24., COMPOSER_MAX);
        self.input.update(cx, |t, cx| {
            if t.set_max_height(px(max)) {
                cx.notify();
            }
        });
    }

    fn chat_pane(
        &self,
        store: &Store,
        id: SharedString,
        on_community: &crate::community::OnAct,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let channel = store.community_of(&id).and_then(|com| com.channel(&id));
        let lock = store.send_lock(&id);
        let staged_voice = channel.is_some_and(|ch| ch.is_voice());
        let stage = channel.filter(|ch| ch.is_voice()).and_then(|ch| {
            let com = store.community_of(&id)?;
            // The glows follow each voice every frame while any is lit, and rest at silence.
            // Fixtures: VECTOR_GLOW_UNFOCUSED lets a test window measure them behind another app.
            let shown = window.is_window_active() || cfg!(feature = "devctl") && std::env::var_os("VECTOR_GLOW_UNFOCUSED").is_some();
            if self.voice.tick_glow(&ch.channel_id, &store.my_npub, self.live) && shown && !gpui::animations_asleep() {
                self.arm_glows(window, cx);
            }
            // Joiners pop in and leavers fade with the stage's own frames.
            if self.voice.any_leaving() || self.voice.any_entering() {
                window.request_animation_frame();
            }
            Some(crate::voice::stage(
                &self.voice,
                store,
                &self.voice_seen,
                f32::from(window.viewport_size().height),
                &com.community_id,
                &ch.channel_id,
                &store.my_npub,
                self.is_slim,
                &self.on_voice_handler(cx),
                &self.anchors,
            ))
        });
        let panel = self.community.as_ref().is_some_and(|v| v.panel);
        let look = self.wallpaper_look();
        let keyed = look.is_some() || crate::theme::chat_backdrop().is_some();
        let paper = self.wallpaper.image(look.as_ref().map(|(k, _)| k));
        let shade = look.map_or(0., |(_, dim)| 1. - f32::from(dim) / 100.);
        let slim_com = channel.and_then(|_| store.community_of(&id)).filter(|_| self.is_slim);
        let header = if let (Some(ch), Some(com)) = (channel, slim_com) {
            crate::community::slim_header(store, com, ch, self.chat_menu_btn.clone(), on_community).into_any_element()
        } else if let Some(ch) = channel {
            let pins = self.pins.button(&id).map(|_| self.pins_on(cx));
            crate::community::header(ch, panel, self.chat_menu_btn.clone(), pins, on_community).into_any_element()
        } else {
            self.dm_header(store, &id, paper.is_some(), cx).into_any_element()
        };
        let on_wp: crate::wallpaper::OnAct = {
            let app = cx.entity().downgrade();
            Rc::new(move |act, _, cx| {
                app.update(cx, |app, cx| match act {
                    crate::wallpaper::Act::Cancel => app.cancel_wallpaper(cx),
                    crate::wallpaper::Act::Save => app.save_wallpaper(cx),
                    crate::wallpaper::Act::Slide(blur, v) => app.wallpaper_slider(blur, v, cx),
                })
                .ok();
            })
        };
        let staged = self.wallpaper.preview.as_ref().filter(|p| p.chat == id.as_ref());
        let edit_bar = self.wallpaper.edit_alpha().filter(|_| staged.is_some() || self.wallpaper.preview.is_none()).map(|a| {
            crate::wallpaper::edit_bar(&self.wallpaper.label, self.wallpaper.busy, a, &on_wp)
        });
        let staged_tray = self.staged_tray(window, cx);
        let preview_bar = staged.map(|p| crate::wallpaper::preview_bar(p.blur, p.dim, self.wallpaper.dragging.clone(), &on_wp));
        let chat_box = self.chat_box.clone();
        let app_box = cx.entity().downgrade();
        let (margins, layout) = (self.chat_margins.clone(), self.chat_layout());
        let clock = self.started.elapsed().as_secs_f32();
        let app = cx.entity().downgrade();
        let on_act: timeline::OnAct = Rc::new(move |msg_id, act, window, cx| {
            let msg_id = msg_id.to_string();
            app.update(cx, |app, cx| app.on_act(msg_id, act, window, cx))
                .ok();
        });
        // `.history-edge.alone`: a chat with nothing yet has its beginning mid-view.
        let alone = match self.rows.as_slice() {
            [Row::Edge(edge)] => store.chat(&id).map(|chat| history_edge(store, chat, &on_act, *edge)),
            _ => None,
        };
        // 3px border, 12px padding and the 56px gutter on the left; 12px and the body's 12px on the right.
        // Slim's header floats 60px over a list padded 75px; a voice stage takes that place in flow.
        let top_pad = {
            let top = if self.is_slim && !staged_voice { 15. } else { 12. };
            if store.chat(&id).is_some_and(|chat| store.is_request(chat)) { top + 56. } else { top }
        };
        let messages = self.timeline_cached(id.clone(), staged_voice, cx);
        self.fit_composer(cx);

        let drawer_open = self.pins.open && self.pins.button(&id).is_some();
        let drawer = self
            .fades
            .pins
            .track(drawer_open.then_some(&id), window)
            .filter(|(chat, _)| *chat == id && self.pins.button(&id).is_some())
            .map(|(_, shown)| {
                let pane_h = self.chat_box.get().map_or(800., |b| f32::from(b.size.height));
                // `max(200px, 40vh)`, the window being the pane plus its chrome.
                let max_h = ((pane_h + 32.) * 0.4).max(200.);
                crate::pins::drawer(&self.pins, store, &self.revealed.borrow(), clock, max_h, shown, &self.pins_on(cx))
            });
        let overlay = self.overlay_cached(id.clone(), alone.is_none(), drawer.is_none(), cx);
        let request = store
            .chat(&id)
            .is_some_and(|chat| store.is_request(chat))
            .then(|| request_bar(id.to_string(), store.pictures_held(&id), self.vw < 380., cx));
        div()
            .flex_1()
            .h_full()
            .min_w_0()
            .relative()
            .overflow_hidden()
            .flex()
            .flex_col()
            .bg(c(CHAT_BG))
            .child(
                gpui::canvas(
                    move |b, window, _| {
                        // The wallpaper and the theme's picture were placed by the bounds before this layout.
                        if keyed && chat_box.get() != Some(b) {
                            let app = app_box.clone();
                            window.on_next_frame(move |_, cx| {
                                app.update(cx, |_, cx| cx.notify()).ok();
                            });
                        }
                        chat_box.set(Some(b));
                        let vp = window.viewport_size();
                        margins.borrow_mut().insert(layout, (f32::from(vp.width - b.size.width), f32::from(vp.height - b.size.height)));
                    },
                    |_, _, _, _| {},
                )
                    .absolute()
                    .size_full(),
            )
            // Cover, as baked: a bake for the old size holds its framing while the new one runs.
            .children(paper.clone().map(|image| {
                div()
                    .absolute()
                    .inset_0()
                    .overflow_hidden()
                    .child(crate::pic::img(gpui::ImageSource::Render(image)).size_full().object_fit(gpui::ObjectFit::Cover))
                    .when(shade > 0., |d| d.child(div().absolute().inset_0().bg(gpui::black().opacity(shade))))
            }))
            .child(div().relative().flex_shrink_0().child(header).children(edit_bar))
            // The chat's own ground under the stage, and the header's hairline below it.
            .children(stage.map(|s| {
                div()
                    .flex_shrink_0()
                    .when(paper.is_none(), |d| d.bg(c(MESSAGES_BG)))
                    .border_b_1()
                    .border_color(white_a(0.06))
                    .child(s)
            }))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child({
                        let record = self.msgs_box.clone();
                        gpui::canvas(move |b, _, _| record.set(Some(b)), |_, _, _, _| {}).absolute().size_full()
                    })
                    .when(paper.is_none(), |d| d.bg(c(MESSAGES_BG)).children(crate::theme::chat_backdrop().map(|b| theme_backdrop(b, None))))
                    .when(alone.is_some(), |d| d.pt(px(top_pad)))
                    .map(|d| match alone {
                        // Auto margins centre it until it no longer fits, then it scrolls from its top.
                        Some(edge) => d.child(div().id("chat-start").size_full().flex().flex_col().overflow_y_scroll().child(div().my_auto().child(edge))),
                        None => d.child(messages),
                    })
                    // `.fadeout-bottom-msgs`: rows dim into the composer over its last 8px, where
                    // its 40px of CSS run from 80%: the clear 32px above are left out, so nothing
                    // is drawn (dithered) over the rows there.
                    .child(
                        div()
                            .absolute()
                            .bottom_0()
                            .left_0()
                            .right_0()
                            .h(px(8.))
                            .bg(gpui::linear_gradient(
                                180.,
                                gpui::linear_color_stop(ca(3, 3, 3, 0.), 0.),
                                gpui::linear_color_stop(ca(3, 3, 3, 0.5), 1.),
                            )),
                    )
                    // `.fadeout-top-msgs`: rows dim under the header.
                    .when(!drawer_open, |d| {
                        d.child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .right_0()
                                // The first 8px of its 40px of CSS, to 20%: past them it is clear.
                                .h(px(8.))
                                .bg(gpui::linear_gradient(
                                    180.,
                                    gpui::linear_color_stop(ca(3, 3, 3, 0.5), 0.),
                                    gpui::linear_color_stop(ca(3, 3, 3, 0.), 1.),
                                )),
                        )
                    })
                    // After the list: painted over its media and toolbars, and hit first.
                    .child(overlay)
                    .children(request)
                    .children(drawer),
            )
            .children(preview_bar)
            .child(composer(
                self.input.clone(),
                &self.mode,
                staged_tray,
                self.composer_picker(window),
                self.attach.map(|o| {
                    let polls = self.open.as_deref().is_some_and(|ch| self.store.borrow().community_of(ch).is_some());
                    (o, self.miniapps_view(cx), polls)
                }),
                {
                    let (was, at) = self.attach_turn.get();
                    let at = if was != self.attach.is_some() { Some(web_time::Instant::now()) } else { at };
                    self.attach_turn.set((self.attach.is_some(), at));
                    at
                },
                self.command_popup(cx).or_else(|| self.time_popup(cx)).or_else(|| self.mention
                    .as_ref()
                    .map(|p| {
                        let app = cx.entity().downgrade();
                        crate::mentions::view(
                            p,
                            Rc::new(move |i, w, cx| {
                                app.update(cx, |app, cx| app.pick_mention(i, w, cx)).ok();
                            }),
                        )
                    })
                    .or_else(|| {
                        self.shortcode.as_ref().map(|p| {
                            let app = cx.entity().downgrade();
                            crate::shortcodes::view(
                                p,
                                &mut self.media.borrow_mut(),
                                Rc::new(move |i, w, cx| {
                                    app.update(cx, |app, cx| app.pick_shortcode(i, w, cx)).ok();
                                }),
                            )
                        })
                    }))
                    // `.mention-selector.visible` and its kin: up from 8px below as it fades in.
                    .map(|p| kit::rise("composer-popup-in", p, 250, (0., 8., 1.), kit::bezier(0.4, 0., 0.2, 1.)))
                    .or_else(|| self.time_chip_view(cx)),
                self.composer_box.clone(),
                (
                    self.send_shown || matches!(self.mode, Mode::Edit { .. }) || self.cmd_form.is_some(),
                    self.send_flipped,
                ),
                (self.self_destruct, self.send_btn.clone()),
                &self.rec,
                {
                    let app = cx.entity().downgrade();
                    Rc::new(move |ui, w: &mut Window, cx: &mut gpui::App| {
                        app.update(cx, |app, cx| app.rec_ui(ui, w, cx)).ok();
                    })
                },
                self.command_form_view(cx),
                lock.map(SharedString::from),
                cx,
            ))
    }
}

/// `.request-bar`: under the header of a DM from someone new, Block or Accept.
fn request_bar(npub: String, pictures: bool, tiny: bool, cx: &mut Context<VectorApp>) -> impl IntoElement {
    let button = |id: &'static str, label: SharedString| {
        div()
            .id(id)
            .flex_shrink_0()
            .h(px(34.))
            .px(px(12.))
            .flex()
            .items_center()
            .rounded(px(9.))
            .border_1()
            .cursor_pointer()
            .text_size(px(14.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(label)
    };
    let (block, accept) = (npub.clone(), npub);
    div()
        .id("request-bar")
        .occlude()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(56.))
        .flex()
        .items_center()
        .gap(px(8.))
        .pl(px(12.))
        .pr(px(10.))
        .bg(c(0x0d0d0d))
        .border_b_1()
        .border_color(white_a(0.12))
        .when(!tiny, |d| {
            d.child(
                svg()
                    .path("ui/request-shield.svg")
                    .size(px(22.))
                    .flex_shrink_0()
                    .text_color(c(ACCENT)),
            )
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(1.))
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .line_height(px(17.))
                        .text_color(c(0xffffff))
                        .child(t::request_title()),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(13.))
                        .line_height(px(16.))
                        .text_color(white_a(0.7))
                        .child(if pictures { t::request_load_pictures() } else { t::request_load() }),
                ),
        )
        .child(
            button("request-block", t::request_block())
                .border_color(c(timeline::DANGER).opacity(0.6))
                .text_color(c(timeline::DANGER))
                .on_click(
                    cx.listener(move |app, _, _, cx| app.confirm_block_request(block.clone(), cx)),
                ),
        )
        .child(
            button("request-accept", t::request_accept())
                .bg(c(PRIMARY))
                .border_color(gpui::transparent_black())
                .text_color(c(0x000000))
                .on_click(cx.listener(move |app, _, _, cx| app.accept_request(accept.clone(), cx))),
        )
}

/// `.history-edge`: the chat's face over its beginning, or older history on its way.
fn history_edge(store: &Store, chat: &SerializableChat, on: &timeline::OnAct, edge: data::Edge) -> AnyElement {
    let line = |d: gpui::Div| {
        d.flex()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .pt(px(18.))
            .pb(px(10.))
            .text_size(px(13.))
            .text_color(white_a(0.5))
    };
    match edge {
        data::Edge::Loading => line(div())
            .child(div().size(px(14.)).child(crate::attachments::spinner(14., 2., 0.8, 0.25, ca(255, 255, 255, 0.15), c(PRIMARY))))
            .child(t::history_loading())
            .into_any_element(),
        data::Edge::Retry => {
            let on = on.clone();
            line(div())
                .child(t::history_failed())
                .child(
                    div()
                        .id("history-retry")
                        .px(px(12.))
                        .py(px(4.))
                        .rounded_full()
                        .border_1()
                        .border_color(white_a(0.15))
                        .hover(|d| d.border_color(white_a(0.3)))
                        .text_size(px(12.))
                        .text_color(c(0xffffff))
                        .cursor_pointer()
                        .on_click(move |_, w, cx| on("", timeline::Act::RetryHistory, w, cx))
                        .child(t::history_retry()),
                )
                .into_any_element()
        }
        data::Edge::Start => {
            let alone = chat.messages.is_empty();
            let (art, title, note) = match store.community_of(&chat.id) {
                Some(com) => {
                    let name = com.channel(&chat.id).map_or("general", |ch| ch.name.as_str()); // i18n-exempt: the default channel's name
                    (
                        crate::community::logo(store, &com.community_id, 64., 32.).into_any_element(),
                        t::chat_start_channel_title(name).to_string(),
                        if store.history_limited.contains(&chat.id) {
                            t::chat_start_limited()
                        } else if alone {
                            t::chat_start_channel_alone()
                        } else {
                            t::chat_start_channel()
                        },
                    )
                }
                None if chat.id == store.my_npub => (
                    crate::ui::avatar(store, &chat.id, 64.),
                    t::chat_notes().to_string(),
                    t::chat_start_notes(),
                ),
                None => (
                    crate::ui::avatar(store, &chat.id, 64.),
                    store.name(&chat.id),
                    t::chat_start_dm(),
                ),
            };
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .items_center()
                .font_family(RUBIK)
                .line_height(px(24.))
                .pt(px(32.))
                .px(px(24.))
                .pb(px(20.))
                .gap(px(6.))
                .text_color(white_a(0.6))
                .child(div().motion_live().mb(px(8.)).child(art))
                .child(
                    div()
                        .max_w_full()
                        .text_center()
                        .text_size(px(16.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(white_a(0.9))
                        .child(title),
                )
                .child(div().max_w(px(280.)).text_center().text_size(px(13.)).child(note))
                .into_any_element()
        }
    }
}

/// `.unread-jump-pill`: the accent pill at the top of the chat, "N+ new messages", a spinner line
/// while it pages back.
fn unread_jump_pill(j: &UnreadJump, cx: &mut Context<VectorApp>) -> AnyElement {
    let label = match (&j.status, j.paused) {
        (Some(s), _) => s.clone(),
        (None, true) => t::unread_jump_lots().to_string(),
        (None, false) => t::unread_jump_count(j.count.min(99)).to_string(),
    };
    let busy = j.status.is_some();
    let app = cx.entity().downgrade();
    let pill = div()
        .absolute()
        .top(px(12.))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .child(
            div()
                .id("unread-jump-pill")
                .block_mouse_except_scroll()
                .px(px(15.))
                .py(px(7.))
                .rounded_full()
                .bg(c(PRIMARY))
                .text_color(c(0x0c0c0c))
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .shadow(vec![gpui::BoxShadow {
                    color: ca(0, 0, 0, 0.5),
                    offset: gpui::point(px(0.), px(6.)),
                    blur_radius: px(18.),
                    spread_radius: px(0.),
                    inset: false,
                }])
                .when(!busy, |d| d.cursor_pointer())
                .on_click(move |_, _, cx| {
                    if !busy {
                        app.update(cx, |app, cx| app.jump_to_unread(cx)).ok();
                    }
                })
                .flex()
                .items_center()
                .when(busy, |d| {
                    d.child(
                        div()
                            .size(px(11.))
                            .mr(px(7.))
                            .flex_shrink_0()
                            .child(crate::attachments::spinner(11., 2., 0.7, 0.25, ca(12, 12, 12, 0.3), c(0x0c0c0c))),
                    )
                })
                .child(label),
        )
        .into_any_element();
    kit::rise("unread-jump-in", pill, 200, (0., -8., 1.), kit::bezier(0.25, 0.1, 0.25, 1.))
}

/// A short chat sits at the top, as the Tauri list does; a long one opens at its end and
/// follows new messages while scrolled there.
fn timeline_state(count: usize, app: gpui::WeakEntity<VectorApp>) -> ListState {
    let state = ListState::new(count, ListAlignment::Top, px(600.));
    state.set_follow_mode(gpui::FollowMode::Tail);
    // Near the top, the next page of history.
    state.set_scroll_handler(move |ev, _, cx| {
        if ev.visible_range.start < 4 && ev.count > 0 {
            let app = app.clone();
            cx.defer(move |cx| {
                app.update(cx, |app, cx| app.load_older(cx)).ok();
            });
        }
        let (app, rows) = (app.clone(), ev.visible_range.clone());
        cx.defer(move |cx| {
            app.update(cx, |app, cx| {
                // The reader's scroll holds the transcripts where they put them.
                app.media.borrow_mut().audio.hold_chat_transcripts();
                app.translate_auto_scan(Some(rows), cx)
            })
            .ok();
        });
    });
    state
}

fn timeline_row(ctx: &timeline::Ctx, row: &Row, after_message: bool) -> AnyElement {
    match row {
        Row::Edge(edge) => div().w_full().flex().justify_center().child(history_edge(ctx.store, ctx.chat, &ctx.on_act, *edge)).into_any_element(),
        Row::Date { label, time } => divider(
            div()
                .flex()
                .text_size(px(12.))
                .text_color(c(TEXT))
                .child(crate::kit::run_text(
                    &t::day_divider(label.as_str(), time.as_str()),
                    gpui::HighlightStyle { font_weight: Some(FontWeight::BOLD), ..Default::default() },
                )),
            white_a(0.1),
            0.7,
        ),
        Row::Unread => divider(
            // letter-spacing: 0.08em, which GPUI text has no property for.
            crate::kit::gapped(&t::chat_unread_divider().to_uppercase(), 0.88)
                .font_weight(FontWeight::BOLD)
                .text_size(px(11.))
                .text_color(c(ACCENT)),
            crate::theme::ta(crate::theme::ACCENT, 0.6),
            1.,
        ),
        Row::Notice(text) => div()
            .pb(px(20.))
            .child(divider(div().text_size(px(12.)).text_color(c(TEXT)).child(text.clone()), white_a(0.1), 0.7))
            .into_any_element(),
        Row::System { index, count } => system_row(ctx, *index, *count),
        Row::Message { index, first, run, shown } => {
            let gap = if !after_message {
                0.
            } else if *first {
                14.
            } else {
                1.
            };
            match ctx.chat.messages[*index].xdc_info.as_deref() {
                Some(info) => xdc_info_row(ctx, *index, info),
                None => timeline::message_row(ctx, *index, *first, *run, *shown, gap),
            }
        }
    }
}

/// `SystemEvent.svelte`: the actor's avatar and name, then what they did.
fn system_row(ctx: &timeline::Ctx, index: usize, count: u32) -> AnyElement {
    let Some(line) = ctx.store.system.get(&ctx.chat.id).and_then(|l| l.get(index)) else {
        return div().into_any_element();
    };
    let name = ctx.store.chat_name(&line.npub, &ctx.chat.id);
    // Which invite link brought them, for those who manage invites.
    let via = line.via.as_ref().filter(|_| {
        line.kind == 1
            && ctx.store.community_of(&ctx.chat.id).is_some_and(|c| ctx.store.invite_sight.get(&c.community_id) == Some(&true))
    });
    let text = data::system_text(line.kind, &name, via.map(|(label, _)| label.as_str()), count);
    let tip = via.map(|(_, by)| t::system_via_tip(ctx.store.chat_name(by, &ctx.chat.id)));
    let open = {
        let (act, id, npub) = (ctx.on_act.clone(), line.id.clone(), line.npub.clone());
        move |_: &gpui::ClickEvent, w: &mut Window, cx: &mut gpui::App| {
            cx.stop_propagation();
            act(&id, timeline::Act::Text(crate::inline::Target::Mention(npub.clone().into())), w, cx)
        }
    };
    let key = SharedString::from(format!("sys:{}", line.id));
    let menu = {
        let (act, id, npub, key) = (ctx.on_act.clone(), line.id.clone(), line.npub.clone(), key.clone());
        move |e: &gpui::MouseDownEvent, w: &mut Window, cx: &mut gpui::App| {
            cx.stop_propagation();
            act(&id, timeline::Act::AuthorMenu(npub.clone(), key.clone(), e.position), w, cx)
        }
    };
    let group = SharedString::from(format!("sys-{}", line.id));
    let label = div()
        .id(SharedString::from(format!("system-event-{}", line.id)))
        .group(group.clone())
        .flex()
        .items_center()
        .text_size(px(12.))
        .text_color(c(TEXT))
        .cursor_pointer()
        .on_click(open)
        .on_mouse_down(gpui::MouseButton::Right, menu)
        .child(
            div()
                .relative()
                .mr(px(5.))
                .child(crate::ui::avatar(ctx.store, &line.npub, 16.))
                .child(crate::kit::anchor(ctx.anchors, key)),
        )
        .child(div().flex().items_center().keep_ltr().children(crate::kit::visual(crate::kit::runs(&text)).into_iter().enumerate().map(|(i, (run, strong))| {
            let run = run.replace(' ', "\u{a0}");
            if strong {
                div().font_weight(FontWeight::SEMIBOLD).group_hover(group.clone(), |d| d.underline()).child(run).into_any_element()
            } else if let Some(tip) = tip.clone() {
                div().id(SharedString::from(format!("system-via-{}-{i}", line.id))).tip(tip).child(run).into_any_element()
            } else {
                div().child(run).into_any_element()
            }
        })));
    divider(label, white_a(0.1), 0.7)
}

/// A Mini App's info line, centred like a system line; tapping it opens the app at its `href`.
fn xdc_info_row(ctx: &timeline::Ctx, index: usize, info: &vector_core::xdc_state::InfoLine) -> AnyElement {
    let m = &ctx.chat.messages[index];
    let open = {
        let (act, app, href) = (ctx.on_act.clone(), info.app.clone(), info.href.clone());
        move |_: &gpui::ClickEvent, w: &mut Window, cx: &mut gpui::App| {
            cx.stop_propagation();
            act(&app, timeline::Act::OpenApp(app.clone(), href.clone()), w, cx)
        }
    };
    let author = if m.mine { String::new() } else { m.npub.clone().unwrap_or_default() };
    let label = div()
        .id(SharedString::from(format!("xdc-info-{}", m.id)))
        .flex()
        .items_center()
        .max_w(px(480.))
        .text_size(px(12.))
        .text_color(c(TEXT))
        .cursor_pointer()
        .on_click(open)
        .when(!author.is_empty(), |d| d.child(div().mr(px(5.)).child(crate::ui::avatar(ctx.store, &author, 16.))))
        .child(div().truncate().child(m.content.clone()));
    divider(label, white_a(0.1), 0.7)
}

/// `.msg-inline-timestamp`: a centred label with a hairline either side.
fn divider(label: impl IntoElement, line: gpui::Hsla, opacity: f32) -> AnyElement {
    let rule = move || div().flex_1().h(px(1.)).bg(line);
    div()
        .px(px(10.))
        .py(px(10.))
        .child(
            div()
                .h(px(24.))
                .flex()
                .items_center()
                .gap(px(12.))
                .font_family(RUBIK)
                .opacity(opacity)
                .child(rule())
                .child(label)
                .child(rule()),
        )
        .into_any_element()
}

/// `#chat-box.input-box`: the gradient frame around the composer, with the reply bar
/// tucked behind its top while replying, and edit's cancel in place of attach.
fn composer(
    input: Entity<TextInput>,
    mode: &Mode,
    tray: Option<(AnyElement, bool)>,
    picker: Option<(AnyElement, bool, bool)>,
    attach: Option<(web_time::Instant, Option<AnyElement>, bool)>,
    attach_turned: Option<web_time::Instant>,
    popup: Option<AnyElement>,
    measure: Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    send: (bool, Option<web_time::Instant>),
    (timer, send_probe): (Option<u64>, Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>),
    rec: &crate::recorder::Recorder,
    on_rec: crate::recorder::On,
    command: Option<(AnyElement, AnyElement)>,
    lock: Option<SharedString>,
    cx: &mut Context<VectorApp>,
) -> impl IntoElement {
    use crate::recorder::State as R;
    let (strip, form) = command.map_or((None, None), |(s, f)| (Some(s), Some(f)));
    let commanding = form.is_some();
    let locked = lock.is_some();
    let busy = !locked && matches!(rec.state, R::Recording | R::Locked | R::Preview | R::Cancelled);
    let back = rec.back_fade();
    let previewing = rec.state == R::Preview;
    let hides_mic = matches!(rec.state, R::Recording | R::Locked | R::Preview);
    let icon = |path: &'static str| {
        div()
            .w(px(38.))
            .h(px(45.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(svg().path(path).size(px(23.)).text_color(c(ICON_MUTED)))
    };
    let cancel = |id: &'static str, size: f32, cx: &mut Context<VectorApp>| {
        div()
            .id(id)
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_center()
            .on_click(cx.listener(|app, _, _, cx| {
                cx.stop_propagation();
                app.cancel_mode(cx)
            }))
            .child(
                svg()
                    .path("icons/cancel.svg")
                    .size(px(size))
                    .text_color(c(timeline::DANGER)),
            )
    };
    let replying = matches!(mode, Mode::Reply { .. });
    let editing = matches!(mode, Mode::Edit { .. });
    let opened = crate::kit::ease("reply-bar".into(), if replying { 1. } else { 0. }, 0.22, crate::kit::bezier(0.33, 1., 0.68, 1.));
    let trayed = crate::kit::ease("staged-tray".into(), if tray.as_ref().is_some_and(|t| t.1) && !editing { 1. } else { 0. }, 0.22, crate::kit::bezier(0.33, 1., 0.68, 1.));
    let tray_h = crate::staged::TRAY * trayed;
    let shown = crate::kit::ease("reply-bar-fade".into(), if replying { 1. } else { 0. }, 0.18, crate::kit::css_ease());
    thread_local! {
        // The bar keeps its last reply while it folds away.
        static LAST_REPLY: std::cell::RefCell<Option<Mode>> = const { std::cell::RefCell::new(None) };
    }
    let held = if replying {
        LAST_REPLY.with_borrow_mut(|l| if l.as_ref() != Some(mode) { *l = Some(mode.clone()) });
        None
    } else if opened > 0. {
        LAST_REPLY.with_borrow(Clone::clone)
    } else {
        LAST_REPLY.take();
        None
    };
    let bar = if replying { Some(mode) } else { held.as_ref() };
    // A tap off the frame drops the keyboard, as a page blurs its field; its own buttons keep it.
    let blur_out = cfg!(target_os = "android") && picker.is_none() && attach.is_none() && popup.is_none();
    let typing = input.clone();
    let mut boxed = div()
        .children(crate::kit::many_stops(crate::theme::Grad::Input))
        .child(
            gpui::canvas(move |b, _, _| measure.set(Some(b)), |_, _, _, _| {})
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
        )
        .relative()
        .when(blur_out, |d| {
            d.on_mouse_down_out(move |_, window, cx| {
                if typing.read(cx).focus_handle(cx).is_focused(window) {
                    window.blur(cx);
                }
            })
        })
        .flex_shrink_0()
        .px(px(8.))
        .pt(px(5. + 34. * opened + tray_h + if commanding { 34. } else { 0. }))
        .pb(px(5.))
        .bg(linear_gradient(
            90.,
            linear_color_stop(c(INPUT_FROM), 0.),
            linear_color_stop(c(ACCENT_DEEP), 1.),
        ));
    if let Some(Mode::Reply { id, name, snippet, tags }) = bar {
        let look = crate::inline::Look::new(INTER, 13., 18., white_a(0.45));
        let mut atoms = crate::preview::reply_atoms(snippet, &look);
        if !tags.is_empty() {
            let media = crate::media::shared();
            let custom = |code: &str, pt: f32| {
                let (_, url) = tags.iter().find(|(c, _)| c == code)?;
                Some(media.borrow_mut().custom_text(url, pt))
            };
            atoms = crate::preview::with_customs(atoms, &custom);
        }
        boxed = boxed.child(
            div()
                .absolute()
                .top(px(5.))
                .left(px(8.))
                .right(px(8.))
                .h(px(12. + 34. * opened))
                .overflow_hidden()
                .pl(px(12.))
                .pr(px(44.))
                .pb(px(12.))
                .rounded_t(px(10.))
                .bg(c(0x0b1510))
                .flex()
                .items_center()
                .gap(px(8.))
                .id("reply-bar")
                .cursor_pointer()
                .on_click({
                    let id = id.clone();
                    cx.listener(move |app, _, _, cx| app.jump_to_message(id.clone(), cx))
                })
                .child(
                    div()
                        .w(px(3.))
                        .h(px(16.))
                        .rounded(px(2.))
                        .bg(c(ACCENT))
                        .flex_shrink_0()
                        .opacity(shown),
                )
                .child(
                    div()
                        .opacity(shown)
                        .flex()
                        .flex_shrink_0()
                        .max_w(gpui::relative(0.5))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(px(13.5))
                        .text_color(white_a(0.85))
                        .child(crate::kit::run_text(
                            &t::composer_replying_to(kit::escape(&name)),
                            gpui::HighlightStyle { font_weight: Some(FontWeight::SEMIBOLD), color: Some(c(ACCENT)), ..Default::default() },
                        )),
                )
                .child(
                    div()
                        .opacity(shown)
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .child(crate::inline::inline(atoms, look).single_line()),
                )
                .child(
                    div()
                        .absolute()
                        .right(px(10.5))
                        .top(px(5.))
                        .size(px(24.))
                        .p(px(3.))
                        .opacity(shown)
                        .child(cancel("reply-cancel", 18., cx)),
                ),
        );
    }
    if let Some((tray, _)) = tray.filter(|_| trayed > 0.) {
        // Under a reply bar it continues the bar; alone it is the tab.
        let corner = 10. * (1. - opened);
        boxed = boxed.child(
            div()
                .absolute()
                .top(px(5. + 34. * opened))
                .left(px(8.))
                .right(px(8.))
                .h(px(12. + tray_h))
                .overflow_hidden()
                .rounded_tl(px(corner))
                .rounded_tr(px(corner))
                .bg(c(0x0b1510))
                .child(div().h(px(crate::staged::TRAY)).child(tray)),
        );
    }
    if let Some(strip) = strip {
        boxed = boxed.child(
            div()
                .absolute()
                .top(px(5. + 34. * opened + tray_h))
                .left(px(8.))
                .right(px(8.))
                .h(px(46.))
                .pl(px(12.))
                .pr(px(44.))
                .pb(px(12.))
                .rounded_t(px(10.))
                .bg(c(0x0b1510))
                .flex()
                .items_center()
                .child(strip),
        );
    }
    if let Some(popup) = popup {
        boxed = boxed.child(
            gpui::deferred(
                div()
                    .absolute()
                    .bottom_full()
                    .left_0()
                    .right_0()
                    .mb(px(6.))
                    .child(popup),
            )
            .with_priority(2),
        );
    }
    boxed
        .child(
            // The buttons keep to the last line as the text grows upward.
            div()
                .relative()
                .min_h(px(45.))
                .rounded(px(10.))
                .bg(c(APP_BG))
                .flex()
                .when(busy, |d| d.items_center())
                .when(!busy, |d| d.items_end())
                .when(busy, |d| {
                    d.child(if previewing {
                        crate::recorder::preview(rec, on_rec.clone())
                    } else {
                        crate::recorder::strip(rec)
                    })
                })
                .when(!busy && !commanding && !locked, |d| d.child(div().flex_none().opacity(back).child(if editing {
                    cancel("edit-cancel", 23., cx)
                        .w(px(38.))
                        .h(px(45.))
                        .into_any_element()
                } else {
                    attach_button(attach.is_some(), attach_turned, cx).into_any_element()
                })))
                .when_some(form, |d, form| d.child(div().flex_1().min_w_0().child(form)))
                .when_some(lock, |d, lock| d.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .py(px(12.))
                        .pl(px(15.))
                        .pr(px(10.))
                        .font_family(RUBIK)
                        .text_size(px(15.))
                        .line_height(px(21.))
                        .text_color(white_a(0.38))
                        .child(lock),
                ))
                .when(!commanding && !locked, |d| d.child({
                    let field = input.clone();
                    div()
                        .id("composer-field")
                        .flex_1()
                        .min_w_0()
                        .self_stretch()
                        .flex()
                        .flex_col()
                        .justify_end()
                        .py(px(12.))
                        .pr(px(10.))
                        .opacity(back)
                        .when(busy, |d| d.absolute().invisible().size_0())
                        .on_mouse_down(MouseButton::Left, move |e, window, cx| {
                            // Ahead of any focusable ancestor's own focus on press.
                            if field.update(cx, |f, cx| f.press_beside(e, window, cx)) {
                                window.prevent_default();
                            }
                        })
                        .child(input)
                }))
                .when(!busy && !commanding && !locked, |d| d.child(
                    icon(if picker.as_ref().is_some_and(|p| p.1) {
                        "icons/wink-face.svg"
                    } else {
                        "icons/smile-face.svg"
                    })
                    .id("composer-emoji")
                    .opacity(back)
                    .aria_label(t::composer_emoji())
                    .cursor_pointer()
                    .on_click(
                        cx.listener(|app, _, window, cx| app.toggle_picker(None, window, cx)),
                    ),
                ))
                .when(!locked && (!hides_mic || previewing) && (send.0 || previewing || backend::mic_available()), |d| {
                    d.child(send_or_mic(
                        (send.0 || previewing, send.1),
                        rec.state == R::Pending,
                        previewing,
                        rec.dictating,
                        send_probe,
                        on_rec.clone(),
                        cx,
                    ))
                })
                // `.self-destruct-badge`: the chat's timer, on Send's top-right corner.
                .when(timer.is_some() && send.0 && !busy && !locked, |d| {
                    d.child(
                        svg()
                            .path("ui/self-destruct.svg")
                            .absolute()
                            .bottom(px(27.))
                            .right(px(6.))
                            .size(px(11.))
                            .text_color(c(ACCENT)),
                    )
                })
                .children(crate::recorder::dot(rec, on_rec.clone()))
                .when(matches!(rec.state, R::Pending | R::Recording), |d| {
                    d.child(crate::recorder::tracker(on_rec.clone()))
                }),
        )
        .children(crate::recorder::overlays(rec))
        .when_some(attach.filter(|_| !editing && !locked), |d, (opened, mini, polls)| {
            d.child(attachment_panel(opened, mini, polls, cx))
        })
        // `.emoji-picker`: 10px above the composer, 16px from the right edge.
        // Under 700px it centres on the window instead.
        .when_some(picker, |d, (p, _, centre)| {
            d.child(
                gpui::deferred(
                    div()
                        .absolute()
                        .bottom(gpui::relative(1.))
                        .map(|d| if centre { d.left_0().right_0().flex().justify_center() } else { d.right(px(16.)) })
                        .pb(px(10.))
                        .child(p),
                )
                .with_priority(3),
            )
        })
}

/// `#chat-input-voice` / `#chat-input-send`: Send for a draft, the mic otherwise, swapped with a
/// spin (`swapOut` 0.15s, then `swapIn` 0.2s) from when typing last flipped it.
fn send_or_mic(
    (send, flipped): (bool, Option<web_time::Instant>),
    pending: bool,
    voice_send: bool,
    dictating: bool,
    probe: Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    on_rec: crate::recorder::On,
    cx: &mut Context<VectorApp>,
) -> impl IntoElement {
    let face = |send: bool| {
        if send {
            svg()
                .path("icons/send.svg")
                .size(px(20.))
                .text_color(c(PRIMARY))
        } else {
            svg()
                .path("icons/mic-on.svg")
                .size(px(23.))
                .text_color(c(ICON_MUTED))
                .group_hover("chat-input-send", |s| s.text_color(c(0xffffff)))
        }
    };
    let at = flipped.map_or(1., |t| t.elapsed().as_secs_f32());
    let icon: AnyElement = if at >= 0.35 {
        face(send).into_any_element()
    } else {
        keep_turning(cx);
        let ease = |p: f32| 1. - (1. - p).powi(2);
        let (p, out) = if at < 0.15 {
            (ease(at / 0.15), true)
        } else {
            (ease((at - 0.15) / 0.2), false)
        };
        let (scale, turn, alpha) = if out {
            (1. - 0.5 * p, -p, 1. - p)
        } else {
            (0.5 + 0.5 * p, 1. - p, p)
        };
        face(if out { !send } else { send })
            .opacity(alpha)
            .with_transformation(
                gpui::Transformation::rotate(gpui::radians(turn * std::f32::consts::FRAC_PI_2))
                    .with_scaling(gpui::size(scale, scale)),
            )
            .into_any_element()
    };
    div()
        .id("chat-input-send")
        .aria_label(t::composer_send())
        .group("chat-input-send")
        .w(px(38.))
        .h(px(45.))
        .mr(px(3.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .when(voice_send, |d| {
            d.on_mouse_down(gpui::MouseButton::Left, |_, w, _| w.prevent_default())
                .on_click(cx.listener(|app, _, _, cx| {
                    if !app.rec.dictating {
                        app.send_voice(cx)
                    }
                }))
        })
        .when(voice_send && dictating, |d| d.opacity(0.35).cursor_default())
        .when(send && !voice_send, |d| {
            d.on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|app, _, w, cx| {
                    w.prevent_default();
                    app.send_press(cx)
                }),
            )
            .on_mouse_up(gpui::MouseButton::Left, cx.listener(|app, _, _, _| app.send_held = None))
            .on_mouse_down(
                gpui::MouseButton::Right,
                cx.listener(|app, _, _, cx| app.open_send_timer(cx)),
            )
            .on_click(cx.listener(|app, _, window, cx| {
                if std::mem::take(&mut app.send_long) {
                    return;
                }
                if let Some(form) = app.cmd_form.clone() {
                    return form.update(cx, |f, cx| f.submit(window, cx));
                }
                app.input.update(cx, |i, cx| i.submit(window, cx))
            }))
        })
        .child(gpui::canvas(move |b, _, _| probe.set(Some(b)), |_, _, _, _| {}).absolute().size_full())
        .when(!send, move |d| {
            let touch = on_rec.clone();
            d.on_mouse_down(gpui::MouseButton::Left, move |e, w, cx| {
                w.prevent_default();
                on_rec(crate::recorder::Ui::Press(e.position), w, cx)
            })
            // A finger holds to record: the press lands at touch-down, not with the tap's lift.
            .child(crate::kit::touch_claim(crate::recorder::MIC_TOUCH, move |phase, at, w, cx| {
                crate::recorder::finger(&touch, phase, at, w, cx)
            }))
        })
        .child(div().when(pending, |d| d.opacity(0.)).child(icon))
}

/// Another frame of the chat pane while a composer button turns.
fn keep_turning(cx: &mut Context<VectorApp>) {
    let me = cx.entity().downgrade();
    cx.defer(move |cx| {
        me.update(cx, |app, cx| crate::pane::notify(&app.panes.chat, cx)).ok();
    });
}

/// `#chat-input-file`: the plus, turned to a cross while the panel is open.
fn attach_button(open: bool, turned: Option<web_time::Instant>, cx: &mut Context<VectorApp>) -> impl IntoElement {
    let t = turned.map_or(1., |at| (at.elapsed().as_secs_f32() / 0.4).min(1.));
    if t < 1. {
        keep_turning(cx);
    }
    // cubic-bezier(0.34, 1.56, 0.64, 1): an overshoot, eased back.
    let k = 1. - (1. - t).powi(3) + 0.35 * (std::f32::consts::PI * t).sin() * (1. - t);
    let turn = if open { k } else { 1. - k };
    div()
        .id("chat-input-file")
        .aria_label(t::composer_attach())
        .w(px(38.))
        .h(px(45.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_click(cx.listener(|app, _, _, cx| app.toggle_attach(cx)))
        .child(
            svg()
                .path("icons/plus.svg")
                .size(px(23.))
                .text_color(c(ICON_MUTED))
                .with_transformation(gpui::Transformation::rotate(gpui::radians(turn * std::f32::consts::FRAC_PI_4))),
        )
}

/// `.attachment-panel`: File, Folder, Commands and Mini Apps (and Poll in a Community),
/// risen from behind the composer.
fn attachment_panel(
    opened: web_time::Instant,
    mini: Option<AnyElement>,
    polls: bool,
    cx: &mut Context<VectorApp>,
) -> impl IntoElement {
    if let Some(view) = mini {
        return div()
            .absolute()
            .left(px(8.))
            .right(px(8.))
            .bottom(gpui::relative(1.))
            .pb(px(10.))
            .child(
                div()
                    .id("attachment-panel")
                    .occlude()
                    .p(px(16.))
                    .bg(c(0x0c0c0c))
                    .border_1()
                    .border_color(c(DIVIDER))
                    .rounded(px(12.))
                    .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_mouse_down_out(cx.listener(|app, _, _, cx| app.dismiss_attach(cx)))
                    .child(view),
            )
            .into_any_element();
    }
    const H: f32 = 107.;
    let t = (opened.elapsed().as_secs_f32() / 0.3).min(1.);
    // cubic-bezier(0.4, 0, 0.2, 1)
    let e = 1. - (1. - t).powi(3);
    let item = |i: usize, id: &'static str, icon: &'static str, size: f32, label: SharedString| {
        let it = ((opened.elapsed().as_secs_f32() - i as f32 * 0.08) / 0.3).clamp(0., 1.);
        div()
            .id(id)
            .relative()
            .left(px(-10. * (1. - it)))
            .opacity(it)
            .flex()
            .flex_col()
            .items_center()
            .gap(px(4.))
            .cursor_pointer()
            .group(id)
            .child(
                div()
                    .size(px(58.))
                    .rounded(px(12.))
                    .bg(white_a(0.1))
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .group_hover(id, |s| s.bg(white_a(0.18)).border_color(c(PRIMARY)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(svg().path(icon).size(px(size)).text_color(white_a(0.7))),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .line_height(px(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(white_a(0.7))
                    .whitespace_nowrap()
                    .child(label),
            )
    };
    if t < 1. || opened.elapsed().as_secs_f32() < 0.6 {
        kit::keep_moving();
    }
    div()
        .absolute()
        .left(px(8.))
        .right(px(8.))
        .bottom(gpui::relative(1.))
        .h(px(H + 10.))
        .overflow_hidden()
        .child(
            div()
                .id("attachment-panel")
                .occlude()
                .absolute()
                .left_0()
                .right_0()
                .top(px((H + 10.) * (1. - e)))
                .h(px(H))
                .opacity(e)
                .p(px(16.))
                .bg(c(0x0c0c0c))
                .border_1()
                .border_color(c(DIVIDER))
                .rounded(px(12.))
                .flex()
                .gap(px(12.))
                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_mouse_down_out(cx.listener(|app, _, _, cx| app.dismiss_attach(cx)))
                .child(
                    item(0, "attach-file", "icons/file.svg", 26., t::composer_attach_file())
                        .on_click(cx.listener(|app, _, window, cx| app.pick_file(window, cx))),
                )
                // Browsers hand over files, never a folder's path.
                .when(!cfg!(target_family = "wasm"), |d| {
                    d.child(
                        item(1, "attach-folder", "icons/folder.svg", 27., t::composer_attach_folder())
                            .on_click(cx.listener(|app, _, window, cx| app.pick_folder(window, cx))),
                    )
                })
                .child(
                    item(2, "attach-commands", "ui/slash.svg", 22.5, t::composer_attach_commands())
                        .on_click(cx.listener(|app, _, window, cx| app.open_commands(window, cx))),
                )
                .child(
                    item(3, "attach-miniapps", "icons/grid-outline.svg", 22., t::composer_attach_miniapps())
                        .on_click(cx.listener(|app, _, window, cx| app.show_miniapps(window, cx))),
                )
                .when(polls, |d| {
                    d.child(
                        item(4, "attach-poll", "ui/poll.svg", 22., t::composer_attach_poll())
                            .on_click(cx.listener(|app, _, window, cx| app.open_poll_compose(window, cx))),
                    )
                }),
        )
        .into_any_element()
}

impl VectorApp {
    /// A press outside the panel closes it; the + button's click that follows must not reopen it.
    fn dismiss_attach(&mut self, cx: &mut Context<Self>) {
        if self.attach.is_none() || self.popup.is_some() {
            return;
        }
        self.attach = None;
        self.mini = None;
        self.attach_dismissed = Some(web_time::Instant::now());
        cx.notify();
    }

    fn toggle_attach(&mut self, cx: &mut Context<Self>) {
        self.mini = None;
        if self.attach_dismissed.take().is_some_and(|t| t.elapsed().as_millis() < 600) {
            return;
        }
        self.attach = match self.attach {
            Some(_) => None,
            None => {
                if std::mem::take(&mut self.picker_open) && !self.picker_status {
                    self.picker_out = Some(web_time::Instant::now());
                }
                Some(web_time::Instant::now())
            }
        };
        cx.notify();
    }

    /// Pick a file for the open chat and preview it before it sends.
    fn pick_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.attach = None;
        cx.notify();
        #[cfg(target_family = "wasm")]
        {
            let picking = backend::webpick::files(true, "");
            let window = window.window_handle();
            cx.spawn(async move |this, cx| {
                let paths = picking.await;
                if paths.is_empty() {
                    return;
                }
                window
                    .update(cx, |_, window, cx| {
                        this.update(cx, |this, cx| this.open_paths_preview(paths, window, cx)).ok();
                    })
                    .ok();
            })
            .detach();
            return;
        }
        #[cfg(not(target_family = "wasm"))]
        {
            let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
                files: true,
                directories: false,
                multiple: true,
                filters: None,
                prompt: None,
            });
            let window = window.window_handle();
            cx.spawn(async move |this, cx| {
                let Ok(Ok(Some(paths))) = rx.await else {
                    return;
                };
                let paths = cx.background_executor().spawn(async move { crate::picked::adopt(paths) }).await;
                window
                    .update(cx, |_, window, cx| {
                        this.update(cx, |this, cx| this.open_paths_preview(paths, window, cx))
                            .ok();
                    })
                    .ok();
            })
            .detach();
        }
    }

    /// A pasted picture or long text is held in memory, so it previews and sends as any picked file does.
    fn on_paste(
        &mut self,
        pasted: &crate::composer::Pasted,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let path = match pasted {
            crate::composer::Pasted::Paths(p) => {
                return self.open_paths_preview(p.clone(), window, cx);
            }
            crate::composer::Pasted::Image { bytes, ext } => backend::pasted::hold(bytes.clone(), ext),
            crate::composer::Pasted::Held { bytes, name } => backend::pasted::hold_named(bytes.clone(), name),
            // An edit can't carry a file: its words stay words.
            crate::composer::Pasted::LongText(text) if matches!(self.mode, Mode::Edit { .. }) => {
                return self.input.update(cx, |i, cx| i.write(text, window, cx));
            }
            crate::composer::Pasted::LongText(text) => backend::pasted::hold_named(text.clone().into_bytes(), PASTED_TEXT),
        };
        self.open_file_preview(path, window, cx);
    }

    /// One file previews as itself; a folder, or several items, as one zip.
    fn pick_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.attach = None;
        cx.notify();
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            filters: None,
            prompt: None,
        });
        let window = window.window_handle();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let paths = cx.background_executor().spawn(async move { crate::picked::adopt(paths) }).await;
            window
                .update(cx, |_, window, cx| {
                    this.update(cx, |this, cx| this.open_paths_preview(paths, window, cx))
                        .ok();
                })
                .ok();
        })
        .detach();
    }

    fn open_paths_preview(
        &mut self,
        paths: Vec<std::path::PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let files = |p: &std::path::PathBuf| p.is_file() || backend::pasted::get(p).is_some();
        match paths.len() {
            0 => {}
            _ if paths.iter().all(files) => {
                for path in paths {
                    self.open_file_preview(path, window, cx);
                }
            }
            _ => self.open_preview(window, cx, move |chat, reply, window, cx| {
                crate::filepreview::FilePreview::zipped(paths, chat, reply, window, cx)
            }),
        }
    }

    fn open_file_preview(
        &mut self,
        path: std::path::PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.live {
            // `checkUploadBlocked`: a file no enabled media server would take is refused before
            // its preview, with each server's reason. Asking also warms the upload connection.
            let size = backend::pasted::len(&path).unwrap_or(0);
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("bin").to_ascii_lowercase();
            let rx = backend::run(async move {
                let mime = vector_core::crypto::mime_from_extension(&ext);
                let servers = vector_core::state::get_blossom_servers();
                let warm = servers.clone();
                vector_core::db::spawn_bound(async move {
                    vector_core::blossom::warm_upload_connection(warm, mime, true, size).await;
                });
                vector_core::blossom_capabilities::upload_verdict(&servers, mime, true, size)
            });
            cx.spawn_in(window, async move |this, cx| {
                // Fall open: the real upload's failover reports any real failure.
                let verdict = rx.await.ok();
                this.update_in(cx, |this, window, cx| match verdict {
                    Some(v) if !v.likely => {
                        // i18n-exempt: markup
                        let reasons: String = v.reasons.iter().map(|r| format!("<br>• {}", kit::escape(r))).collect();
                        this.notice(
                            &t::upload_no_server_title(),
                            t::upload_no_server_text(reasons, crate::media::format_bytes_with(size as f64, 1, false)).into(),
                            cx,
                        );
                    }
                    _ => this.stage_file(path, window, cx),
                })
                .ok();
            })
            .detach();
            return;
        }
        self.stage_file(path, window, cx);
    }

    fn has_staged(&self) -> bool {
        self.staged.iter().any(|s| s.live())
    }

    fn load_staged_thumb(&mut self, id: u64, file: std::path::PathBuf, ext: String, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let (thumb, blur, video, snippet) = cx
                .background_executor()
                .spawn(async move {
                    let (thumb, blur, video) = crate::staged::thumb(&file, &ext);
                    (thumb, blur, video, crate::staged::snippet(&file, &ext))
                })
                .await;
            this.update(cx, |this, cx| {
                if let Some(s) = this.staged.iter_mut().chain(this.drafts.values_mut().flat_map(|d| d.staged.iter_mut())).find(|s| s.id == id) {
                    s.thumb = thumb.map(Arc::new);
                    s.blur = blur.map(Arc::new);
                    s.video = video;
                    s.snippet = snippet;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// The composer's Send and Enter follow whether there's anything to send.
    fn staged_changed(&mut self, cx: &mut Context<Self>) {
        let any = self.has_staged();
        self.input.update(cx, |i, _| i.set_submit_empty(any));
        let send = any || !self.input.read(cx).text().trim().is_empty();
        if send != self.send_shown {
            self.send_shown = send;
            self.send_flipped = Some(web_time::Instant::now());
        }
        cx.notify();
    }

    /// A file joins the message being written, as a tile in the composer.
    fn stage_file(&mut self, path: std::path::PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let Some(chat) = self.open.clone() else {
            return;
        };
        let (publish, live, media) = (self.can_publish(), self.live, self.media.clone());
        let preview = cx.new(|cx| {
            let mut p = crate::filepreview::FilePreview::staged(path.clone(), chat.to_string(), cx).with_media(media);
            p.publish = publish;
            p.check_servers = live;
            p
        });
        self.staged_seq += 1;
        let id = self.staged_seq;
        cx.subscribe_in(&preview, window, move |this, preview, e: &crate::filepreview::Event, window, cx| {
            if let crate::filepreview::Event::Cropped = e {
                let p = preview.read(cx);
                let (path, ext) = (p.path().to_path_buf(), p.ext().to_string());
                return this.load_staged_thumb(id, path, ext, cx);
            }
            this.file_preview = None;
            window.focus(&this.input.focus_handle(cx), cx);
            match e {
                crate::filepreview::Event::Remove => this.unstage(id, cx),
                crate::filepreview::Event::Publish(path) => {
                    let path = path.clone();
                    this.unstage(id, cx);
                    this.open_publish(path, window, cx);
                }
                _ => cx.notify(),
            }
        })
        .detach();
        let ext = preview.read(cx).ext().to_string();
        self.load_staged_thumb(id, path.clone(), ext, cx);
        self.staged.push(crate::staged::Staged {
            id,
            preview,
            thumb: None,
            blur: None,
            video: false,
            icon: None,
            snippet: None,
            added: web_time::Instant::now(),
            leaving: None,
        });
        if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("xdc")) {
            let file = path.to_string_lossy().into_owned();
            let rx = backend::run(async move { crate::miniapp::info(file).await });
            cx.spawn(async move |this, cx| {
                let Ok(Ok(info)) = rx.await else { return };
                this.update(cx, |this, cx| {
                    if let Some(s) = this.staged.iter_mut().chain(this.drafts.values_mut().flat_map(|d| d.staged.iter_mut())).find(|s| s.id == id) {
                        s.icon = info.icon;
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
        self.attach = None;
        window.focus(&self.input.focus_handle(cx), cx);
        self.staged_changed(cx);
    }

    /// A tile leaves the composer; its slot folds away.
    fn unstage(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(s) = self.staged.iter_mut().find(|s| s.id == id && s.live()) else { return };
        s.leaving = Some(web_time::Instant::now());
        let path = s.preview.update(cx, |p, _| {
            p.discard();
            p.path().to_path_buf()
        });
        backend::archive::forget(&path);
        self.staged_changed(cx);
    }

    fn open_staged(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = self.staged.iter().find(|s| s.id == id && s.live()) else { return };
        let preview = s.preview.clone();
        preview.update(cx, |p, cx| p.open(window, cx));
        self.file_preview = Some(preview);
        cx.notify();
    }

    /// The composer's tray, while it holds or is folding away tiles.
    fn staged_tray(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<(AnyElement, bool)> {
        let models = self.tray_models.clone();
        let mut models = models.borrow_mut();
        let live: Vec<String> = self.staged.iter().map(|s| format!("staged:{}", s.id)).collect();
        models.keep_only(|att| live.iter().any(|l| l == att));
        for old in models.retired.drain(..) {
            let _ = window.drop_image(old);
        }
        if self.staged.is_empty() || matches!(self.mode, Mode::Edit { .. }) {
            return None;
        }
        let app = cx.entity().downgrade();
        let on: crate::staged::On = Rc::new(move |act, window, cx| {
            app.update(cx, |app, cx| match act {
                crate::staged::Act::Open(id) => app.open_staged(id, window, cx),
                crate::staged::Act::Remove(id) => app.unstage(id, cx),
            })
            .ok();
        });
        models.scale = window.scale_factor();
        models.active = window.is_window_active() && !gpui::animations_asleep();
        let tray = crate::staged::tray(&self.staged, &mut models, on, cx);
        if let Some(due) = models.tick() {
            crate::model3d::stage::ask(window, cx, due);
        }
        Some((tray, self.has_staged()))
    }

    /// Words and every staged file as one message. A video still encoding is waited for,
    /// as the single-file preview does.
    fn send_staged(&mut self, receiver: String, text: String, reply: String, cx: &mut Context<Self>) {
        self.send_staged_with(receiver, text, reply, None, cx)
    }

    /// As [`Self::send_staged`], with words too long for a message riding first as a file.
    fn send_staged_with(&mut self, receiver: String, text: String, reply: String, words: Option<backend::outbox::Outgoing>, cx: &mut Context<Self>) {
        let now = web_time::Instant::now();
        let mut files: Vec<_> = words.into_iter().map(|o| (o, None)).collect();
        for s in self.staged.iter_mut().filter(|s| s.live()) {
            s.leaving = Some(now);
            let p = s.preview.read(cx);
            files.push((p.outgoing(), p.compressed_for_send()));
        }
        self.staged_changed(cx);
        if !self.live {
            for (o, _) in &files {
                backend::archive::forget(&o.path);
            }
            return;
        }
        cx.spawn(async move |this, cx| {
            let mut out = Vec::with_capacity(files.len());
            for (mut o, wait) in files {
                if let Some(w) = wait {
                    o.precompressed = w.await;
                }
                out.push(o);
            }
            let paths: Vec<_> = out.iter().map(|o| o.path.clone()).collect();
            let done = backend::run(backend::outbox::send(receiver, text, reply, out)).await;
            for p in &paths {
                backend::archive::forget(p);
            }
            let err = match done {
                Ok(Ok(())) => return,
                Ok(Err(e)) => e,
                Err(e) => e.to_string(),
            };
            // i18n-exempt: core's English
            if err.contains("Upload cancelled") {
                return;
            }
            this.update(cx, |this, cx| this.upload_failed(&err, cx)).ok();
        })
        .detach();
    }

    fn open_preview(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        make: impl FnOnce(
            String,
            String,
            &mut Window,
            &mut Context<crate::filepreview::FilePreview>,
        ) -> crate::filepreview::FilePreview,
    ) {
        let Some(chat) = self.open.clone() else {
            return;
        };
        let reply = match &self.mode {
            Mode::Reply { id, .. } => id.clone(),
            _ => String::new(),
        };
        let publish = self.can_publish();
        let live = self.live;
        let preview = cx.new(|cx| {
            let mut p = make(chat.to_string(), reply, window, cx);
            p.publish = publish;
            p.check_servers = live;
            p
        });
        cx.subscribe_in(
            &preview,
            window,
            |this, _, e: &crate::filepreview::Event, window, cx| {
                if let crate::filepreview::Event::Cropped = e {
                    return;
                }
                this.file_preview = None;
                window.focus(&this.input.focus_handle(cx), cx);
                cx.notify();
                match e {
                    crate::filepreview::Event::Send(send) => this.send_file(send, cx),
                    crate::filepreview::Event::Close(path) => backend::archive::forget(path),
                    crate::filepreview::Event::Publish(path) => this.open_publish(path.clone(), window, cx),
                    crate::filepreview::Event::Failed(err) => {
                        this.notice(&t::upload_compression_failed(), err.clone(), cx)
                    }
                    crate::filepreview::Event::Done | crate::filepreview::Event::Remove | crate::filepreview::Event::Cropped => {}
                }
            },
        )
        .detach();
        self.file_preview = Some(preview);
        cx.notify();
    }

    fn send_file(&mut self, send: &crate::filepreview::Send, cx: &mut Context<Self>) {
        if matches!(self.mode, Mode::Reply { .. }) {
            self.mode = Mode::Normal;
        }
        if !self.live {
            backend::archive::forget(&send.path);
            return;
        }
        let crate::filepreview::Send {
            path,
            receiver,
            reply,
            name,
            compress,
            keep_metadata,
            compressed,
        } = send;
        let (path, receiver, reply, name, compress, keep_metadata) = (
            path.clone(),
            receiver.clone(),
            reply.clone(),
            name.clone(),
            *compress,
            *keep_metadata,
        );
        // The preview's own compression serves only the default strip-and-compress send.
        let wait = compressed.clone().filter(|_| compress && !keep_metadata);
        cx.spawn(async move |this, cx| {
            let precompressed = match wait {
                Some(w) => w.await,
                None => None,
            };
            let rx = backend::run(messaging::send_file(
                receiver,
                reply,
                path.clone(),
                name,
                compress,
                keep_metadata,
                precompressed,
            ));
            let done = rx.await;
            backend::archive::forget(&path);
            let err = match done {
                Ok(Ok(())) => return,
                Ok(Err(e)) => e,
                Err(e) => e.to_string(),
            };
            // i18n-exempt: core's English
            if err.contains("Upload cancelled") {
                return;
            }
            this.update(cx, |this, cx| this.upload_failed(&err, cx)).ok();
        })
        .detach();
    }
}

// ── profile ─────────────────────────────────────────────────────────────────────────────

impl VectorApp {
    /// A Community opens on the channel it was last left on, else its landing channel.
    fn open_community(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.open_community_to(id, None, window, cx);
    }

    /// The Community's whole view (channel list, members), landing on `to` when given.
    fn open_community_to(&mut self, id: String, to: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        cx.hold_next_frame(OPEN_HOLD);
        let (landing, members) = {
            let store = self.store.borrow();
            let Some(com) = store.community(&id) else {
                return;
            };
            let last = last_channels(&store.my_npub).remove(&id).filter(|ch| com.channel(ch).is_some_and(|c| c.visible()));
            (
                to.or(last).or_else(|| com.landing().map(|c| c.channel_id.clone())),
                com.members.clone(),
            )
        };
        let cached = self.store.borrow().rosters.get(&id).cloned();
        if self.community.as_ref().is_none_or(|v| v.id != id) {
            let search = cx.new(|cx| {
                let mut i = TextInput::new(t::search_mini(), cx).with_look(crate::community::member_search_look(self.is_slim));
                i.set_nav(true);
                i
            });
            cx.subscribe(&search, |app, _, _: &crate::composer::InputChanged, cx| app.pane_find_changed(cx)).detach();
            cx.subscribe_in(&search, window, |app, _, nav: &crate::composer::Nav, window, cx| app.pane_find_nav(nav, window, cx)).detach();
            let (members, admins, unlisted) = match cached {
                Some(r) => r,
                None => (members, Vec::new(), self.store.borrow().fixture_unlisted.get(&id).cloned().unwrap_or_default()),
            };
            self.community = Some(crate::community::View {
                id: id.clone(),
                unlisted: unlisted.into(),
                loading: self.live && members.is_empty(),
                members: members.into(),
                admins: admins.into(),
                sorted: Default::default(),
                panel: !self.live || backend::prefs::sql("ws_members_open").as_deref() != Some("false"),
                find: crate::search::Search::new(search.clone(), Default::default()),
                search,
                folded: folded_sections(&id),
                scroll: gpui::ScrollHandle::new(),
            });
            self.check_raid(id.clone(), cx);
            if self.live {
                let named = backend::community::nicknames(&id);
                self.store.borrow_mut().nicknames.edit().insert(id.clone(), named);
                self.reload_roster(id.clone(), cx);
            }
        }
        self.settings = None;
        self.profile = None;
        self.new_chat = None;
        self.start = None;
        match landing {
            Some(ch) => self.open_channel(ch, window, cx),
            None => {
                self.open = None;
                cx.notify();
            }
        }
    }

    /// The open community's member panel, read again.
    fn reload_roster(&mut self, id: String, cx: &mut Context<Self>) {
        let rx = backend::run(backend::community::roster(id.clone()));
        cx.spawn(async move |this, cx| {
            let read = rx.await;
            this.update(cx, |this, cx| {
                let mut changed = !*QUIET_REFRESH;
                if let Some(v) = this.community.as_mut().filter(|v| v.id == id) {
                    if let Ok((members, admins, unlisted, graph)) = read {
                        changed |= *v.members != members || *v.admins != admins || *v.unlisted != unlisted;
                        this.store
                            .borrow_mut()
                            .rosters
                            .insert(id.clone(), (members.clone(), admins.clone(), unlisted.clone()));
                        // Only a real change counts, so the sorted roster isn't rebuilt for nothing.
                        if *v.members != members {
                            *v.members.edit() = members;
                        }
                        if *v.admins != admins {
                            *v.admins.edit() = admins;
                        }
                        if *v.unlisted != unlisted {
                            *v.unlisted.edit() = unlisted;
                        }
                        if let Some(graph) = graph.as_ref() {
                            let src = {
                                use std::hash::{Hash, Hasher};
                                let mut h = std::collections::hash_map::DefaultHasher::new();
                                graph.to_string().hash(&mut h);
                                h.finish()
                            };
                            let mut store = this.store.borrow_mut();
                            if store.role_graph_src.get(&id) != Some(&src) || !store.role_graphs.contains_key(&id) {
                                store.role_graphs.edit().insert(id.clone(), crate::community::Graph::parse(graph));
                                store.role_graph_src.insert(id.clone(), src);
                                changed = true;
                            }
                        }
                    }
                    changed |= v.loading;
                    v.loading = false;
                } else {
                    changed = true;
                }
                if changed {
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Learn whether this account sees which invite link brought each member of `chat`'s
    /// community, once.
    fn ensure_invite_sight(&mut self, chat: &str, cx: &mut Context<Self>) {
        let cid = {
            let store = self.store.borrow();
            match store.community_of(chat) {
                Some(c) if !store.invite_sight.contains_key(&c.community_id) => c.community_id.clone(),
                _ => return,
            }
        };
        self.ask_invite_sight(cid, cx);
    }

    fn ask_invite_sight(&mut self, cid: String, cx: &mut Context<Self>) {
        self.store.borrow_mut().invite_sight.entry(cid.clone()).or_insert(false);
        if !self.live {
            return;
        }
        let id = cid.clone();
        let rx = backend::run(async move { backend::community::capabilities(&id).contains("create_invite") });
        cx.spawn(async move |this, cx| {
            let Ok(on) = rx.await else { return };
            this.update(cx, |this, _| {
                let was = this.store.borrow_mut().invite_sight.insert(cid, on);
                if was != Some(on) {
                    this.refresh_rows(false);
                }
            })
            .ok();
        })
        .detach();
    }

    /// A chat's saved system lines, from the database.
    fn load_system(&mut self, chat: String, cx: &mut Context<Self>) {
        let id = chat.clone();
        let rx = backend::run(async move { messaging::system_lines(&id) });
        cx.spawn(async move |this, cx| {
            let Ok(lines) = rx.await else { return };
            this.update(cx, |this, cx| {
                let vias = lines.iter().any(|l| l.via.is_some());
                let added = {
                    let mut store = this.store.borrow_mut();
                    lines.into_iter().fold(false, |any, l| store.add_system(&chat, l) || any)
                };
                if vias {
                    this.ensure_invite_sight(&chat, cx);
                }
                if added && this.open.as_deref() == Some(chat.as_str()) {
                    this.refresh_rows(true);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn open_channel(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.store.borrow().chat(&id).is_none() {
            let rx = backend::run(messaging::chat_snapshot(id.clone()));
            let want = id.clone();
            cx.spawn_in(window, async move |this, cx| {
                let Ok(Some(chat)) = rx.await else { return };
                this.update_in(cx, |this, window, cx| {
                    {
                        let mut store = this.store.borrow_mut();
                        if store.chat(&chat.id).is_none() {
                            store.chats.edit().push(chat);
                            store.resort();
                        }
                    }
                    if this.open.as_deref() == Some(want.as_str()) {
                        this.open_chat(want.into(), window, cx);
                    }
                })
                .ok();
            })
            .detach();
        }
        self.open_chat(id.clone().into(), window, cx);
        self.voice_present(&id);
        let community = self.store.borrow().community_of(&id).map(|c| c.community_id.clone());
        if let Some(community) = community {
            self.refresh_timeouts(&community, cx);
        }
        if self.live {
            let channel = id.clone();
            let rx = backend::run(async move {
                let start = backend::community::sync_focused(channel.clone()).await;
                let limited = matches!(start, Ok(true)) && !vector_core::community::holds_history_from_start(&channel);
                start.map(|s| (s, limited))
            });
            // A newest page short of a full one is the whole channel: an empty one has no older page to ask for.
            cx.spawn(async move |this, cx| {
                let res = rx.await;
                this.update(cx, |this, cx| {
                    let empty = this.store.borrow().chat(&id).is_none_or(|c| c.messages.is_empty());
                    if !empty || this.history_net.contains_key(&id) {
                        return;
                    }
                    match res {
                        Ok(Ok((true, limited))) => {
                            this.history_net.insert(id.clone(), true);
                            if limited {
                                this.store.borrow_mut().history_limited.insert(id.clone());
                            }
                        }
                        Ok(Ok((false, _))) => return,
                        _ => {
                            this.history_net.insert(id.clone(), false);
                        }
                    }
                    if this.open.as_deref() == Some(id.as_str()) {
                        this.relayout_keeping_top();
                    }
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        cx.notify();
    }

    fn on_community(
        &mut self,
        act: crate::community::Act,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::community::Act;
        if self.is_slim {
            match &act {
                Act::Open(id) => {
                    self.slim.drawer = self.store.borrow().community(id).is_some_and(|c| c.channels.len() > 1);
                }
                Act::Channel(_) | Act::ChannelChat(_) | Act::Dm(_) => self.slim.drawer = false,
                Act::Home => {
                    self.slim.drawer = false;
                    self.open = None;
                }
                _ => {}
            }
        }
        match act {
            Act::Open(id) => {
                self.settings = None;
                self.close_nexus(cx);
                self.open_community(id, window, cx)
            }
            Act::Home => {
                self.leave_community();
                self.settings = None;
                self.close_nexus(cx);
                if !self.is_slim {
                    self.open_dm_home(window, cx);
                }
            }
            Act::Dm(id) => {
                self.leave_community();
                self.settings = None;
                self.close_nexus(cx);
                self.open_chat(id.into(), window, cx);
            }
            Act::Channel(id) => {
                let voice = {
                    let store = self.store.borrow();
                    store.community_of(&id).filter(|c| c.channel(&id).is_some_and(|ch| ch.is_voice())).map(|c| c.community_id.clone())
                };
                if let Some(community) = voice
                    && self.voice.session.as_ref().is_none_or(|s| s.channel_id != id)
                {
                    self.voice_join(community, id.clone(), cx);
                }
                self.open_channel(id, window, cx)
            }
            Act::ChannelChat(id) => self.open_channel(id, window, cx),
            Act::Fold(key) => {
                if let Some(v) = self.community.as_mut() {
                    let closing = !v.folded.remove(&key);
                    if closing {
                        v.folded.insert(key.clone());
                    }
                    if self.live {
                        remember_fold(&v.id, &key, closing);
                    }
                }
            }
            Act::MessagesMenu(at) => self.messages_menu(at, cx),
            Act::Panel if self.is_slim => {
                self.slim.details = match self.slim.details.take() {
                    Some(_) => None,
                    None => self.open.as_ref().map(|id| id.to_string()),
                };
            }
            Act::Panel => {
                if let Some(v) = self.community.as_mut() {
                    v.panel = !v.panel;
                    if self.live {
                        backend::prefs::set_sql("ws_members_open", v.panel.to_string());
                    }
                }
            }
            Act::HeadMenu => {
                if let Some(id) = self.community.as_ref().map(|v| v.id.clone()) {
                    self.community_menu(
                        id,
                        gpui::point(px(self.rail_mode(window).width() - 1.), px(CHROME_H + 61. + 4.)),
                        cx,
                    );
                }
            }
            Act::BannerMenu(at) => {
                if let Some(id) = self.community.as_ref().map(|v| v.id.clone()) {
                    self.show_menu(
                        at,
                        vec![(
                            kit::MenuItem::new(t::community_hide_banner(), "eye-off"),
                            MenuAct::BannerHidden(id, true),
                        )],
                        cx,
                    );
                }
            }
            Act::ChannelMenu(channel, at) => {
                if let Some(id) = self.community.as_ref().map(|v| v.id.clone()) {
                    self.channel_menu(id, channel, at, cx);
                }
            }
            Act::Create => self.open_create_community(window, cx),
            Act::RailFolder(id) => self.rail_toggle(id, cx),
            Act::RailMenu(Some(key), _, at) => self.community_menu(key, at, cx),
            Act::RailMenu(None, Some(folder), at) => self.rail_folder_menu(folder, at, cx),
            Act::RailMenu(None, None, _) => {}
            Act::RailDrop(source, target) => self.rail_drop(source, target, cx),
            Act::Invite => {
                if let Some(id) = self.community.as_ref().map(|v| v.id.clone()) {
                    self.open_invite(id, window, cx);
                }
            }
            Act::AddChannel(category) => {
                if let Some(id) = self.community.as_ref().map(|v| v.id.clone()) {
                    self.open_create_channel(id, Some(category), false, window, cx);
                }
            }
            Act::CategoryMenu(category, at) => {
                if let Some(id) = self.community.as_ref().map(|v| v.id.clone()) {
                    self.category_menu(id, category, at, cx);
                }
            }
            Act::ChannelsMenu(at) => {
                if let Some(id) = self.community.as_ref().map(|v| v.id.clone()) {
                    self.channels_menu(id, at, cx);
                }
            }
            Act::DropChannel(moved, at) => self.drop_channel(moved, at, cx),
            Act::DropCategory(moved, target, before) => self.drop_category(moved, target, before, cx),
            Act::Search => self.open_search(true, window, cx),
            Act::Find(act) => self.on_pane_find(act, window, cx),
            Act::ChatMenu => {
                if let Some(chat) = self.open.clone() {
                    self.open_chat_menu(chat.to_string(), cx);
                }
            }
            Act::EditChannel(channel) => {
                if let Some(id) = self.community.as_ref().map(|v| v.id.clone()) {
                    self.open_channel_editor(id, channel, false, window, cx);
                }
            }
            Act::Member(npub, key) => {
                let community = self.community.as_ref().map(|v| v.id.clone());
                let at = self.anchors.borrow().get(&key).copied();
                self.show_mini(npub, community, at, cx);
            }
            Act::Unlisted(why) => {
                let departed = why == "departed";
                self.notice(
                    &if departed { t::community_departed_title() } else { t::community_unannounced_title() },
                    if departed { t::community_departed_text() } else { t::community_unannounced_text() }.into(),
                    cx,
                );
            }
            Act::MemberMenu(npub, at) => {
                if let Some(community) = self.community.as_ref().map(|v| v.id.clone()) {
                    self.member_menu(community, npub, at, cx);
                }
            }
            // The Admin / Members fallbacks are not roles: nothing to copy.
            Act::SectionMenu(key, at) => {
                if let Some(role) = key.strip_prefix("sec-role:").filter(|_| self.advanced()) {
                    let rows = vec![(kit::MenuItem::new(t::copy_id_role(), "channel-hash"), MenuAct::CopyId(role.to_string(), t::copy_id_role_done()))];
                    self.show_menu(at, rows, cx);
                }
            }
        }
        cx.notify();
    }

    fn unread_dms(&self) -> Vec<String> {
        let store = self.store.borrow();
        let me = store.my_npub.clone();
        store
            .chats
            .iter()
            .filter(|c| store.listed(c) && c.id != me && store.unread_count(c) > 0)
            .map(|c| c.id.clone())
            .collect()
    }

    /// `openMessagesMenu`: the Messages door's catch-up.
    pub(super) fn messages_menu(&mut self, at: gpui::Point<gpui::Pixels>, cx: &mut Context<Self>) {
        let none = self.unread_dms().is_empty();
        let rows = vec![(kit::MenuItem::new(t::chats_mark_all_read(), "check").disabled(none), MenuAct::ReadAllDms)];
        self.show_menu(at, rows, cx);
    }

    fn show_menu(
        &mut self,
        at: gpui::Point<gpui::Pixels>,
        rows: Vec<(kit::MenuItem, MenuAct)>,
        cx: &mut Context<Self>,
    ) {
        self.menu_trail.clear();
        let (items, acts) = rows.into_iter().unzip();
        self.menu = Some((at, items, acts));
        cx.notify();
    }

    /// `notifyMenuItems`: the level and mute submenus for a Community, a channel or a DM.
    fn notify_rows(&self, scope: &str, community: Option<&str>) -> Vec<(kit::MenuItem, MenuAct)> {
        let levels_named: [(&str, SharedString); 3] = [
            ("all", t::notify_level_all()),
            ("mentions", t::notify_level_mentions()),
            ("nothing", t::notify_level_nothing()),
        ];
        let mute_for: [(SharedString, i64); 6] = [
            (t::notify_mute_minutes(15), 15 * 60_000),
            (t::notify_mute_hours(1), 60 * 60_000),
            (t::notify_mute_hours(3), 3 * 60 * 60_000),
            (t::notify_mute_hours(8), 8 * 60 * 60_000),
            (t::notify_mute_hours(24), 24 * 60 * 60_000),
            (t::notify_mute_forever(), -1),
        ];
        let views = if self.live {
            backend::prefs::notify_views(community.map(str::to_string), vec![scope.to_string()])
        } else {
            [community, Some(scope)]
                .into_iter()
                .flatten()
                .map(|id| backend::prefs::NotifyView {
                    scope_id: id.into(),
                    effective_level: "mentions",
                    ..Default::default()
                })
                .collect()
        };
        let Some(me) = views.iter().find(|v| v.scope_id == scope).cloned() else {
            return vec![(
                kit::MenuItem::new(t::notify_unavailable(), "").disabled(true),
                MenuAct::Nothing,
            )];
        };
        let parent = community
            .and_then(|c| views.iter().find(|v| v.scope_id == c))
            .filter(|_| community != Some(scope));
        let label = |v: &str| levels_named.iter().find(|l| l.0 == v).map_or_else(t::notify_level_all, |l| l.1.clone());
        let mut levels: Vec<(kit::MenuItem, MenuAct)> = Vec::new();
        if let Some(p) = parent {
            levels.push((
                kit::MenuItem::new(t::notify_use_default(label(p.effective_level).as_ref()), "")
                .checked(me.level.is_none()),
                MenuAct::NotifyLevel(scope.into(), None),
            ));
        }
        let ticked = me.level.or(if parent.is_some() {
            None
        } else {
            Some(me.effective_level)
        });
        for (value, name) in levels_named.iter().cloned() {
            levels.push((
                kit::MenuItem::new(name, "").checked(ticked == Some(value)),
                MenuAct::NotifyLevel(scope.into(), Some(value)),
            ));
        }
        if community == Some(scope) {
            let off = me.everyone_muted_globally;
            let suppressed = me.suppress_everyone == Some(true);
            levels.push((kit::MenuItem::header("@everyone"), MenuAct::Nothing));
            levels.push((
                kit::MenuItem::new(t::notify_everyone_allow(), "")
                    .checked(!suppressed)
                    .disabled(off)
                    .hint(off.then(|| t::notify_everyone_off().into())),
                MenuAct::SuppressEveryone(scope.into(), false),
            ));
            levels.push((
                kit::MenuItem::new(t::notify_everyone_suppress(), "")
                    .checked(suppressed)
                    .disabled(off),
                MenuAct::SuppressEveryone(scope.into(), true),
            ));
        }
        let mut mutes: Vec<(kit::MenuItem, MenuAct)> = Vec::new();
        if me.muted && me.mute_until == 0 {
            mutes.push((
                kit::MenuItem::new(t::notify_muted_by_community(), "").disabled(true),
                MenuAct::Nothing,
            ));
            mutes.push((kit::MenuItem::divider(), MenuAct::Nothing));
        } else if me.muted {
            mutes.push((
                kit::MenuItem::new(t::notify_unmute(), "volume-max"),
                MenuAct::NotifyMute(scope.into(), 0),
            ));
            mutes.push((kit::MenuItem::divider(), MenuAct::Nothing));
        }
        for (name, ms) in mute_for {
            mutes.push((
                kit::MenuItem::new(name, ""),
                MenuAct::NotifyMute(scope.into(), ms),
            ));
        }
        let hint = (me.muted && me.mute_until > 0).then(|| {
            let at = chrono::Local.timestamp_millis_opt(me.mute_until).single();
            let today = crate::data::local(vector_core::clock::now_ms()).date_naive();
            at.map(|t| {
                use crate::dates::{Clock, DateStyle};
                let time = if t.date_naive() == today {
                    crate::dates::time(&t, Clock::PADDED)
                } else {
                    crate::dates::date_time(&t, DateStyle::Weekday, Clock::PADDED)
                };
                crate::t::notify_muted_until(time).into()
            })
            .unwrap_or_default()
        });
        let sub = |label: SharedString, _icon: &str, rows: Vec<(kit::MenuItem, MenuAct)>| {
            let (items, acts): (Vec<_>, Vec<_>) = rows.into_iter().unzip();
            MenuAct::Sub(label, items, acts)
        };
        let mute_label = if me.muted { t::notify_muted() } else { t::notify_mute() };
        vec![
            (
                kit::MenuItem::new(t::notify_settings(), "bell").sub(),
                sub(t::notify_settings(), "bell", levels),
            ),
            (
                kit::MenuItem::new(
                    mute_label.clone(),
                    if me.muted {
                        "volume-mute"
                    } else {
                        "volume-max"
                    },
                )
                .sub()
                .hint(hint.clone()),
                sub(mute_label, "", mutes),
            ),
        ]
    }

    /// `openCommunityMenu`: the Community's own menu, hung off its header.
    fn community_menu(
        &mut self,
        id: String,
        at: gpui::Point<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) {
        let (name, owner, unread) = {
            let store = self.store.borrow();
            let Some(com) = store.community(&id) else {
                return;
            };
            let unread = com.channels.iter().any(|ch| {
                store
                    .chat(&ch.channel_id)
                    .is_some_and(|c| store.unread_count(c) > 0)
            });
            (com.name.clone(), com.is_owner, unread)
        };
        let mut rows: Vec<(kit::MenuItem, MenuAct)> = Vec::new();
        if unread {
            rows.push((
                kit::MenuItem::new(t::chats_mark_read(), "check"),
                MenuAct::CommunityRead(id.clone()),
            ));
            rows.push((kit::MenuItem::divider(), MenuAct::Nothing));
        }
        rows.push((
            kit::MenuItem::new(t::community_invite(), "add-user"),
            MenuAct::InvitePeople(id.clone()),
        ));
        let caps = if self.live {
            backend::community::capabilities(&id)
        } else {
            [
                "manage_metadata",
                "manage_channels",
                "change_nickname",
                "ban",
                "manage_roles",
                "view_audit_log",
            ]
            .map(String::from)
            .into()
        };
        if caps.contains("manage_channels") {
            rows.push((
                kit::MenuItem::new(t::channel_create(), "channel-hash"),
                MenuAct::CreateChannel {
                    community: id.clone(),
                    category: None,
                },
            ));
            rows.push((
                kit::MenuItem::new(t::channel_create_category(), "plus"),
                MenuAct::CreateCategory(id.clone()),
            ));
        }
        if caps.contains("change_nickname") {
            rows.push((
                kit::MenuItem::new(t::community_nickname(), "edit"),
                MenuAct::CommunityNickname(id.clone()),
            ));
        }
        if ["manage_metadata", "ban", "manage_roles", "view_audit_log"]
            .iter()
            .any(|c| caps.contains(*c))
        {
            rows.push((
                kit::MenuItem::new(t::community_settings(), "settings"),
                MenuAct::CommunitySettings(id.clone()),
            ));
        }
        rows.push((kit::MenuItem::divider(), MenuAct::Nothing));
        rows.extend(self.notify_rows(&id, Some(&id)));
        // Here as well as on the banner itself: a touch screen may offer no menu on the image.
        if self.store.borrow().banner(&id).is_some() {
            let hidden = self.store.borrow().hidden_banners.contains(&id);
            rows.push((
                kit::MenuItem::new(if hidden { t::community_show_banner() } else { t::community_hide_banner() }, if hidden { "eye" } else { "eye-off" }),
                MenuAct::BannerHidden(id.clone(), !hidden),
            ));
        }
        if caps.contains("ban") {
            let raid = self.raid.get(&id).filter(|r| r.0);
            let mut item = kit::MenuItem::new(t::community_moderation(), "warning");
            if let Some((_, n)) = raid {
                item = item.danger().hint(Some(t::community_flagged(*n).into()));
            }
            rows.push((item, MenuAct::Moderation(id.clone())));
        }
        rows.extend(self.start_pin_row(format!("c/{id}")));
        rows.push((
            kit::MenuItem::new(t::copy_link(), "share"),
            MenuAct::Copy(vector_core::golink::GoLink::Community { community: id.clone() }.url()),
        ));
        if self.advanced() && !self.store.borrow().stream_hidden(&id) {
            rows.push((
                kit::MenuItem::new(t::copy_id_community(), "channel-hash"),
                MenuAct::CopyId(id.clone(), t::copy_id_community_done()),
            ));
        }
        rows.push((kit::MenuItem::divider(), MenuAct::Nothing));
        rows.push((
            kit::MenuItem::new(
                if owner { t::community_delete() } else { t::community_leave() },
                "x-user",
            )
            .danger(),
            MenuAct::LeaveCommunity { id, name, owner },
        ));
        self.show_menu(at, rows, cx);
    }

    /// `openChannelMenu`: right-click on a channel row.
    fn channel_menu(
        &mut self,
        community: String,
        channel: String,
        at: gpui::Point<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) {
        let unread = {
            let store = self.store.borrow();
            store
                .chat(&channel)
                .is_some_and(|c| store.unread_count(c) > 0)
        };
        let mut rows: Vec<(kit::MenuItem, MenuAct)> = Vec::new();
        if unread {
            rows.push((
                kit::MenuItem::new(t::chats_mark_read(), "check"),
                MenuAct::ChannelRead(channel.clone()),
            ));
            rows.push((kit::MenuItem::divider(), MenuAct::Nothing));
        }
        rows.extend(self.notify_rows(&channel, Some(&community)));
        let manage = self.community_caps(&community).contains("manage_channels");
        if manage {
            rows.push((kit::MenuItem::divider(), MenuAct::Nothing));
            rows.push((
                kit::MenuItem::new(t::chat_menu_edit_channel(), "edit"),
                MenuAct::EditChannel {
                    community: community.clone(),
                    channel: channel.clone(),
                    category: false,
                },
            ));
            rows.push((
                kit::MenuItem::new(t::channel_duplicate(), "copy"),
                MenuAct::DuplicateChannel {
                    community: community.clone(),
                    channel: channel.clone(),
                },
            ));
        }
        rows.extend(self.start_pin_row(format!("c/{community}/{channel}")));
        rows.push((
            kit::MenuItem::new(t::copy_link(), "share"),
            MenuAct::Copy(
                vector_core::golink::GoLink::Channel { community: community.clone(), channel: channel.clone() }.url(),
            ),
        ));
        if self.advanced() && !self.store.borrow().stream_hidden(&channel) {
            rows.push((
                kit::MenuItem::new(t::copy_id_channel(), "channel-hash"),
                MenuAct::CopyId(channel.clone(), t::copy_id_channel_done()),
            ));
        }
        let primary = self
            .store
            .borrow()
            .community(&community)
            .is_some_and(|c| c.primary_channel.as_deref() == Some(channel.as_str()));
        if manage && !primary {
            rows.push((kit::MenuItem::divider(), MenuAct::Nothing));
            rows.push((
                kit::MenuItem::new(t::channel_menu_delete(), "x").danger(),
                MenuAct::DeleteChannel {
                    community,
                    channel,
                    category: false,
                },
            ));
        }
        self.show_menu(at, rows, cx);
    }

    /// `openCategoryMenu`: what a manager can do with a Category.
    fn category_menu(
        &mut self,
        community: String,
        category: String,
        at: gpui::Point<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) {
        if !self.community_caps(&community).contains("manage_channels") {
            return;
        }
        let rows = vec![
            (
                kit::MenuItem::new(t::channel_create(), "plus"),
                MenuAct::CreateChannel {
                    community: community.clone(),
                    category: Some(category.clone()),
                },
            ),
            (
                kit::MenuItem::new(t::channel_menu_edit_category(), "edit"),
                MenuAct::EditChannel {
                    community: community.clone(),
                    channel: category.clone(),
                    category: true,
                },
            ),
            (kit::MenuItem::divider(), MenuAct::Nothing),
            (
                kit::MenuItem::new(t::channel_menu_delete_category(), "x").danger(),
                MenuAct::DeleteChannel {
                    community,
                    channel: category,
                    category: true,
                },
            ),
        ];
        self.show_menu(at, rows, cx);
    }

    /// `openChannelsMenu`: the channel list's empty space, for those who can add to it.
    fn channels_menu(&mut self, community: String, at: gpui::Point<gpui::Pixels>, cx: &mut Context<Self>) {
        if !self.community_caps(&community).contains("manage_channels") {
            return;
        }
        let rows = vec![
            (
                kit::MenuItem::new(t::channel_create(), "channel-hash"),
                MenuAct::CreateChannel { community: community.clone(), category: None },
            ),
            (kit::MenuItem::new(t::channel_create_category(), "plus"), MenuAct::CreateCategory(community)),
        ];
        self.show_menu(at, rows, cx);
    }

    fn community_caps(&self, id: &str) -> HashSet<String> {
        if self.live {
            backend::community::capabilities(id)
        } else {
            [
                "manage_metadata",
                "manage_channels",
                "change_nickname",
                "ban",
                "manage_roles",
                "view_audit_log",
                "pin_messages",
            ]
            .map(String::from)
            .into()
        }
    }

    fn advanced(&self) -> bool {
        if self.live {
            backend::prefs::synced_settings().advanced
        } else {
            std::env::var_os("VECTOR_ADVANCED").is_some()
        }
    }

    fn open_create_channel(
        &mut self,
        community: String,
        category: Option<String>,
        is_category: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let category_name = category.as_ref().and_then(|id| {
            let store = self.store.borrow();
            store
                .community(&community)?
                .categories
                .iter()
                .find(|c| &c.category_id == id)
                .map(|c| c.name.clone())
        });
        let name = cx.new(|cx| {
            TextInput::new(crate::createchannel::placeholder(is_category, false), cx)
                .with_look(crate::composer::Look {
                    size: px(15.),
                    line_height: px(18.),
                    ..kit::field_look()
                })
                .keep_on_submit()
        });
        cx.subscribe_in(&name, window, |app, _, _: &SendText, window, cx| {
            app.on_create_channel(crate::createchannel::Act::Submit, window, cx)
        })
        .detach();
        cx.subscribe_in(&name, window, |app, _, _: &CancelInput, window, cx| {
            app.on_create_channel(crate::createchannel::Act::Close, window, cx)
        })
        .detach();
        cx.subscribe(&name, |app, _, _: &crate::composer::InputChanged, cx| {
            if let Some(m) = app.create_channel.as_mut() {
                m.error = None;
            }
            cx.notify();
        })
        .detach();
        window.focus(&name.focus_handle(cx), cx);
        self.create_channel = Some(crate::createchannel::CreateChannel {
            community,
            category,
            category_name,
            is_category,
            voice: false,
            private: false,
            name,
            busy: false,
            error: None,
            source: None,
        });
        cx.notify();
    }

    /// The Create Poll card, for the open channel.
    fn open_poll_compose(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(channel) = self.open.clone() else { return };
        self.attach = None;
        self.mini = None;
        let question = cx.new(crate::pollcompose::question_input);
        let answers: Vec<Entity<TextInput>> = (1..=2).map(|n| cx.new(|cx| crate::pollcompose::answer_input(n, cx))).collect();
        self.watch_poll_input(&question, window, cx);
        for a in &answers {
            self.watch_poll_input(a, window, cx);
        }
        window.focus(&question.focus_handle(cx), cx);
        self.poll_compose = Some(crate::pollcompose::PollCompose {
            channel: channel.to_string(),
            question,
            answers,
            multi: false,
            days: crate::pollcompose::DEFAULT_DAYS,
            busy: false,
            error: None,
        });
        cx.notify();
    }

    /// Enter moves to the next field, and from the last one posts; Escape closes the card.
    /// Enter moves to the next field; on the last answer it adds one while there's room, then posts.
    fn watch_poll_input(&mut self, input: &Entity<TextInput>, window: &mut Window, cx: &mut Context<Self>) {
        cx.subscribe_in(input, window, move |app, input, _: &SendText, window, cx| {
            let Some(m) = app.poll_compose.as_ref() else { return };
            let next = if *input == m.question { 0 } else { m.answers.iter().position(|a| a == input).map_or(usize::MAX, |i| i + 1) };
            match m.answers.get(next) {
                Some(next) => window.focus(&next.focus_handle(cx), cx),
                None if m.answers.len() < vector_core::polls::MAX_OPTIONS && !input.read(cx).text().trim().is_empty() => {
                    app.on_poll_compose(crate::pollcompose::Act::Add, window, cx)
                }
                None => app.on_poll_compose(crate::pollcompose::Act::Submit, window, cx),
            }
        })
        .detach();
        cx.subscribe_in(input, window, |app, _, _: &CancelInput, window, cx| {
            app.on_poll_compose(crate::pollcompose::Act::Close, window, cx)
        })
        .detach();
        cx.subscribe(input, |app, _, _: &crate::composer::InputChanged, cx| {
            if let Some(m) = app.poll_compose.as_mut() {
                m.error = None;
            }
            cx.notify();
        })
        .detach();
    }

    fn on_poll_compose(&mut self, act: crate::pollcompose::Act, window: &mut Window, cx: &mut Context<Self>) {
        use crate::pollcompose::Act;
        let Some(m) = self.poll_compose.as_mut() else { return };
        match act {
            Act::Close => self.fades.poll.close(self.poll_compose.take()),
            Act::Multi => m.multi = !m.multi,
            Act::Days(days) => m.days = days,
            Act::Add => {
                if m.answers.len() < vector_core::polls::MAX_OPTIONS {
                    let n = m.answers.len() + 1;
                    let input = cx.new(|cx| crate::pollcompose::answer_input(n, cx));
                    window.focus(&input.focus_handle(cx), cx);
                    self.watch_poll_input(&input, window, cx);
                    if let Some(m) = self.poll_compose.as_mut() {
                        m.answers.push(input);
                    }
                }
            }
            Act::Remove(i) => {
                if m.answers.len() > 2 && i < m.answers.len() {
                    m.answers.remove(i);
                    for (j, a) in m.answers.iter().enumerate().skip(i) {
                        a.update(cx, |a, cx| a.set_placeholder(t::poll_answer_placeholder(j as i64 + 1), cx));
                    }
                }
            }
            Act::Submit => {
                if !m.valid(cx) || m.busy {
                    if !m.busy {
                        m.error = Some(t::poll_needs_two().to_string());
                    }
                    cx.notify();
                    return;
                }
                let (channel, question, labels, multi, days) =
                    (m.channel.clone(), m.question.read(cx).text().trim().to_string(), m.labels(cx), m.multi, m.days);
                if !self.live {
                    self.fades.poll.close(self.poll_compose.take());
                    cx.notify();
                    return;
                }
                m.busy = true;
                let rx = backend::run(backend::community::send_poll(channel, question, labels, multi, days));
                cx.spawn_in(window, async move |this, cx| {
                    let result = rx.await.unwrap_or_else(|_| Err("cancelled".into()));
                    this.update_in(cx, |this, _, cx| {
                        match result {
                            Ok(()) => this.fades.poll.close(this.poll_compose.take()),
                            Err(e) => {
                                if let Some(m) = this.poll_compose.as_mut() {
                                    m.busy = false;
                                    m.error = Some(e);
                                }
                            }
                        }
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
        }
        cx.notify();
    }

    /// A poll card's answer tapped: single choice swaps it, multiple choice flips it.
    fn pick_poll_answer(&mut self, poll: &str, option: usize, multi: bool, cx: &mut Context<Self>) {
        let bit = 1u32 << option;
        let picks = self.poll_picks.entry(poll.to_string()).or_default();
        *picks = if multi { *picks ^ bit } else { bit };
        cx.notify();
    }

    /// Cast the picks made on a poll card: once, so the card turns to results.
    fn cast_poll_vote(&mut self, chat: &str, poll: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(picks) = self.poll_picks.get(poll).copied().filter(|p| *p != 0) else { return };
        if !self.poll_voting.insert(poll.to_string()) {
            return;
        }
        cx.notify();
        let (chat, poll) = (chat.to_string(), poll.to_string());
        let rx = backend::run(backend::community::vote(chat, poll.clone(), picks));
        cx.spawn_in(window, async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err("cancelled".into()));
            this.update_in(cx, |this, _, cx| {
                this.poll_voting.remove(&poll);
                match result {
                    Ok(()) => {
                        this.poll_picks.remove(&poll);
                    }
                    Err(e) => this.show_toast(&e, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The same modal, asking only for the copy's name.
    fn open_duplicate_channel(&mut self, community: String, channel: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some((name, voice)) = self
            .store
            .borrow()
            .community(&community)
            .and_then(|c| c.channel(&channel))
            .map(|ch| (ch.name.clone(), ch.is_voice()))
        else {
            return;
        };
        self.open_create_channel(community, None, false, window, cx);
        let Some(m) = self.create_channel.as_mut() else { return };
        m.voice = voice;
        m.name.update(cx, |i, cx| {
            i.set_placeholder(crate::createchannel::placeholder(false, voice), cx);
            i.set_text(&name, cx);
            i.select_everything(cx);
        });
        m.source = Some((channel, name));
    }

    fn on_create_channel(
        &mut self,
        act: crate::createchannel::Act,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::createchannel::Act;
        let Some(m) = self.create_channel.as_mut() else {
            return;
        };
        match act {
            Act::Close => self.fades.ccm.close(self.create_channel.take()),
            Act::Private => m.private = !m.private,
            Act::Voice(voice) => {
                m.voice = voice;
                let ph = crate::createchannel::placeholder(m.is_category, voice);
                m.name.update(cx, |i, cx| i.set_placeholder(ph, cx));
                window.focus(&m.name.focus_handle(cx), cx);
            }
            Act::Submit => {
                if !m.valid(cx) || m.busy {
                    return;
                }
                let name = m.name.read(cx).text().trim().to_string();
                if !self.live {
                    self.fades.ccm.close(self.create_channel.take());
                    cx.notify();
                    return;
                }
                m.busy = true;
                let (community, category, is_category, voice, private) = (
                    m.community.clone(),
                    m.category.clone(),
                    m.is_category,
                    m.voice,
                    m.private,
                );
                let source = m.source.as_ref().map(|(id, _)| id.clone());
                let duplicate = source.is_some();
                let rx = backend::run(async move {
                    if let Some(source) = source {
                        backend::community::duplicate_channel(community, source, name)
                            .await
                            .map(Some)
                    } else if is_category {
                        backend::community::create_category(community, name)
                            .await
                            .map(|_| None)
                    } else {
                        backend::community::create_channel(
                            community, name, private, category, voice,
                        )
                        .await
                        .map(Some)
                    }
                });
                cx.spawn_in(window, async move |this, cx| {
                    let result = rx.await.unwrap_or_else(|_| Err("cancelled".into()));
                    this.update_in(cx, |this, window, cx| {
                        match result {
                            Ok(channel) => {
                                this.fades.ccm.close(this.create_channel.take());
                                this.reload_communities(cx);
                                if let Some(ch) = channel.filter(|_| !voice) {
                                    this.open_channel(ch, window, cx);
                                }
                            }
                            Err(e) => {
                                if let Some(m) = this.create_channel.as_mut() {
                                    m.busy = false;
                                    m.error = Some(e);
                                }
                                // A duplicate can stand with part of its rules missing.
                                if duplicate {
                                    this.reload_communities(cx);
                                }
                            }
                        }
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
        }
        cx.notify();
    }

    fn ask_leave_community(
        &mut self,
        id: String,
        name: String,
        owner: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut popup = kit::Popup::notice(if owner { t::community_delete_title() } else { t::community_leave() });
        popup.cancel = Some(t::dialog_cancel());
        if owner {
            popup.text = Some(t::community_delete_text(kit::escape(&name)));
            let input = cx.new(|cx| {
                TextInput::new(name.clone(), cx)
                    .with_look(kit::field_look())
                    .keep_on_submit()
                    .submit_empty()
            });
            cx.subscribe_in(&input, window, |app, _, _: &SendText, window, cx| {
                app.answer_popup(true, window, cx)
            })
            .detach();
            cx.subscribe_in(&input, window, |app, _, _: &CancelInput, window, cx| {
                app.answer_popup(false, window, cx)
            })
            .detach();
            window.focus(&input.focus_handle(cx), cx);
            popup.input = Some(input);
        } else {
            popup.text = Some(t::community_leave_text(kit::escape(&name)));
        }
        self.popup = Some((popup, PopupAct::LeaveCommunity { id, name, owner }));
        cx.notify();
    }

    fn open_invite(&mut self, community: String, window: &mut Window, cx: &mut Context<Self>) {
        let (name, mut excluded, owner) = {
            let store = self.store.borrow();
            let Some(com) = store.community(&community) else {
                return;
            };
            (
                com.name.clone(),
                com.members.iter().cloned().collect::<HashSet<String>>(),
                com.owner_npub.clone(),
            )
        };
        excluded.extend(owner);
        if let Some(v) = self.community.as_ref().filter(|v| v.id == community) {
            excluded.extend(v.members.iter().cloned());
            excluded.extend(v.admins.iter().cloned());
        }
        let filter = cx.new(|cx| {
            TextInput::new(t::search(), cx).with_look(crate::composer::Look {
                weight: FontWeight::MEDIUM,
                placeholder: white_a(0.35),
                ..kit::field_look()
            })
        });
        cx.subscribe(&filter, |_, _, _: &crate::composer::InputChanged, cx| {
            cx.notify()
        })
        .detach();
        cx.subscribe_in(&filter, window, |app, _, _: &CancelInput, window, cx| {
            app.on_invite(crate::invite::Act::Close, window, cx)
        })
        .detach();
        let contacts: Option<HashSet<String>> = if self.live {
            None
        } else {
            Some(
                self.store
                    .borrow()
                    .chats
                    .iter()
                    .filter(|c| matches!(c.chat_type, vector_core::ChatType::DirectMessage))
                    .map(|c| c.id.clone())
                    .collect(),
            )
        };
        self.invite = Some(crate::invite::Invite {
            community: community.clone(),
            name,
            links: Vec::new(),
            public: false,
            others: Vec::new(),
            expanded: false,
            copied: None,
            revoking: None,
            creating: false,
            busy: false,
            status: None,
            filter,
            picked: HashSet::new(),
            contacts,
            excluded,
            scroll: gpui::ScrollHandle::new(),
        });
        if !self.live {
            if let Some(m) = self.invite.as_mut() {
                let link = |t: &str, label: Option<&str>, joins| crate::invite::Link {
                    url: format!("https://vectorapp.io/invite/{}", t.repeat(20)),
                    token: format!("tok{}", if label.is_some() { 1 } else { 2 }),
                    label: label.map(String::from),
                    joins,
                };
                m.links = vec![link("Ab3", Some("Reddit"), 3), link("Zx9", None, 0)]; // i18n-exempt: fixture
                m.public = true;
            }
        } else {
            self.reload_invite_links(cx);
            // Links minted or retired on this account's other devices, read after the local list shows.
            let id = community.clone();
            let rx = backend::run(backend::community::sync_invites(id));
            cx.spawn(async move |this, cx| {
                if rx.await == Ok(true) {
                    this.update(cx, |this, cx| {
                        if this.invite.as_ref().is_some_and(|m| !m.busy) {
                            this.reload_invite_links(cx);
                        }
                    })
                    .ok();
                }
            })
            .detach();
            let id = community.clone();
            let rx = backend::run(async move {
                let banned = backend::community::banned(&id);
                let (members, admins) = backend::community::members(id).await;
                let contacts = vector_core::db::events::get_dm_contact_npubs().unwrap_or_default();
                (banned, members, admins, contacts)
            });
            cx.spawn(async move |this, cx| {
                let Ok((banned, members, admins, contacts)) = rx.await else {
                    return;
                };
                this.update(cx, |this, cx| {
                    if let Some(m) = this.invite.as_mut().filter(|m| m.community == community) {
                        m.excluded
                            .extend(banned.into_iter().chain(members).chain(admins));
                        m.contacts = Some(contacts.into_iter().collect());
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
        window.focus(&self.invite.as_ref().unwrap().filter.focus_handle(cx), cx);
        cx.notify();
    }

    fn reload_invite_links(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.invite.as_ref().map(|m| m.community.clone()) else {
            return;
        };
        let rx = backend::run(backend::community::invite_links(id.clone()));
        cx.spawn(async move |this, cx| {
            let Ok(got) = rx.await else { return };
            this.update(cx, |this, cx| {
                let Some(m) = this.invite.as_mut().filter(|m| m.community == id) else {
                    return;
                };
                m.links = got
                    .mine
                    .into_iter()
                    .map(|r| crate::invite::Link {
                        url: r.url,
                        token: r.token,
                        label: r.label,
                        joins: r.join_count,
                    })
                    .collect();
                m.public = got.public || !m.links.is_empty();
                m.others = got.others;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn ask_invite_label(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut popup = kit::Popup::notice(t::invite_label_title());
        popup.icon = None;
        popup.text = Some(t::invite_label_text());
        popup.confirm = t::invite_label_create();
        popup.cancel = Some(t::dialog_cancel());
        let input = cx.new(|cx| {
            TextInput::new(t::invite_label_placeholder(), cx)
                .with_look(kit::field_look())
                .keep_on_submit()
                .submit_empty()
        });
        cx.subscribe_in(&input, window, |app, _, _: &SendText, window, cx| {
            app.answer_popup(true, window, cx)
        })
        .detach();
        cx.subscribe_in(&input, window, |app, _, _: &CancelInput, window, cx| {
            app.answer_popup(false, window, cx)
        })
        .detach();
        window.focus(&input.focus_handle(cx), cx);
        popup.input = Some(input);
        self.popup = Some((popup, PopupAct::InviteLabel));
        cx.notify();
    }

    fn create_invite_link(&mut self, label: Option<String>, cx: &mut Context<Self>) {
        let Some(m) = self.invite.as_mut() else {
            return;
        };
        m.busy = true;
        m.creating = true;
        m.status = Some((t::invite_creating().into(), false));
        if !self.live {
            m.busy = false;
            m.creating = false;
            m.status = None;
            return cx.notify();
        }
        let rx = backend::run(backend::community::create_public_invite(
            m.community.clone(),
            label,
        ));
        cx.spawn(async move |this, cx| {
            let res = rx.await;
            this.update(cx, |this, cx| {
                if let Some(m) = this.invite.as_mut() {
                    m.busy = false;
                    m.creating = false;
                    m.status = match res {
                        Ok(Err(e)) => Some((e, true)),
                        _ => None,
                    };
                }
                this.reload_invite_links(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn revoke_invite_link(&mut self, token: String, privatize: bool, cx: &mut Context<Self>) {
        let Some(m) = self.invite.as_mut() else {
            return;
        };
        m.busy = true;
        m.revoking = Some(token.clone());
        if !privatize {
            m.status = Some((t::invite_revoking().into(), false));
        }
        if !self.live {
            m.links.retain(|l| l.token != token);
            m.public = !m.links.is_empty();
            m.busy = false;
            m.revoking = None;
            m.status = None;
            return cx.notify();
        }
        let rx = backend::run(backend::community::revoke_invite(
            m.community.clone(),
            token,
        ));
        if privatize {
            self.rekey = Some(crate::rekey::Rekey::new(t::invite_privatizing()));
        }
        cx.spawn(async move |this, cx| {
            let res = rx.await;
            if privatize && matches!(res, Ok(Ok(_))) {
                this.update(cx, |this, cx| {
                    if let Some(r) = this.rekey.as_mut() {
                        r.set(100., Some(t::invite_privatized().into()));
                    }
                    cx.notify();
                })
                .ok();
                cx.background_executor().timer(std::time::Duration::from_millis(700)).await;
            }
            this.update(cx, |this, cx| {
                this.rekey = None;
                if let Some(m) = this.invite.as_mut() {
                    m.busy = false;
                    m.revoking = None;
                    m.status = None;
                    if let Ok(Err(e)) = res {
                        if privatize {
                            this.notice(&t::invite_privatize_failed(), e, cx);
                        } else if let Some(m) = this.invite.as_mut() {
                            m.status = Some((e, true));
                        }
                    }
                }
                this.reload_invite_links(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn open_comm_settings(
        &mut self,
        community: String,
        section: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (name, description, relays, voice, lines, landing, pick) = {
            let store = self.store.borrow();
            let Some(com) = store.community(&community) else {
                return;
            };
            // A private channel this account can't read isn't offered, unless it's the one chosen.
            let pick = com
                .channels
                .iter()
                .filter(|ch| !ch.is_voice() && (ch.readable || com.system_channel.as_ref() == Some(&ch.channel_id)))
                .map(|ch| crate::commsettings::PickChannel {
                    id: kit::interned(&ch.channel_id),
                    name: kit::interned(&if ch.name.is_empty() { t::community_private_channel().to_string() } else { ch.name.clone() }),
                    private: ch.private,
                    chat: ch.view.is_empty() || ch.view == "chat",
                })
                .collect::<Vec<_>>();
            (
                com.name.clone(),
                com.description.clone(),
                com.relays.clone(),
                com.voice_relays.clone(),
                com.system_channel.clone(),
                com.landing_channel.clone(),
                pick,
            )
        };
        let caps: HashSet<String> = if self.live {
            backend::community::capabilities(&community)
        } else {
            ["manage_metadata", "ban", "manage_roles", "view_audit_log"]
                .map(String::from)
                .into()
        };
        let look = || crate::composer::Look {
            size: px(15.),
            line_height: px(18.),
            weight: FontWeight::MEDIUM,
            ..kit::field_look()
        };
        let field = |placeholder: &str, text: &str, max: usize, cx: &mut Context<Self>| {
            cx.new(|cx| {
                let mut t = TextInput::new(placeholder.to_string(), cx)
                    .with_look(look())
                    .max_chars(max)
                    .keep_on_submit();
                t.set_text(text, cx);
                t
            })
        };
        let search = cx.new(|cx| {
            TextInput::new(t::search(), cx).with_look(crate::composer::Look {
                size: px(14.),
                line_height: px(17.),
                weight: FontWeight::NORMAL,
                placeholder: c(0xb2b2b2),
                ..kit::field_look()
            })
        });
        let name_in = field(&t::community_name_placeholder(), &name, crate::commsettings::NAME_MAX, cx);
        let description_in = cx.new(|cx| {
            let mut t = TextInput::new(t::community_description_placeholder(), cx)
                .with_look(crate::composer::Look {
                    size: px(15.),
                    line_height: px(22.5),
                    weight: FontWeight::NORMAL,
                    ..kit::field_look()
                })
                .multiline(px(114.))
                .max_chars(crate::commsettings::DESCRIPTION_MAX);
            t.set_text(&description, cx);
            t
        });
        let add_look = || crate::composer::Look {
            size: px(14.),
            line_height: px(17.),
            weight: FontWeight::MEDIUM,
            placeholder: c(0x5c5c5c),
            ..kit::field_look()
        };
        let relay_in = cx.new(|cx| {
            TextInput::new("wss://relay.example.com", cx)
                .with_look(add_look())
                .max_chars(256)
                .keep_on_submit()
        });
        let voice_in = cx.new(|cx| {
            TextInput::new("https://relay.example.com", cx)
                .with_look(add_look())
                .max_chars(256)
                .keep_on_submit()
        });
        let audit_query = cx.new(|cx| {
            TextInput::new(t::search(), cx).with_look(crate::composer::Look {
                size: px(16.),
                line_height: px(19.),
                weight: FontWeight::MEDIUM,
                placeholder: white_a(0.6),
                ..kit::field_look()
            })
        });
        let ban_query = cx.new(|cx| {
            TextInput::new(t::search(), cx).with_look(crate::composer::Look {
                size: px(16.),
                line_height: px(19.),
                weight: FontWeight::MEDIUM,
                placeholder: white_a(0.6),
                ..kit::field_look()
            })
        });
        let role_name = field(&t::roles_new_name(), "", crate::roles::NAME_MAX, cx);
        let role_query = cx.new(|cx| {
            TextInput::new(t::search(), cx).with_look(crate::composer::Look {
                size: px(16.),
                line_height: px(19.),
                weight: FontWeight::MEDIUM,
                placeholder: white_a(0.6),
                ..kit::field_look()
            })
        });
        for input in [
            &search,
            &name_in,
            &description_in,
            &relay_in,
            &voice_in,
            &ban_query,
            &audit_query,
            &role_name,
            &role_query,
        ] {
            cx.subscribe(input, |app, _, _: &crate::composer::InputChanged, cx| {
                if let Some(m) = app.comm_settings.as_mut() {
                    m.relay_error = None;
                    m.voice_error = None;
                }
                cx.notify()
            })
            .detach();
            cx.subscribe_in(input, window, |app, _, _: &CancelInput, window, cx| {
                app.on_comm_settings(crate::commsettings::Act::Close, window, cx)
            })
            .detach();
        }
        cx.subscribe_in(&relay_in, window, |app, _, _: &SendText, window, cx| {
            app.on_comm_settings(crate::commsettings::Act::AddRelay, window, cx)
        })
        .detach();
        cx.subscribe_in(&voice_in, window, |app, _, _: &SendText, window, cx| {
            app.on_comm_settings(crate::commsettings::Act::AddVoice, window, cx)
        })
        .detach();
        let bans = if self.live {
            backend::community::banned(&community)
        } else {
            self.store
                .borrow()
                .profiles
                .values()
                .filter(|p| &*p.name == "frank" || &*p.name == "heidi" || p.name.starts_with("banned-"))
                .map(|p| p.id.to_string())
                .collect()
        };
        self.comm_settings = Some(crate::commsettings::CommSettings {
            community,
            section,
            anchor: None,
            search,
            scroll: gpui::ScrollHandle::new(),
            caps,
            saved: crate::commsettings::Saved {
                name,
                description,
                relays: relays.clone(),
                voice: voice.clone(),
                lines: lines.clone(),
                landing: landing.clone(),
            },
            name: name_in,
            description: description_in,
            relays,
            voice,
            lines,
            landing,
            pick,
            open_select: None,
            relay_input: relay_in,
            voice_input: voice_in,
            relay_edit: None,
            relay_error: None,
            voice_error: None,
            bans,
            ban_query,
            ban_sel: HashSet::new(),
            unbanning: false,
            audit: crate::commsettings::Audit {
                action: "all",
                shown: crate::commsettings::AUDIT_PAGE,
                ..Default::default()
            },
            audit_query,
            advanced: self.advanced(),
            report: None,
            roles: Default::default(),
            role_name,
            role_query,
            role_hex: None,
            saving: false,
            progress: None,
            icon_pick: None,
            icon_removed: false,
            banner_pick: None,
            banner_removed: false,
            warn_until: None,
        });
        if section == "audit" {
            self.load_audit(cx);
        }
        if section == "roles" {
            self.load_roles(None, cx);
        }
        cx.notify();
    }

    /// The roles view, and the members the editor can hand a role to; `reopen` reopens that
    /// role (or `everyone`) once the fresh view lands.
    fn load_roles(&mut self, reopen: Option<String>, cx: &mut Context<Self>) {
        let Some(m) = self.comm_settings.as_mut() else {
            return;
        };
        m.roles.loaded = true;
        let id = m.community.clone();
        let (view, members) = if self.live {
            (backend::community::roles_view(&id).ok(), None)
        } else {
            let store = self.store.borrow();
            (
                store.fixture_roles.clone(),
                store.community(&id).map(|c| c.members.clone()),
            )
        };
        if let Some(view) = view {
            m.roles.view = Some(view);
        }
        m.roles.order = None;
        if let Some(members) = members {
            m.roles.members = members;
        }
        if let Some(key) = reopen {
            if m.roles.edit.is_some() {
                self.edit_role(Some(key), cx);
            }
        }
        if self.live {
            let rx = backend::run(async move { backend::community::members(id.clone()).await });
            cx.spawn(async move |this, cx| {
                let Ok((members, admins)) = rx.await else {
                    return;
                };
                this.update(cx, |this, cx| {
                    if let Some(m) = this.comm_settings.as_mut() {
                        let mut all = admins;
                        all.extend(
                            members
                                .into_iter()
                                .filter(|n| !all.contains(n))
                                .collect::<Vec<_>>(),
                        );
                        m.roles.members = all;
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
    }

    /// Opens a role in the editor: an id, `everyone`, None for a new role, or closes it.
    fn edit_role(&mut self, key: Option<String>, cx: &mut Context<Self>) {
        use crate::roles::{Draft, Edit, role_of};
        let Some(m) = self.comm_settings.as_mut() else {
            return;
        };
        let edit = match key.as_deref() {
            Some("everyone") => {
                let perms = m
                    .roles
                    .view
                    .as_ref()
                    .map(|v| crate::roles::num(&v["everyone"]))
                    .unwrap_or(0);
                let d = Draft {
                    permissions: perms,
                    ..Default::default()
                };
                Some(Edit {
                    id: Some("everyone".into()),
                    everyone: true,
                    draft: d.clone(),
                    base: d,
                })
            }
            Some(id) => m.roles.find(id).map(|r| {
                let d = role_of(r);
                Edit {
                    id: Some(id.to_string()),
                    everyone: false,
                    draft: d.clone(),
                    base: d,
                }
            }),
            None => {
                let d = Draft {
                    name: t::roles_new_name().into(),
                    ..Default::default()
                };
                // Untouched, a new role is nothing to save: backing out of it asks nothing.
                Some(Edit {
                    id: None,
                    everyone: false,
                    draft: d.clone(),
                    base: d,
                })
            }
        };
        let name = edit
            .as_ref()
            .map(|e| e.draft.name.clone())
            .unwrap_or_default();
        m.role_name.update(cx, |t, cx| t.set_text(&name, cx));
        m.role_query.update(cx, |t, cx| t.set_text("", cx));
        m.roles.edit = edit;
        m.roles.adding = false;
        m.roles.pick.clear();
        m.roles.custom = false;
        m.roles.access_open = false;
        m.role_hex = None;
        m.anchor = None;
        m.scroll.set_offset(gpui::point(px(0.), px(0.)));
    }

    fn on_role(&mut self, act: crate::roles::Act, window: &mut Window, cx: &mut Context<Self>) {
        use crate::roles::Act;
        let Some(m) = self.comm_settings.as_mut() else {
            return;
        };
        match act {
            Act::Open(id) => self.edit_role(Some(id), cx),
            Act::New => self.edit_role(None, cx),
            Act::Everyone => self.edit_role(Some("everyone".into()), cx),
            Act::Back => {
                if m.roles_dirty(cx) && m.roles.edit.is_some() {
                    m.warn_until =
                        Some(web_time::Instant::now() + std::time::Duration::from_millis(2600));
                } else {
                    self.edit_role(Some(String::new()), cx);
                }
            }
            Act::Color(color) => {
                if let Some(e) = m.roles.edit.as_mut() {
                    e.draft.color = color;
                }
            }
            Act::Custom => {
                m.roles.custom = !m.roles.custom;
                if m.roles.custom && m.role_hex.is_none() {
                    let color = m
                        .roles
                        .edit
                        .as_ref()
                        .map(|e| e.draft.color)
                        .filter(|c| *c != 0)
                        .unwrap_or(0x99aab5);
                    let input = cx.new(|cx| {
                        let mut t = TextInput::new("#99aab5", cx)
                            .with_look(crate::composer::Look {
                                size: px(14.),
                                line_height: px(17.),
                                weight: FontWeight::MEDIUM,
                                placeholder: c(0x5c5c5c),
                                ..kit::field_look()
                            })
                            .max_chars(7)
                            .keep_on_submit();
                        t.set_text(&format!("#{color:06x}"), cx);
                        t
                    });
                    cx.subscribe(
                        &input,
                        |app, input, _: &crate::composer::InputChanged, cx| {
                            let Some(color) = crate::roles::parse_hex(input.read(cx).text()) else {
                                return;
                            };
                            if let Some(e) = app
                                .comm_settings
                                .as_mut()
                                .and_then(|m| m.roles.edit.as_mut())
                            {
                                e.draft.color = color;
                            }
                            cx.notify();
                        },
                    )
                    .detach();
                    window.focus(&input.focus_handle(cx), cx);
                    m.role_hex = Some(input);
                }
            }
            Act::Perm(bit) => {
                let mask = 1u64 << bit;
                if m.roles.can_toggle(mask) {
                    if let Some(e) = m.roles.edit.as_mut() {
                        e.draft.permissions ^= mask;
                    }
                }
            }
            Act::Display => {
                if m.roles.editable() {
                    if let Some(e) = m.roles.edit.as_mut() {
                        e.draft.display = !e.draft.display;
                    }
                }
            }
            Act::Mentionable => {
                if m.roles.editable() {
                    if let Some(e) = m.roles.edit.as_mut() {
                        e.draft.mentionable = !e.draft.mentionable;
                    }
                }
            }
            Act::Move { id, to, before } => {
                let mut ids: Vec<String> = m
                    .roles
                    .rows()
                    .iter()
                    .filter_map(|r| r["role_id"].as_str().map(String::from))
                    .filter(|r| *r != id)
                    .collect();
                if let Some(mut at) = ids.iter().position(|r| *r == to) {
                    if !before {
                        at += 1;
                    }
                    ids.insert(at, id);
                    m.roles.order = (ids != m.roles.published_order()).then_some(ids);
                }
            }
            Act::Adding(on) => {
                m.roles.adding = on;
                m.roles.pick.clear();
                m.role_query.update(cx, |t, cx| t.set_text("", cx));
            }
            Act::Pick(npub) => {
                if !m.roles.pick.remove(&npub) {
                    m.roles.pick.insert(npub);
                }
            }
            Act::AddPicked => {
                let add: Vec<String> = m.roles.pick.iter().cloned().collect();
                self.set_role_holders(add, Vec::new(), cx);
            }
            Act::Remove(npub) => self.set_role_holders(Vec::new(), vec![npub], cx),
            Act::Delete => {
                let Some(role) = m
                    .roles
                    .edit
                    .as_ref()
                    .and_then(|e| e.id.clone())
                    .and_then(|id| m.roles.find(&id).cloned())
                else {
                    return;
                };
                let name = role["name"].as_str().filter(|n| !n.is_empty()).map_or_else(|| t::roles_this_role().to_string(), kit::escape);
                let held = role["holders"].as_array().map(Vec::len).unwrap_or(0);
                let mut popup = kit::Popup::notice(t::roles_delete_title());
                popup.text = Some(t::roles_delete_text(held, name));
                popup.confirm = t::msg_delete();
                popup.cancel = Some(t::dialog_cancel());
                self.popup = Some((
                    popup,
                    PopupAct::DeleteRole(role["role_id"].as_str().unwrap_or("").to_string()),
                ));
            }
            Act::Activate => {
                let mut popup = kit::Popup::notice(t::roles_switch_title());
                popup.text = Some(t::roles_switch_text());
                popup.confirm = t::roles_switch();
                popup.cancel = Some(t::dialog_cancel());
                self.popup = Some((popup, PopupAct::ActivateRoles));
            }
            Act::AccessOpen => m.roles.access_open = !m.roles.access_open,
            Act::Access(v) => {
                m.roles.access_open = false;
                if let Some(e) = m.roles.edit.as_mut() {
                    e.draft.channel_id = (!v.is_empty()).then(|| v.to_string());
                }
            }
        }
        cx.notify();
    }

    fn save_roles(&mut self, cx: &mut Context<Self>) {
        use backend::community::{RoleSave, RoleWrite};
        let Some(m) = self.comm_settings.as_mut() else {
            return;
        };
        let name = m.role_name.read(cx).text().trim().to_string();
        let edit_dirty = m.roles.edit_dirty(&name);
        let mut save = RoleSave {
            order: m.roles.order.clone(),
            everyone: None,
            role: None,
        };
        let mut reopen = None;
        if let Some(e) = m.roles.edit.as_ref().filter(|_| edit_dirty) {
            if e.everyone {
                save.everyone = Some(e.draft.permissions.to_string());
                reopen = Some("everyone".to_string());
            } else {
                if name.is_empty() {
                    self.show_toast(&t::roles_name_required(), cx);
                    return;
                }
                save.role = Some(RoleWrite {
                    id: e.id.clone(),
                    name: name.clone(),
                    color: e.draft.color,
                    permissions: e.draft.permissions.to_string(),
                    channel_id: e.draft.channel_id.clone(),
                    display: e.draft.display,
                    mentionable: e.draft.mentionable,
                });
            }
        } else {
            reopen = m.roles.edit.as_ref().and_then(|e| e.id.clone());
        }
        if !self.live {
            if let Some(view) = m.roles.view.as_mut() {
                if let Some(order) = &save.order {
                    let mut roles = view["roles"].as_array().cloned().unwrap_or_default();
                    roles.sort_by_key(|r| {
                        order
                            .iter()
                            .position(|id| r["role_id"].as_str() == Some(id))
                            .unwrap_or(usize::MAX)
                    });
                    view["roles"] = roles.into();
                }
                if let Some(p) = &save.everyone {
                    view["everyone"] = p.clone().into();
                }
                if let Some(w) = &save.role {
                    let id = w.id.clone().unwrap_or_else(|| {
                        format!(
                            "{:064x}",
                            view["roles"].as_array().map(Vec::len).unwrap_or(0) + 10
                        )
                    });
                    let fresh = serde_json::json!({"role_id": id, "name": w.name, "color": w.color, "permissions": w.permissions, "channel_id": w.channel_id, "display": w.display, "mentionable": w.mentionable, "manageable": true, "holders": []});
                    let roles = view["roles"].as_array_mut().unwrap();
                    match roles
                        .iter_mut()
                        .find(|r| r["role_id"].as_str() == Some(id.as_str()))
                    {
                        Some(r) => {
                            let holders = r["holders"].take();
                            *r = fresh;
                            r["holders"] = holders;
                        }
                        None => roles.push(fresh),
                    }
                    reopen = Some(id);
                }
            }
            m.roles.order = None;
            if let Some(key) = reopen {
                self.edit_role(Some(key), cx);
            }
            return;
        }
        m.saving = true;
        let id = m.community.clone();
        let rx = backend::run(backend::community::save_roles(id.clone(), save));
        cx.spawn(async move |this, cx| {
            let res = rx.await.unwrap_or_else(|_| Err(t::save_failed().into()));
            this.update(cx, |this, cx| {
                if let Some(m) = this.comm_settings.as_mut().filter(|m| m.community == id) {
                    m.saving = false;
                }
                match res {
                    Ok(made) => this.load_roles(made.or(reopen), cx),
                    Err(e) => this.show_toast(&e, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Deletes `role_id`, or (`delete` false) moves the community to the new roles.
    fn role_op(&mut self, delete: bool, role_id: String, cx: &mut Context<Self>) {
        let Some(m) = self.comm_settings.as_mut() else {
            return;
        };
        if !self.live {
            if let Some(view) = m.roles.view.as_mut() {
                if delete {
                    view["roles"]
                        .as_array_mut()
                        .map(|a| a.retain(|r| r["role_id"].as_str() != Some(role_id.as_str())));
                } else {
                    view["activated"] = true.into();
                }
            }
            if delete {
                self.edit_role(Some(String::new()), cx);
            }
            cx.notify();
            return;
        }
        m.roles.busy = true;
        let id = m.community.clone();
        let everyone = m
            .roles
            .view
            .as_ref()
            .map(|v| crate::roles::num(&v["everyone_default"]).to_string())
            .unwrap_or_else(|| "0".into());
        let rx = if delete {
            backend::run(backend::community::delete_role(id.clone(), role_id))
        } else {
            backend::run(backend::community::activate_roles(id.clone(), everyone))
        };
        cx.spawn(async move |this, cx| {
            let res = rx
                .await
                .unwrap_or_else(|_| Err(t::roles_change_failed().into()));
            this.update(cx, |this, cx| {
                if let Some(m) = this.comm_settings.as_mut().filter(|m| m.community == id) {
                    m.roles.busy = false;
                }
                match res {
                    Ok(()) => {
                        if delete {
                            this.edit_role(Some(String::new()), cx);
                        }
                        this.load_roles(None, cx);
                    }
                    Err(e) => this.show_toast(&e, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn set_role_holders(&mut self, add: Vec<String>, remove: Vec<String>, cx: &mut Context<Self>) {
        let Some(m) = self.comm_settings.as_mut() else {
            return;
        };
        let Some(role_id) = m.roles.edit.as_ref().and_then(|e| e.id.clone()) else {
            return;
        };
        if m.roles.busy || (add.is_empty() && remove.is_empty()) {
            return;
        }
        if !self.live {
            if let Some(view) = m.roles.view.as_mut() {
                for r in view["roles"]
                    .as_array_mut()
                    .into_iter()
                    .flatten()
                    .filter(|r| r["role_id"].as_str() == Some(role_id.as_str()))
                {
                    let holders = r["holders"].as_array_mut().unwrap();
                    holders.retain(|h| !remove.iter().any(|n| h.as_str() == Some(n)));
                    holders.extend(add.iter().map(|n| serde_json::Value::from(n.clone())));
                }
            }
            m.roles.adding = false;
            m.roles.pick.clear();
            return;
        }
        let held: Vec<(String, Vec<String>)> = add
            .iter()
            .chain(&remove)
            .map(|n| {
                let roles = m
                    .roles
                    .view
                    .as_ref()
                    .and_then(|v| v["roles"].as_array())
                    .into_iter()
                    .flatten()
                    .filter(|r| {
                        r["holders"]
                            .as_array()
                            .is_some_and(|h| h.iter().any(|h| h.as_str() == Some(n)))
                    })
                    .filter_map(|r| r["role_id"].as_str().map(String::from))
                    .collect();
                (n.clone(), roles)
            })
            .collect();
        m.roles.busy = true;
        let id = m.community.clone();
        let rx = backend::run(backend::community::set_role_holders(
            id.clone(),
            role_id.clone(),
            held,
            add,
            remove,
        ));
        cx.spawn(async move |this, cx| {
            let res = rx
                .await
                .unwrap_or_else(|_| Err(t::roles_holders_failed().into()));
            this.update(cx, |this, cx| {
                if let Some(m) = this.comm_settings.as_mut().filter(|m| m.community == id) {
                    m.roles.busy = false;
                    m.roles.adding = false;
                    m.roles.pick.clear();
                }
                if let Err(e) = res {
                    this.show_toast(&e, cx);
                }
                this.load_roles(Some(role_id), cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn load_sync_report(&mut self, cx: &mut Context<Self>) {
        let live = self.live;
        let fixture = if live { None } else { self.store.borrow().fixture_sync_report.clone() };
        let Some(m) = self.comm_settings.as_mut() else {
            return;
        };
        if m.report.as_ref().is_some_and(|r| r.loading) {
            return;
        }
        m.report = Some(crate::commsettings::Report { loading: true, ..Default::default() });
        let id = m.community.clone();
        let rx = if live {
            backend::run(backend::community::sync_report(id.clone()))
        } else {
            let (tx, rx) = futures::channel::oneshot::channel();
            let _ = tx.send(sync_report_fixture(fixture));
            rx
        };
        cx.spawn(async move |this, cx| {
            let (control, epoch) = rx.await.unwrap_or_else(|_| (Err(t::community_settings_report_unread().into()), Err(String::new())));
            this.update(cx, |this, cx| {
                let Some(r) = this.comm_settings.as_mut().filter(|m| m.community == id).and_then(|m| m.report.as_mut()) else {
                    return;
                };
                r.loading = false;
                if let (Err(e), Err(_)) = (&control, &epoch) {
                    r.error = Some(e.clone());
                } else {
                    let side = |v: Result<serde_json::Value, String>| v.unwrap_or_else(|e| serde_json::json!({ "error": e }));
                    let data = serde_json::json!({
                        "client": std::env::consts::OS,
                        "version": env!("CARGO_PKG_VERSION"),
                        "at": chrono::DateTime::from_timestamp_millis(vector_core::clock::now_ms() as i64).unwrap_or_default().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                        "community": id.chars().take(12).collect::<String>(),
                        "control": side(control),
                        "epoch": side(epoch),
                    });
                    let mut out = Vec::new();
                    let mut ser = serde_json::Serializer::with_formatter(&mut out, serde_json::ser::PrettyFormatter::with_indent(b" "));
                    let _ = serde::Serialize::serialize(&data, &mut ser);
                    r.text = String::from_utf8(out).unwrap_or_default().into();
                    r.data = Some(data);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn load_audit(&mut self, cx: &mut Context<Self>) {
        let Some(m) = self.comm_settings.as_mut() else {
            return;
        };
        if m.audit.loading {
            return;
        }
        m.audit.loaded = true;
        if !self.live {
            let log = self
                .store
                .borrow()
                .fixture_audit
                .clone()
                .unwrap_or_default();
            m.audit.entries = log["entries"].as_array().cloned().unwrap_or_default();
            m.audit.compacted = log["compacted"].as_bool().unwrap_or(false);
            return;
        }
        m.audit.loading = true;
        let id = m.community.clone();
        let rx = backend::run(backend::community::audit_log(id.clone()));
        cx.spawn(async move |this, cx| {
            let res = rx
                .await
                .unwrap_or_else(|_| Err(t::community_settings_audit_unread().into()));
            this.update(cx, |this, cx| {
                let Some(m) = this.comm_settings.as_mut().filter(|m| m.community == id) else {
                    return;
                };
                m.audit.loading = false;
                match res {
                    Ok(log) => {
                        m.audit.entries = log["entries"].as_array().cloned().unwrap_or_default();
                        m.audit.compacted = log["compacted"].as_bool().unwrap_or(false);
                        m.audit.error = None;
                    }
                    Err(e) => m.audit.error = Some(e),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn on_comm_settings(
        &mut self,
        act: crate::commsettings::Act,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::commsettings::{Act, RELAYS_MAX, relay_address, voice_address};
        let Some(m) = self.comm_settings.as_mut() else {
            return;
        };
        match act {
            Act::ExplainAuth => self.notice(
                &t::community_settings_auth_title(),
                t::community_settings_auth_text().into(),
                cx,
            ),
            Act::PickIcon => self.pick_comm_image(false, window, cx),
            Act::PickBanner => self.pick_comm_image(true, window, cx),
            Act::RemoveIcon => {
                m.icon_pick = None;
                m.icon_removed = self.store.borrow().icon(&m.community).is_some();
            }
            Act::RemoveBanner => {
                m.banner_pick = None;
                m.banner_removed = self.store.borrow().banner(&m.community).is_some();
            }
            Act::Close if m.report.is_some() => m.report = None,
            Act::Close => {
                if m.saving || m.unbanning {
                    return;
                }
                if m.dirty(cx) {
                    m.warn_until =
                        Some(web_time::Instant::now() + std::time::Duration::from_millis(2600));
                    cx.spawn(async move |this, cx| {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(2700))
                            .await;
                        this.update(cx, |_, cx| cx.notify()).ok();
                    })
                    .detach();
                } else {
                    self.fades.comm_settings.close(self.comm_settings.take());
                }
            }
            Act::Section(id) => {
                if m.section != id {
                    m.section = id;
                    m.anchor = None;
                    m.ban_sel.clear();
                    m.scroll.set_offset(gpui::point(px(0.), px(0.)));
                }
            }
            Act::Anchor(section, anchor) => {
                let switched = m.section != section;
                if switched {
                    m.section = section;
                    m.ban_sel.clear();
                    m.scroll.set_offset(gpui::point(px(0.), px(0.)));
                }
                m.anchor = Some(anchor);
                let ix = m
                    .sections()
                    .iter()
                    .find(|s| s.id == section)
                    .and_then(|s| s.anchors.iter().position(|a| a.id == anchor))
                    .unwrap_or(0);
                let jump = move |m: &crate::commsettings::CommSettings| {
                    let top = if ix == 0 { Some(px(0.)) } else { crate::commsettings::block_top(ix) };
                    if let Some(top) = top {
                        m.scroll.set_offset(gpui::point(px(0.), -top.min(m.scroll.max_offset().y).max(px(0.))));
                    }
                };
                if !switched {
                    jump(m);
                } else if ix > 0 {
                    // The section's blocks have no places until it has laid out once.
                    cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(std::time::Duration::from_millis(48)).await;
                        this.update(cx, |this, cx| {
                            if let Some(m) = this.comm_settings.as_ref().filter(|m| m.section == section && m.anchor == Some(anchor)) {
                                jump(m);
                                cx.notify();
                            }
                        })
                        .ok();
                    })
                    .detach();
                }
            }
            Act::Scrolled => m.anchor = None,
            Act::ClearSearch => m.search.update(cx, |t, cx| t.set_text("", cx)),
            Act::AddRelay => {
                let raw = m.relay_input.read(cx).text().to_string();
                if m.relays.len() >= RELAYS_MAX {
                    m.relay_error = Some(t::community_settings_relays_max(RELAYS_MAX).into());
                } else {
                    match relay_address(&raw, &m.relays, None) {
                        Ok(url) => {
                            m.relays.push(url);
                            m.relay_input.update(cx, |t, cx| t.set_text("", cx));
                            m.relay_error = None;
                        }
                        Err(e) => m.relay_error = (!e.is_empty()).then_some(e),
                    }
                }
            }
            Act::EditRelay(i) => {
                let Some(url) = m.relays.get(i).cloned() else {
                    return;
                };
                let input = cx.new(|cx| {
                    let mut t = TextInput::new("", cx)
                        .with_look(crate::composer::Look {
                            size: px(14.),
                            line_height: px(17.),
                            weight: FontWeight::NORMAL,
                            ..kit::field_look()
                        })
                        .keep_on_submit();
                    t.set_text(&url, cx);
                    t
                });
                cx.subscribe_in(&input, window, |app, _, _: &SendText, window, cx| {
                    app.on_comm_settings(crate::commsettings::Act::CommitEdit, window, cx)
                })
                .detach();
                cx.subscribe_in(&input, window, |app, _, _: &CancelInput, window, cx| {
                    app.on_comm_settings(crate::commsettings::Act::CancelEdit, window, cx)
                })
                .detach();
                cx.subscribe(&input, |app, _, _: &crate::composer::InputChanged, cx| {
                    if let Some(m) = app.comm_settings.as_mut() {
                        m.relay_error = None;
                    }
                    cx.notify()
                })
                .detach();
                window.focus(&input.focus_handle(cx), cx);
                m.relay_edit = Some((i, input));
                m.relay_error = None;
            }
            Act::CommitEdit => {
                let Some((i, input)) = m.relay_edit.take() else {
                    return;
                };
                let raw = input.read(cx).text().to_string();
                match relay_address(&raw, &m.relays, Some(i)) {
                    Ok(url) => {
                        if let Some(slot) = m.relays.get_mut(i) {
                            *slot = url;
                        }
                    }
                    Err(e) if e.is_empty() => {}
                    Err(e) => {
                        m.relay_error = Some(e);
                        m.relay_edit = Some((i, input));
                    }
                }
            }
            Act::CancelEdit => m.relay_edit = None,
            Act::RemoveRelay(i) => {
                if m.relays.len() > 1 && i < m.relays.len() {
                    m.relays.remove(i);
                }
            }
            Act::AddVoice => {
                let raw = m.voice_input.read(cx).text().to_string();
                match voice_address(&raw, &m.voice) {
                    Ok(url) => {
                        m.voice.push(url);
                        m.voice_input.update(cx, |t, cx| t.set_text("", cx));
                        m.voice_error = None;
                    }
                    Err(e) => m.voice_error = (!e.is_empty()).then_some(e),
                }
            }
            Act::RemoveVoice(i) => {
                if i < m.voice.len() {
                    m.voice.remove(i);
                }
            }
            Act::Select(id) => m.open_select = if m.open_select == Some(id) { None } else { Some(id) },
            Act::Lines(v) => {
                m.lines = (!v.is_empty()).then(|| v.to_string());
                m.open_select = None;
            }
            Act::Landing(v) => {
                m.landing = (!v.is_empty()).then(|| v.to_string());
                m.open_select = None;
            }
            Act::Ban(npub) => {
                if !m.ban_sel.remove(&npub) {
                    m.ban_sel.insert(npub);
                }
            }
            Act::BanAll => {
                let rows = crate::commsettings::ban_rows(m, &self.store.borrow(), cx);
                if rows.iter().all(|n| m.ban_sel.contains(n)) {
                    for n in &rows {
                        m.ban_sel.remove(n);
                    }
                } else {
                    m.ban_sel.extend(rows);
                }
            }
            Act::ClearBans => m.ban_sel.clear(),
            Act::Unban => {
                if m.unbanning || m.ban_sel.is_empty() {
                    return;
                }
                let npubs: Vec<String> = m.ban_sel.iter().cloned().collect();
                if !self.live {
                    m.bans.retain(|n| !m.ban_sel.contains(n));
                    m.ban_sel.clear();
                } else {
                    m.unbanning = true;
                    let id = m.community.clone();
                    let rx = backend::run(backend::community::set_banned(
                        id.clone(),
                        npubs.clone(),
                        false,
                    ));
                    cx.spawn(async move |this, cx| {
                        let res = rx.await.unwrap_or_else(|_| Err(t::community_settings_unban_failed().into()));
                        this.update(cx, |this, cx| {
                            if let Some(m) =
                                this.comm_settings.as_mut().filter(|m| m.community == id)
                            {
                                m.unbanning = false;
                                if res.is_ok() {
                                    m.bans.retain(|n| !npubs.contains(n));
                                    m.ban_sel.clear();
                                }
                            }
                            if let Err(e) = res {
                                this.show_toast(&e, cx);
                            }
                            cx.notify();
                        })
                        .ok();
                    })
                    .detach();
                }
            }
            Act::Reset => {
                let (name, description) = (m.saved.name.clone(), m.saved.description.clone());
                m.name.update(cx, |t, cx| t.set_text(&name, cx));
                m.description
                    .update(cx, |t, cx| t.set_text(&description, cx));
                m.relays = m.saved.relays.clone();
                m.voice = m.saved.voice.clone();
                m.lines = m.saved.lines.clone();
                m.landing = m.saved.landing.clone();
                m.open_select = None;
                m.relay_edit = None;
                m.roles.order = None;
                if let Some(e) = m.roles.edit.as_mut() {
                    e.draft = e.base.clone();
                    let name = e.draft.name.clone();
                    m.role_name.update(cx, |t, cx| t.set_text(&name, cx));
                }
                m.roles.custom = false;
                m.role_hex = None;
                m.relay_error = None;
                m.voice_error = None;
                m.warn_until = None;
            }
            Act::Save => self.save_comm_settings(cx),
            Act::Learn => self.open_web("https://docs.iroh.computer/concepts/relays", cx),
            Act::AuditRefresh => self.load_audit(cx),
            Act::SyncReport => self.load_sync_report(cx),
            Act::ReportClose => m.report = None,
            Act::ReportCopy => {
                if let Some(text) = m.report.as_ref().map(|r| r.text.to_string()).filter(|t| !t.is_empty()) {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                    self.toast = Some((t::community_settings_report_copied(), web_time::Instant::now()));
                }
            }
            Act::Role(a) => return self.on_role(a, window, cx),
            Act::AuditToggle(id) => {
                if !m.audit.open.remove(&id) {
                    m.audit.open.insert(id);
                }
            }
            Act::AuditMore => m.audit.shown += crate::commsettings::AUDIT_PAGE,
            Act::AuditFilter => m.audit.filter_open = !m.audit.filter_open,
            Act::AuditPick(v) => {
                m.audit.action = v;
                m.audit.filter_open = false;
                m.audit.shown = crate::commsettings::AUDIT_PAGE;
            }
        }
        if self
            .comm_settings
            .as_ref()
            .is_some_and(|m| m.section == "audit" && !m.audit.loaded)
        {
            self.load_audit(cx);
        }
        if self
            .comm_settings
            .as_ref()
            .is_some_and(|m| m.section == "roles" && !m.roles.loaded)
        {
            self.load_roles(None, cx);
        }
        let _ = window;
        cx.notify();
    }

    fn save_comm_settings(&mut self, cx: &mut Context<Self>) {
        let Some(m) = self.comm_settings.as_mut() else {
            return;
        };
        if m.saving || !m.dirty(cx) {
            return;
        }
        if m.roles_dirty(cx) {
            self.save_roles(cx);
            let Some(m) = self.comm_settings.as_ref() else {
                return;
            };
            if !(m.overview_dirty(cx) || m.relays != m.saved.relays || m.voice != m.saved.voice) {
                return;
            }
        }
        let Some(m) = self.comm_settings.as_mut() else {
            return;
        };
        let name = m.name.read(cx).text().trim().to_string();
        if name.is_empty() {
            return;
        }
        let description = m.description.read(cx).text().trim().to_string();
        let name_change = (name != m.saved.name).then(|| name.clone());
        let description_change = (description != m.saved.description).then(|| description.clone());
        let voice = (m.voice != m.saved.voice).then(|| m.voice.clone());
        let relays = (m.relays != m.saved.relays).then(|| m.relays.clone());
        let lines = (m.lines != m.saved.lines).then(|| m.lines.clone());
        let landing = (m.landing != m.saved.landing).then(|| m.landing.clone());
        let id = m.community.clone();
        m.warn_until = None;
        let icon = m
            .icon_pick
            .as_ref()
            .map(|p| (p.path.clone(), p.crop.clone()));
        let banner = m
            .banner_pick
            .as_ref()
            .map(|p| (p.path.clone(), p.crop.clone()));
        let (icon_removed, banner_removed) = (m.icon_removed, m.banner_removed);
        if !self.live {
            m.saved = crate::commsettings::Saved {
                name,
                description,
                relays: m.relays.clone(),
                voice: m.voice.clone(),
                lines: m.lines.clone(),
                landing: m.landing.clone(),
            };
            m.icon_pick = None;
            m.banner_pick = None;
            m.icon_removed = false;
            m.banner_removed = false;
            return;
        }
        m.saving = true;
        m.progress = None;
        let (tx, mut progress) = futures::channel::mpsc::unbounded::<u8>();
        let rx = backend::run({
            let id = id.clone();
            async move {
                if name_change.is_some() || description_change.is_some() {
                    backend::community::edit_metadata(id.clone(), name_change, description_change)
                        .await?;
                }
                if icon_removed {
                    backend::community::remove_image(id.clone(), false).await?;
                }
                if banner_removed {
                    backend::community::remove_image(id.clone(), true).await?;
                }
                for (banner, pick) in [(false, icon), (true, banner)] {
                    if let Some((path, crop)) = pick {
                        let tx = tx.clone();
                        let _ = tx.unbounded_send(0);
                        backend::community::set_image(id.clone(), path, banner, crop, move |p| {
                            let _ = tx.unbounded_send(p);
                        })
                        .await?;
                    }
                }
                drop(tx);
                let voice = match voice {
                    Some(v) => Some(backend::community::set_voice_relays(id.clone(), v).await?),
                    None => None,
                };
                if let Some(ch) = lines {
                    backend::community::set_system_channel(id.clone(), ch).await?;
                }
                if let Some(ch) = landing {
                    backend::community::set_landing_channel(id.clone(), ch).await?;
                }
                Ok::<_, String>(voice)
            }
        });
        cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while let Some(p) = progress.next().await {
                let ok = this
                    .update(cx, |this, cx| {
                        if let Some(m) = this.comm_settings.as_mut() {
                            m.progress = Some(p);
                        }
                        cx.notify();
                    })
                    .is_ok();
                if !ok {
                    break;
                }
            }
            let res = rx.await.unwrap_or_else(|_| Err(t::save_failed().into()));
            this.update(cx, |this, cx| {
                let art = this.comm_settings.as_ref().is_some_and(|m| {
                    m.icon_pick.is_some()
                        || m.banner_pick.is_some()
                        || m.icon_removed
                        || m.banner_removed
                });
                if art {
                    this.resolve_art(Some(id.clone()), cx);
                }
                let live = this.comm_settings.as_mut().filter(|m| m.community == id);
                match res {
                    Ok(voice) => {
                        if let Some(m) = live {
                            m.saving = false;
                            m.progress = None;
                            m.icon_pick = None;
                            m.banner_pick = None;
                            m.icon_removed = false;
                            m.banner_removed = false;
                            if let Some(v) = voice {
                                m.voice = v;
                            }
                            m.saved = crate::commsettings::Saved {
                                name: m.name.read(cx).text().trim().to_string(),
                                description: m.description.read(cx).text().trim().to_string(),
                                relays: m.saved.relays.clone(),
                                voice: m.voice.clone(),
                                lines: m.lines.clone(),
                                landing: m.landing.clone(),
                            };
                        }
                        this.reload_communities(cx);
                        if let Some(r) = relays {
                            this.check_relays(id.clone(), r, cx);
                        }
                    }
                    Err(e) => {
                        if let Some(m) = live {
                            m.saving = false;
                            m.progress = None;
                        }
                        this.show_toast(&e, cx);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// `csMoveRelays`, first half: check the new relays. One that can't hold a Community stops
    /// the move; a throttling or single-network one waits on a yes.
    fn check_relays(&mut self, id: String, relays: Vec<String>, cx: &mut Context<Self>) {
        self.set_relay_saving(true);
        self.rekey = Some(crate::rekey::Rekey::new(t::community_settings_relays_checking()));
        let rx = backend::run(backend::community::check_relays(id.clone(), relays.clone()));
        cx.spawn(async move |this, cx| {
            let res = rx.await.unwrap_or_else(|_| Err(t::save_failed().into()));
            this.update(cx, |this, cx| {
                this.rekey = None;
                this.set_relay_saving(false);
                cx.notify();
                let checks = match res {
                    Ok(c) => c,
                    Err(e) => return this.show_toast(&e, cx),
                };
                if let Some(bad) = checks.iter().find(|c| !c.ok) {
                    let mut popup = kit::Popup::notice(t::community_settings_relay_refused());
                    let why = bad.reason.clone().unwrap_or_else(|| t::community_settings_relay_cant_hold(bad.relay.as_str()).into());
                    popup.text = Some(kit::escape(&crate::coretext::say(&why)).into());
                    this.popup = Some((popup, PopupAct::Notice));
                    return;
                }
                let cautions = relay_cautions(&checks, &relays);
                if cautions.is_empty() {
                    return this.move_relays(id, relays, cx);
                }
                let mut popup = kit::Popup::notice(t::community_settings_move_title());
                popup.text = Some(t::community_settings_move_text(cautions.join("<br><br>")));
                popup.confirm = t::community_settings_move_anyway();
                popup.cancel = Some(t::dialog_cancel());
                this.popup = Some((popup, PopupAct::MoveRelays { id, relays }));
            })
            .ok();
        })
        .detach();
    }

    /// `csMoveRelays`, second half: give the new relays the whole Community, then announce it.
    fn move_relays(&mut self, id: String, relays: Vec<String>, cx: &mut Context<Self>) {
        self.set_relay_saving(true);
        self.rekey = Some(crate::rekey::Rekey::new(t::community_settings_moving()));
        cx.notify();
        let rx = backend::run(backend::community::move_relays(id.clone(), relays));
        cx.spawn(async move |this, cx| {
            let res = rx.await.unwrap_or_else(|_| Err(t::save_failed().into()));
            let ok = res.is_ok();
            this.update(cx, |this, cx| {
                if ok && let Some(r) = this.rekey.as_mut() {
                    r.set(100., Some(t::community_settings_moved().into()));
                }
                cx.notify();
            })
            .ok();
            if ok {
                cx.background_executor().timer(std::time::Duration::from_millis(700)).await;
            }
            this.update(cx, |this, cx| {
                this.rekey = None;
                this.set_relay_saving(false);
                cx.notify();
                match res {
                    Ok((moved, warnings)) => {
                        if let Some(m) = this.comm_settings.as_mut().filter(|m| m.community == id) {
                            m.relays = moved.clone();
                            m.saved.relays = moved;
                        }
                        this.reload_communities(cx);
                        if !warnings.is_empty() {
                            let mut popup = kit::Popup::notice(t::community_settings_moved_gaps());
                            popup.text = Some(warnings.iter().map(|w| kit::escape(w)).collect::<Vec<_>>().join("<br><br>").into());
                            this.popup = Some((popup, PopupAct::Notice));
                        }
                    }
                    Err(e) => this.show_toast(&e, cx),
                }
            })
            .ok();
        })
        .detach();
    }

    fn set_relay_saving(&mut self, on: bool) {
        if let Some(m) = self.comm_settings.as_mut() {
            m.saving = on;
        }
    }

    /// `promptCommunityNickname`: yours, or a member's beneath you.
    fn ask_community_nickname(
        &mut self,
        community: String,
        npub: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (title, own, current) = {
            let store = self.store.borrow();
            let mine = npub == store.my_npub;
            let p = store.profiles.get(npub.as_str());
            let own = p
                .map(|p| {
                    if !p.name.is_empty() {
                        p.name.clone()
                    } else {
                        p.display_name.clone()
                    }
                })
                .unwrap_or_default();
            let current = store
                .nicknames
                .get(&community)
                .and_then(|n| n.get(&npub))
                .cloned()
                .unwrap_or_default();
            let title = if mine { t::community_nickname_title() } else { t::community_nickname_title_other(store.name(&npub)) };
            (title, (own, mine), current)
        };
        let (own, mine) = own;
        let placeholder = if own.is_empty() { t::community_nickname_placeholder().to_string() } else { own };
        let input = cx.new(|cx| {
            let mut t = TextInput::new(placeholder, cx)
                .with_look(kit::field_look())
                .keep_on_submit()
                .submit_empty();
            t.set_text(&current, cx);
            t
        });
        cx.subscribe_in(&input, window, |app, _, _: &SendText, window, cx| {
            app.answer_popup(true, window, cx)
        })
        .detach();
        cx.subscribe_in(&input, window, |app, _, _: &CancelInput, window, cx| {
            app.answer_popup(false, window, cx)
        })
        .detach();
        window.focus(&input.focus_handle(cx), cx);
        let mut popup = kit::Popup::notice(title);
        popup.icon = None;
        popup.text = Some(if mine { t::community_nickname_text_mine() } else { t::community_nickname_text_theirs() });
        popup.confirm = t::dialog_save();
        popup.cancel = Some(t::dialog_cancel());
        popup.input = Some(input);
        self.popup = Some((popup, PopupAct::CommunityNickname { community, npub }));
        cx.notify();
    }

    fn set_community_nickname(
        &mut self,
        community: String,
        npub: String,
        nick: String,
        cx: &mut Context<Self>,
    ) {
        if !self.live {
            let mut store = self.store.borrow_mut();
            let named = store.nicknames.edit().entry(community).or_default();
            if nick.is_empty() {
                named.remove(&npub);
            } else {
                named.insert(npub, nick);
            }
            cx.notify();
            return;
        }
        let rx = backend::run(backend::community::set_nickname(
            community.clone(),
            npub,
            nick,
        ));
        cx.spawn(async move |this, cx| {
            let res = rx
                .await
                .unwrap_or_else(|_| Err(t::community_nickname_failed().into()));
            this.update(cx, |this, cx| {
                match res {
                    Ok(()) => {
                        let named = backend::community::nicknames(&community);
                        this.store.borrow_mut().nicknames.edit().insert(community, named);
                    }
                    Err(e) => this.show_toast(&e, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn on_invite(&mut self, act: crate::invite::Act, window: &mut Window, cx: &mut Context<Self>) {
        use crate::invite::Act;
        let Some(m) = self.invite.as_mut() else {
            return;
        };
        match act {
            Act::Close => {
                if !m.busy {
                    self.invite = None;
                }
            }
            Act::Expand => m.expanded = true,
            Act::Copy(token) => {
                let Some(url) = m
                    .links
                    .iter()
                    .find(|l| l.token == token)
                    .map(|l| l.url.clone())
                else {
                    return;
                };
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(url));
                m.copied = Some(token.clone());
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(1200))
                        .await;
                    this.update(cx, |this, cx| {
                        if let Some(m) = this
                            .invite
                            .as_mut()
                            .filter(|m| m.copied.as_deref() == Some(token.as_str()))
                        {
                            m.copied = None;
                            cx.notify();
                        }
                    })
                    .ok();
                })
                .detach();
            }
            Act::Create => {
                if m.busy {
                    return;
                }
                if m.public {
                    self.ask_invite_label(window, cx);
                } else {
                    let mut popup = kit::Popup::notice(t::invite_public_title());
                    popup.text = Some(t::invite_public_text());
                    popup.confirm = t::invite_public_confirm();
                    popup.cancel = Some(t::dialog_cancel());
                    self.popup = Some((popup, PopupAct::InvitePublic));
                }
            }
            Act::Revoke(token) => {
                if m.busy {
                    return;
                }
                let others: usize = m.others.iter().map(|o| o.1).sum();
                if m.links.len() == 1 && others == 0 {
                    let mut popup = kit::Popup::notice(t::invite_private_title());
                    popup.text = Some(t::invite_private_text());
                    popup.confirm = t::invite_private_confirm();
                    popup.cancel = Some(t::dialog_cancel());
                    self.popup = Some((popup, PopupAct::InvitePrivate { token }));
                } else {
                    self.revoke_invite_link(token, false, cx);
                }
            }
            Act::Toggle(npub) => {
                if !m.busy && !m.picked.remove(&npub) {
                    if self.live && !self.store.borrow().profiles.contains_key(npub.as_str()) {
                        let n = npub.clone();
                        let _ = backend::run(async move {
                            vector_core::profile::sync::load_profile(n, &sync::ProfileHandler).await
                        });
                    }
                    m.picked.insert(npub);
                }
            }
            Act::Cta => {
                if m.busy {
                    return;
                }
                if m.picked.is_empty() {
                    self.invite = None;
                    return cx.notify();
                }
                let targets: Vec<String> = m.picked.iter().cloned().collect();
                let count = targets.len();
                m.busy = true;
                m.status = Some((t::invite_sending(count).into(), false));
                let id = m.community.clone();
                let live = self.live;
                let rx = backend::run(async move {
                    let mut ok = 0usize;
                    for npub in targets {
                        if !live || backend::community::invite(id.clone(), npub).await.is_ok() {
                            ok += 1;
                        }
                    }
                    ok
                });
                cx.spawn(async move |this, cx| {
                    let Ok(ok) = rx.await else { return };
                    this.update(cx, |this, cx| {
                        let Some(m) = this.invite.as_mut() else {
                            return;
                        };
                        m.busy = false;
                        let fail = count - ok;
                        if fail == 0 {
                            let done: String = t::invite_sent(ok).into();
                            m.status = Some((done.clone(), false));
                            m.picked.clear();
                            m.filter.update(cx, |t, cx| t.set_text("", cx));
                            cx.spawn(async move |this, cx| {
                                cx.background_executor()
                                    .timer(std::time::Duration::from_secs(3))
                                    .await;
                                this.update(cx, |this, cx| {
                                    if let Some(m) = this.invite.as_mut().filter(|m| {
                                        m.status
                                            .as_ref()
                                            .is_some_and(|s| !s.1 && s.0 == done)
                                    }) {
                                        m.status = None;
                                        cx.notify();
                                    }
                                })
                                .ok();
                            })
                            .detach();
                        } else {
                            m.status = Some((t::invite_partial(fail, ok).into(), ok == 0));
                        }
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
        }
        cx.notify();
    }

    /// Looks up the invite links in the open chat, once per change to it.
    fn fetch_packs(&mut self, naddrs: Vec<String>, cx: &mut Context<Self>) {
        for naddr in naddrs {
            if !self.live {
                let res = self
                    .store
                    .borrow()
                    .fixture_packs
                    .get(&naddr)
                    .cloned()
                    .ok_or_else(|| "Pack not found on any relay".to_string()); // i18n-exempt: fixture
                self.media.borrow_mut().packs.settle(&naddr, res);
                cx.notify();
                continue;
            }
            let n = naddr.clone();
            let rx =
                backend::run(
                    async move { vector_core::emoji_packs::fetch_pack_by_naddr(&n).await },
                );
            cx.spawn(async move |this, cx| {
                let Ok(res) = rx.await else { return };
                this.update(cx, |this, cx| {
                    this.media.borrow_mut().packs.settle(&naddr, res);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    /// Equipped packs, as their ids.
    /// The picker's equipped packs: the account's, or every fixture pack.
    fn reload_picker_packs(&mut self, cx: &mut Context<Self>) {
        let picker = self.emoji_picker.clone();
        let live = self.live;
        picker.update(cx, |p, _| p.set_media(self.media.clone(), live));
        if !live {
            let store = self.store.borrow();
            let mut packs: Vec<_> = store.fixture_packs.values().cloned().collect();
            packs.sort_by(|a, b| a.title.cmp(&b.title));
            let packs =
                crate::picker::packs_from_core(packs, |u| timeline::emoji_source(&store, u));
            drop(store);
            picker.update(cx, |p, cx| p.set_packs(packs, cx));
            return;
        }
        self.load_equipped(false, cx);
    }

    /// The account's packs with the theme's pinned one at its slot, fetching that once if unseen.
    fn load_equipped(&mut self, refresh: bool, cx: &mut Context<Self>) {
        let picker = self.emoji_picker.clone();
        let rx = backend::run(backend::packs::equipped(refresh));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(eq)) = rx.await else { return };
            let mut packs = crate::picker::packs_from_core(eq.packs, str::to_string);
            if let Some(p) = eq.theme.and_then(|i| packs.get_mut(i)) {
                p.theme = true;
            }
            picker.update(cx, |p, cx| p.set_packs(packs, cx));
            let Some(naddr) = eq.fetch else { return };
            if !backend::run(backend::packs::fetch_theme(naddr)).await.unwrap_or(false) {
                return;
            }
            this.update(cx, |this, cx| this.load_equipped(false, cx)).ok();
        })
        .detach();
    }

    /// A completed `:tm:` becomes `™` where it stands; a custom emoji of that name keeps its code.
    /// The edit it makes comes back as its own change.
    fn complete_text_symbol(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let input = self.input.read(cx);
        if input.has_selection() {
            return false;
        }
        let Some((range, symbol)) = crate::shortcodes::text_symbol(input.text(), input.caret())
        else {
            return false;
        };
        let name = &input.text()[range.start + 1..range.end - 1];
        if self.emoji_picker.read(cx).has_custom(name) {
            return false;
        }
        self.shortcode = None;
        self.input.update(cx, |i, cx| {
            i.set_nav(false);
            i.replace(range, symbol, window, cx);
        });
        true
    }

    /// The `:` before the caret, re-read on every edit.
    fn update_shortcode(&mut self, cx: &mut Context<Self>) {
        let input = self.input.read(cx);
        let (text, caret) = (input.text().to_string(), input.caret());
        let shown = |app: &Self| (app.shortcode.is_some(), app.mention.is_some(), app.time_pick.is_some(), app.time_chip.as_ref().map(|c| c.key()));
        let (before, send_before) = (shown(self), self.send_shown);
        let send = !text.trim().is_empty() || self.has_staged();
        if send != self.send_shown {
            self.send_shown = send;
            self.send_flipped = Some(web_time::Instant::now());
        }
        if self.update_commands(&text, cx) {
            return;
        }
        let now = self.now_local();
        self.time_chip = None;
        self.input.update(cx, |i, _| i.set_chip(false));
        if let Some(d) = self.time_dismissed
            && !text
                .get(d..d + 5)
                .is_some_and(|t| t.eq_ignore_ascii_case("@time") || t.eq_ignore_ascii_case("/time"))
        {
            self.time_dismissed = None;
        }
        let pick = crate::texttime::picker(&text, caret, now, self.time_pick.as_ref())
            .filter(|p| Some(p.at) != self.time_dismissed);
        if pick.is_some() {
            self.shortcode = None;
            self.mention = None;
            self.mention_pool = None;
            self.time_pick = pick;
            self.input.update(cx, |i, _| i.set_nav(true));
            return cx.notify();
        }
        self.time_pick = None;
        if let Some(p) = self.suggest_mention(&text, caret, cx) {
            self.shortcode = None;
            self.mention = Some(p);
            self.input.update(cx, |i, _| i.set_nav(true));
            return cx.notify();
        }
        self.mention = None;
        self.mention_pool = None;
        let popup =
            crate::shortcodes::suggest(&text, caret, self.emoji_picker.read(cx), self.emoticons);
        let none = popup.is_none();
        self.shortcode = popup;
        self.input.update(cx, |i, _| i.set_nav(!none));
        if none {
            self.suggest_time(&text, caret, now, cx);
        }
        // Most keystrokes change only the composer, which redraws itself.
        let after = shown(self);
        if before.0 || after != before {
            cx.notify();
        } else if send_before != self.send_shown {
            crate::pane::notify(&self.panes.chat, cx);
        }
    }

    fn now_local(&self) -> chrono::DateTime<chrono::Local> {
        use chrono::TimeZone;
        chrono::Local
            .timestamp_millis_opt(self.store.borrow().now_ms() as i64)
            .single()
            // device-clock: only for a time chrono can't hold.
            .unwrap_or_else(chrono::Local::now)
    }

    fn suggest_time(
        &mut self,
        text: &str,
        caret: usize,
        now: chrono::DateTime<chrono::Local>,
        cx: &mut Context<Self>,
    ) {
        if text.is_empty() {
            self.chip_passed.clear();
        }
        if !self.time_suggestions || self.input.read(cx).has_selection() {
            return;
        }
        let chip = text
            .get(..caret)
            .and_then(|before| crate::texttime::suggest(before, now))
            .map(|found| crate::texttime::Chip {
                phrase: text[found.start..found.end].to_string(),
                found,
            })
            .filter(|c| !self.chip_passed.contains(&c.key()));
        let on = chip.is_some();
        self.time_chip = chip;
        self.input.update(cx, |i, _| i.set_chip(on));
    }

    fn time_popup(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = self.time_pick.as_ref()?;
        let app = cx.entity().downgrade();
        let now = self.store.borrow().now_ms() as f64 / 1000.;
        Some(crate::texttime::picker_view(
            p,
            now,
            Rc::new(move |i, w, cx| {
                app.update(cx, |app, cx| app.pick_time(i, w, cx)).ok();
            }),
        ))
    }

    fn time_chip_view(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let chip = self.time_chip.as_ref()?;
        let left = self
            .input
            .read(cx)
            .x_at(chip.found.start)
            .zip(self.composer_box.get())
            .map_or(0., |(x, b)| f32::from(x - b.origin.x).min(f32::from(b.size.width) - 200.));
        let app = cx.entity().downgrade();
        let now = self.store.borrow().now_ms() as f64 / 1000.;
        Some(crate::texttime::chip_view(
            chip,
            now,
            left,
            Rc::new(move |w, cx| {
                app.update(cx, |app, cx| app.accept_time_chip(w, cx)).ok();
            }),
        ))
    }

    fn close_popups(&mut self, cx: &mut Context<Self>) {
        self.shortcode = None;
        self.mention = None;
        self.mention_pool = None;
        self.time_pick = None;
        self.time_chip = None;
        self.input.update(cx, |i, _| {
            i.set_nav(false);
            i.set_chip(false);
        });
    }

    fn pick_time(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        let input = self.input.read(cx);
        let (text, caret) = (input.text().to_string(), input.caret());
        let Some(p) = crate::texttime::picker(&text, caret, self.now_local(), None) else {
            return;
        };
        let (Some(t), Some(&style)) = (&p.parsed, p.styles().get(i)) else {
            return;
        };
        let code = format!("<t:{}:{style}> ", t.unix); // i18n-exempt: markup
        self.time_pick = None;
        self.input.update(cx, |input, cx| {
            input.set_nav(false);
            input.replace(p.at..caret, &code, window, cx);
        });
        cx.notify();
    }

    fn accept_time_chip(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(chip) = self.time_chip.take() else {
            return;
        };
        let s = &chip.found;
        self.input.update(cx, |input, cx| {
            input.set_chip(false);
            let (text, caret) = (input.text().to_string(), input.caret().max(s.end));
            let gap = if s.end == text.len() { " " } else { "" };
            let code = format!("<t:{}:{}>{gap}{}", s.unix, s.style, &text[s.end..caret]);
            input.replace(s.start..caret, &code, window, cx);
        });
        cx.notify();
    }

    /// `@` people, Roles and @everyone; `#` the Community's channels.
    fn suggest_mention(
        &mut self,
        text: &str,
        caret: usize,
        cx: &mut Context<Self>,
    ) -> Option<crate::mentions::Popup> {
        use crate::mentions;
        let chat_id = self.open.clone()?;
        if let Some((start, query)) = mentions::trigger(text, caret, '@') {
            let pool = match self.mention_pool.clone() {
                Some(p) => p,
                None => {
                    let community = self
                        .store
                        .borrow()
                        .community_of(&chat_id)
                        .map(|c| c.community_id.clone());
                    if let Some(id) = community
                        .as_ref()
                        .filter(|id| self.live && !self.store.borrow().mention_rules.contains_key(*id))
                    {
                        self.load_mention_rules(id.clone(), cx);
                    }
                    let store = self.store.borrow();
                    let chat = store.chat(&chat_id)?;
                    let roster = self
                        .community
                        .as_ref()
                        .map(|v| v.members.as_slice())
                        .unwrap_or_default();
                    let rules = community.as_ref().and_then(|id| store.mention_rules.get(id));
                    let p = Rc::new(mentions::candidates(&store, chat, roster, rules));
                    drop(store);
                    self.mention_pool = Some(p.clone());
                    p
                }
            };
            let items = mentions::filter(&pool, query, 5);
            return (!items.is_empty()).then_some(mentions::Popup {
                start,
                items,
                active: 0,
            });
        }
        let (start, query) = mentions::trigger(text, caret, '#')?;
        let pool = mentions::channels(&self.store.borrow(), &chat_id);
        let items = mentions::filter(&pool, query, 8);
        (!items.is_empty()).then_some(mentions::Popup {
            start,
            items,
            active: 0,
        })
    }

    fn load_mention_rules(&mut self, community: String, cx: &mut Context<Self>) {
        self.store
            .borrow_mut()
            .mention_rules
            .insert(community.clone(), Default::default());
        let id = community.clone();
        let rx = backend::run(async move { vector_core::VectorCore.community_mentions(&id).ok() });
        cx.spawn(async move |this, cx| {
            let Ok(Some(v)) = rx.await else { return };
            let Ok(rules) = serde_json::from_value::<crate::mentions::Rules>(v) else {
                return;
            };
            this.update(cx, |this, cx| {
                this.store.borrow_mut().mention_rules.insert(community, rules);
                cx.notify();
                if this.mention.is_some() {
                    this.mention_pool = None;
                    this.update_shortcode(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn pick_mention(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = self.mention.take() else { return };
        let Some(item) = p.items.get(i).cloned() else {
            return;
        };
        self.mention_pool = None;
        self.input.update(cx, |input, cx| {
            input.set_nav(false);
            let caret = input.caret();
            input.replace(p.start..caret, &crate::mentions::insert(&item), window, cx);
        });
        if !matches!(
            item.kind,
            crate::mentions::Kind::Channel { .. } | crate::mentions::Kind::Time
        )
            && !self
                .tracked
                .iter()
                .any(|(n, k)| *n == item.name && *k == item.npub)
        {
            self.tracked.push((item.name, item.npub));
            self.sync_mentions(cx);
        }
        self.mention = None;
        cx.notify();
    }

    fn sync_mentions(&mut self, cx: &mut Context<Self>) {
        let names = self.tracked.iter().map(|(n, _)| n.clone()).collect();
        self.input.update(cx, |i, cx| i.set_mentions(names, cx));
    }

    fn set_shortcode(&mut self, popup: Option<crate::shortcodes::Popup>, cx: &mut Context<Self>) {
        let open = popup.is_some();
        self.shortcode = popup;
        self.input.update(cx, |i, _| i.set_nav(open));
        cx.notify();
    }

    fn shortcode_nav(
        &mut self,
        nav: crate::composer::Nav,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::composer::Nav;
        if self.command_nav(nav, window, cx) {
            return;
        }
        if let Some(p) = self.time_pick.as_mut() {
            let n = p.styles().len();
            match nav {
                Nav::Up if n > 0 => p.active = (p.active + n - 1) % n,
                Nav::Down if n > 0 => p.active = (p.active + 1) % n,
                Nav::Pick if n > 0 => {
                    let i = p.active;
                    return self.pick_time(i, window, cx);
                }
                Nav::Close => {
                    self.time_dismissed = Some(p.at);
                    self.time_pick = None;
                    self.input.update(cx, |i, _| i.set_nav(false));
                }
                _ => {}
            }
            return cx.notify();
        }
        if self.mention.is_none()
            && self.shortcode.is_none()
            && let Some(chip) = &self.time_chip
        {
            match nav {
                Nav::Pick => return self.accept_time_chip(window, cx),
                Nav::Close => {
                    self.chip_passed.insert(chip.key());
                    self.time_chip = None;
                    self.input.update(cx, |i, _| i.set_chip(false));
                }
                _ => {}
            }
            return cx.notify();
        }
        if let Some(p) = self.mention.as_mut() {
            let n = p.items.len();
            match nav {
                Nav::Up => p.active = (p.active + n - 1) % n,
                Nav::Down => p.active = (p.active + 1) % n,
                Nav::Pick => {
                    let i = p.active;
                    return self.pick_mention(i, window, cx);
                }
                Nav::Close => {
                    self.mention = None;
                    self.mention_pool = None;
                    self.input.update(cx, |i, _| i.set_nav(false));
                }
            }
            return cx.notify();
        }
        let Some(p) = self.shortcode.as_mut() else {
            return self.input.update(cx, |i, _| i.set_nav(false));
        };
        let n = p.items.len();
        match nav {
            Nav::Up => p.active = (p.active + n - 1) % n,
            Nav::Down => p.active = (p.active + 1) % n,
            Nav::Pick => {
                let i = p.active;
                return self.pick_shortcode(i, window, cx);
            }
            Nav::Close => return self.set_shortcode(None, cx),
        }
        cx.notify();
    }

    fn pick_shortcode(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = self.shortcode.take() else {
            return;
        };
        let Some(cell) = p.items.get(i).cloned() else {
            return;
        };
        self.input.update(cx, |input, cx| {
            input.set_nav(false);
            let caret = input.caret();
            input.replace(
                p.start..caret,
                &crate::shortcodes::insert(&cell),
                window,
                cx,
            );
        });
        self.shortcode = None;
        match cell {
            crate::picker::Cell::Stock(e) => {
                self.emoji_picker.update(cx, |p, _| p.bump(e.emoji));
                if self.live {
                    let _ = backend::run(async move { backend::actions::bump_emoji(e.emoji) });
                }
            }
            crate::picker::Cell::Custom(e) => {
                self.emoji_picker
                    .update(cx, |p, _| p.bump(&format!(":{}:", e.code)));
                if self.live {
                    let (c, u) = (e.code.clone(), e.url.clone());
                    let _ =
                        backend::run(async move { backend::actions::bump_custom_emoji(&c, &u) });
                }
            }
        }
        cx.notify();
    }

    /// A link clicked in the app: a Vector place opens in place, anything else in the browser.
    fn follow_url(&mut self, url: &str, window: &mut Window, cx: &mut Context<Self>) {
        match vector_core::deep_link::parse_deep_link(url) {
            Some(a) => self.open_deep_link(a, window, cx),
            None => self.open_web(url, cx),
        }
    }

    /// `openUrl`: off Clearnet a web page loads outside the account's network, so it asks first.
    fn open_web(&mut self, url: &str, cx: &mut Context<Self>) {
        let web = url.starts_with("http://") || url.starts_with("https://");
        let label = if self.live && web { backend::calls::off_clearnet_label() } else { None };
        let Some(label) = label else {
            return cx.open_url(url);
        };
        let masked = self.store.borrow().stream_mask(url).unwrap_or_else(|| url.to_string());
        let shown = match masked.char_indices().nth(220) {
            Some((i, _)) => format!("{}…", &masked[..i]),
            None => masked,
        };
        let mut popup = kit::Popup::notice(t::outside_browser_title());
        popup.text = Some(match label {
            Some(network) => t::outside_browser_text(&kit::escape(&network), &kit::escape(&shown)),
            None => t::outside_browser_text_unknown(&kit::escape(&shown)),
        });
        popup.confirm = t::outside_browser_open();
        popup.cancel = Some(t::dialog_cancel());
        let full = url.to_string();
        popup.link = Some((
            t::outside_browser_copy(),
            std::rc::Rc::new(move |_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string(full.clone()))),
        ));
        self.popup = Some((popup, PopupAct::OpenWeb(url.to_string())));
        cx.notify();
    }

    /// The address bar says where the app is, in the deep-link grammar, so a reload or a shared
    /// address opens the same place. Replaced, never pushed: Back is the app's own step.
    #[cfg(target_family = "wasm")]
    fn mirror_place(&self) {
        // i18n-exempt: deep-link paths
        let place = if !matches!(self.screen, Screen::Main) {
            String::new()
        } else if let Some(p) = &self.profile {
            format!("profile/{}", p.npub)
        } else if let Some(s) = &self.settings {
            if s.cat.is_empty() { "settings".into() } else { format!("settings/{}", s.cat) }
        } else if let Some(n) = &self.nexus {
            n.details.as_ref().map_or_else(|| "nexus".into(), |app| format!("nexus/{app}"))
        } else if let Some(c) = &self.community {
            match &self.open {
                Some(channel) => format!("go/c/{}/{channel}", c.id),
                None => format!("go/c/{}", c.id),
            }
        } else if let Some(chat) = self.open.as_ref().filter(|c| c.starts_with("npub1")) {
            format!("dm/{chat}")
        } else if self.requests_tab {
            "requests".into()
        } else {
            String::new()
        };
        // Compared with the live address: Back lands on an entry holding an older one.
        let Some(w) = web_sys::window() else { return };
        if w.location().hash().ok().as_deref().map(|h| h.strip_prefix('#').unwrap_or(h)) == Some(place.as_str()) {
            return;
        }
        let (Ok(path), Ok(search), Ok(history)) = (w.location().pathname(), w.location().search(), w.history()) else { return };
        let url = if place.is_empty() { format!("{path}{search}") } else { format!("{path}{search}#{place}") };
        let state = history.state().unwrap_or(wasm_bindgen::JsValue::NULL);
        let _ = history.replace_state_with_url(&state, "", Some(&url));
    }

    /// A link from the OS: held until an account is open.
    pub fn deep_link(&mut self, url: &str, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(feature = "devctl")]
        if crate::devctl::is_command(url) {
            return crate::devctl::run(self, url, window, cx);
        }
        let Some(a) = vector_core::deep_link::parse_deep_link(url) else {
            return;
        };
        self.take_link(a, window, cx);
    }

    /// An action from outside the window: taken now, or once an account is open.
    fn take_link(&mut self, a: vector_core::deep_link::DeepLinkAction, window: &mut Window, cx: &mut Context<Self>) {
        crate::tray::show(window, cx);
        if matches!(self.screen, Screen::Main) {
            self.open_deep_link(a, window, cx);
        } else {
            self.pending_link = Some(a);
        }
    }

    /// `openDeepLink`: a link only ever opens a place; joining takes a tap there.
    fn open_deep_link(
        &mut self,
        a: vector_core::deep_link::DeepLinkAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if a.account
            .as_ref()
            .is_some_and(|n| *n != self.store.borrow().my_npub)
        {
            return;
        }
        if a.action_type != "emoji_pack" && a.action_type != "community_invite" {
            self.pack_details = None;
        }
        match a.action_type.as_str() {
            "profile" => self.open_profile(a.target, cx),
            "chat" => {
                let community = self.store.borrow().community_of(&a.target).map(|c| c.community_id.clone());
                if let Some(community) = community {
                    if self.community.as_ref().map(|c| c.id.as_str()) != Some(community.as_str()) {
                        self.open_community_to(community, Some(a.target), window, cx);
                    } else if self.open.as_deref() != Some(a.target.as_str()) {
                        self.open_channel(a.target, window, cx);
                    }
                } else if self.open.as_deref() != Some(a.target.as_str()) {
                    self.open_chat(a.target.into(), window, cx);
                }
                if let Some(call) = a.call {
                    self.answer_pending = Some((call, web_time::Instant::now() + std::time::Duration::from_secs(75)));
                    self.answer_if_pending(cx);
                }
                if let Some(m) = a.message {
                    self.jump_to_message(m, cx);
                }
            }
            "emoji_pack" => self.open_pack_details(a.target, cx),
            "community_invite" => self.preview_invite_link(a.target, window, cx),
            "go" => match vector_core::golink::GoLink::parse_payload(&a.target) {
                Some(link) => self.open_go_link(link, window, cx),
                None => {
                    self.toast = Some((t::go_broken(), web_time::Instant::now()))
                }
            },
            "settings" => self.open_settings_path(&a.target, window, cx),
            "nexus" if a.target.is_empty() => self.show_nexus(None, window, cx),
            "nexus" => self.nexus_show_app(a.target, window, cx),
            "requests" | "home" => {
                self.go_home();
                if a.action_type == "requests" {
                    self.requests_tab = true;
                } else {
                    self.requests_tab = false;
                }
            }
            _ => {}
        }
        cx.notify();
    }

    /// Another app shared into Vector: back to the chat list to pick where it goes.
    fn share_arrived(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.screen, Screen::Main) || self.store.borrow().my_npub.is_empty() {
            return;
        }
        let Some(mut shared) = crate::share::take() else { return };
        cx.spawn(async move |this, cx| {
            let files = std::mem::take(&mut shared.files);
            shared.files = cx.background_executor().spawn(async move { crate::picked::adopt(files) }).await;
            this.update(cx, |this, cx| {
                this.shared = Some(shared);
                this.stash_draft(cx);
                this.go_home();
                if this.live {
                    messaging::set_active_chat(None);
                }
                this.show_toast(&t::share_choose_chat(), cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The first file to its preview, as Tauri does; text alone into the composer.
    fn attach_shared(&mut self, shared: crate::share::Shared, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(file) = shared.files.into_iter().next() {
            self.open_file_preview(file, window, cx);
        } else if !shared.text.is_empty() {
            self.input.update(cx, |input, cx| input.set_text(&shared.text, cx));
        }
    }

    /// The chat list, with nothing over it.
    fn go_home(&mut self) {
        self.leave_community();
        self.profile = None;
        self.settings = None;
        self.new_chat = None;
        self.open = None;
    }

    /// `category[/section[/group]]`: the category, at the deepest part this build has an anchor for.
    fn open_settings_path(&mut self, path: &str, window: &mut Window, cx: &mut Context<Self>) {
        let path = match path {
            "theme" | "appearance/theme" => "appearance/display/appearance",
            p => p,
        };
        let mut parts = path.split('/').filter(|p| !p.is_empty());
        let cats = crate::settings::categories(&crate::settings::Offers {
            voice: self.live || std::env::var_os("VECTOR_TRANSCRIPT").is_some(),
            routing: true,
            updates: crate::settings::UPDATES,
        });
        let want = parts.next().unwrap_or("");
        let Some(cat) = cats.iter().find(|c| c.id == want).or(cats.first()) else {
            return;
        };
        let anchor = parts
            .rev()
            .find_map(|p| cat.anchors.iter().find(|a| a.id == p))
            .map(|a| a.id);
        let id = cat.id;
        self.open = None;
        self.open_settings(id, window, cx);
        if let Some(anchor) = anchor {
            self.settings_act(crate::settings::Act::Anchor(id, anchor), window, cx);
        }
    }

    /// `previewAndJoinCommunityLink`: a member goes in, anyone else is asked first.
    fn preview_invite_link(&mut self, url: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(key) = crate::newchat::invite_card_keys(&url).into_iter().next() else {
            self.notice(
                &t::community_invalid_invite(),
                t::community_invalid_invite_text().into(),
                cx,
            );
            return;
        };
        self.toast = Some((
            t::community_invite_loading(),
            web_time::Instant::now(),
        ));
        let rx = if self.live {
            backend::run(backend::community::preview_invite(
                crate::newchat::invite_url(&key),
            ))
        } else {
            let (tx, rx) = futures::channel::oneshot::channel();
            let preview = std::env::var("VECTOR_INVITE_PREVIEW").map(|name| {
                crate::backend::community::InvitePreview {
                    community_id: "c".repeat(64),
                    name,
                    description: "Late-night builders, ships and shenanigans.".into(), // i18n-exempt: fixture
                    icon: std::env::var("VECTOR_INVITE_PREVIEW_ICON").ok(),
                }
            });
            tx.send(preview.map_err(|_| "Not found on any relay".to_string())) // i18n-exempt: fixture
                .ok();
            rx
        };
        cx.spawn_in(window, async move |this, cx| {
            let res = rx.await.unwrap_or_else(|_| Err(t::cancelled().to_string()));
            this.update_in(cx, |this, window, cx| {
                this.toast = None;
                match res {
                    Err(e) => this.notice(
                        &t::community_invalid_invite(),
                        t::community_invalid_invite_why(e).into(),
                        cx,
                    ),
                    Ok(p) if this.store.borrow().community(&p.community_id).is_some() => {
                        this.open_community(p.community_id, window, cx)
                    }
                    Ok(p) => {
                        let mut text: String = t::community_join_text(p.name.as_str()).into();
                        if !p.description.is_empty() {
                            text.push_str("\n\n");
                            text.push_str(&p.description);
                        }
                        this.popup = Some((
                            kit::Popup {
                                title: t::community_join_title(p.name.as_str()),
                                text: Some(text.into()),
                                icon: Some("icons/group-placeholder.svg"),
                                // A logo whose file has gone keeps the placeholder, not a hole.
                                picture: p.icon.filter(|f| std::fs::metadata(f).is_ok_and(|m| m.len() > 0)).map(Into::into),
                                confirm: t::dialog_confirm(),
                                cancel: Some(t::dialog_cancel()),
                                input: None,
                                fine: None,
                                link: None,
                            },
                            PopupAct::JoinInvite { key, name: p.name },
                        ));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// `openGoLink`: a Community, a channel, or a message, or why it can't be shown.
    fn open_go_link(
        &mut self,
        link: vector_core::golink::GoLink,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use vector_core::golink::GoLink;
        let (community, channel, message) = match link {
            GoLink::Community { community } => (Some(community), None, None),
            GoLink::Channel { community, channel } => (Some(community), Some(channel), None),
            GoLink::ChannelMessage {
                community,
                channel,
                message,
            } => (Some(community), Some(channel), Some(message)),
            GoLink::Message { message } => (None, None, Some(message)),
        };
        if let Some(community) = community {
            if self.store.borrow().community(&community).is_none() {
                return self.refuse_go(&t::go_not_member());
            }
            let Some(channel) = channel else {
                return self.open_community(community, window, cx);
            };
            if self.store.borrow().chat(&channel).is_none() {
                return self.refuse_go(&t::go_channel_unavailable());
            }
            if self.community.as_ref().is_none_or(|v| v.id != community) {
                self.open_community_to(community, Some(channel.clone()), window, cx);
            } else if self.open.as_deref() != Some(channel.as_str()) {
                self.open_channel(channel.clone(), window, cx);
            }
            let Some(message) = message else { return };
            self.locate_go_message(message, Some(channel), window, cx);
        } else if let Some(message) = message {
            self.locate_go_message(message, None, window, cx);
        }
    }

    fn refuse_go(&mut self, text: &str) {
        self.toast = Some((text.to_string().into(), web_time::Instant::now()));
    }

    /// Downloads stopped part-way on this device, so their boxes offer to resume.
    fn load_paused(&mut self, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        let rx = backend::run(vector_core::db::scoped(async { backend::attachments::paused() }));
        cx.spawn(async move |this, cx| {
            let Ok(paused) = rx.await else { return };
            this.update(cx, |this, cx| {
                let mut media = this.media.borrow_mut();
                if media.paused != paused {
                    media.paused = paused;
                    drop(media);
                    this.notify_timeline(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Message-link pills drawn since the last frame ask where their message is; the chat pane
    /// repaints once the database has said, deleted and missing ones dimmed with why.
    fn locate_go_pills(&mut self, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        let wanted = crate::golinks::take_wanted();
        if wanted.is_empty() {
            return;
        }
        let rx = backend::run(async move {
            let mut out = Vec::new();
            for m in wanted {
                let q = m.clone();
                let at = vector_core::db::scoped(async move { vector_core::db::events::locate_message(&q) }).await.unwrap_or_default();
                out.push((m, at.chat, at.deleted));
            }
            out
        });
        cx.spawn(async move |this, cx| {
            let Ok(found) = rx.await else { return };
            for (m, chat, deleted) in found {
                crate::golinks::settle(m, crate::golinks::Located { chat, deleted });
            }
            this.update(cx, |this, cx| {
                this.refresh_rows(false);
                crate::pane::notify(&this.panes.chat, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Where a linked message is on this device; a link naming a room counts only there.
    fn locate_go_message(
        &mut self,
        message: String,
        room: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let rx = if self.live {
            let m = message.clone();
            backend::run(async move {
                vector_core::db::scoped(async move { vector_core::db::events::locate_message(&m) })
                    .await
                    .unwrap_or_default()
            })
        } else {
            let chat = self
                .store
                .borrow()
                .chats
                .iter()
                .find(|c| c.messages.iter().any(|m| m.id == message))
                .map(|c| c.id.clone());
            let (tx, rx) = futures::channel::oneshot::channel();
            tx.send(vector_core::db::events::MessageLocation {
                chat,
                deleted: false,
            })
            .ok();
            rx
        };
        cx.spawn_in(window, async move |this, cx| {
            let Ok(at) = rx.await else { return };
            this.update_in(cx, |this, window, cx| {
                match (at.chat, room) {
                    (Some(chat), Some(room)) if chat == room => {
                        this.jump_or_say(message, t::msg_jump_unshown(), cx)
                    }
                    (Some(chat), None) => {
                        if this.open.as_deref() != Some(chat.as_str()) {
                            this.open_chat(chat.into(), window, cx);
                        }
                        this.jump_or_say(message, t::msg_jump_unshown(), cx);
                    }
                    (_, room) if at.deleted => {
                        let _ = room;
                        this.refuse_go(&t::go_message_deleted());
                    }
                    (_, Some(_)) => this.refuse_go(&t::go_message_not_yet()),
                    (_, None) => this.refuse_go(&t::go_message_missing()),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// `openPackDetailsModal`: the pack an naddr names, over every screen.
    fn open_pack_details(&mut self, naddr: String, cx: &mut Context<Self>) {
        let loading = matches!(
            self.media.borrow_mut().packs.get(&naddr),
            crate::packs::State::Loading
        );
        if loading {
            let queue = std::mem::take(&mut self.media.borrow_mut().packs.queue);
            self.fetch_packs(queue, cx);
        }
        self.pack_details = Some(crate::packdetails::Details::new(naddr));
        cx.notify();
    }

    fn pack_details_view(&mut self, narrow: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.pack_details.as_ref()?;
        let app = cx.entity().downgrade();
        let on: crate::packdetails::On = Rc::new(move |act, _, cx| {
            app.update(cx, |app, cx| match act {
                crate::packdetails::Act::Close => {
                    app.pack_details = None;
                    cx.notify();
                }
                crate::packdetails::Act::Toggle => {
                    if let Some(n) = app.pack_details.as_ref().map(|d| d.naddr.clone()) {
                        app.on_pack(crate::packs::Act::Toggle(n), cx);
                    }
                }
            })
            .ok();
        });
        let cap = if self.live {
            vector_core::emoji_packs::effective_display_cap()
        } else {
            usize::MAX
        };
        let store = self.store.borrow();
        let live = self.live;
        let src = |u: &str| {
            if live {
                u.to_string()
            } else {
                timeline::emoji_source(&store, u)
            }
        };
        let el = crate::packdetails::view(d, cap, &mut self.media.borrow_mut(), &src, narrow, on);
        crate::media::pump(&self.media, cx.entity().downgrade(), live, cx);
        Some(gpui::deferred(el).with_priority(13).into_any_element())
    }

    /// A dead pack's Remove Pack, from the picker.
    fn remove_pack(&mut self, id: String, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        let i = id.clone();
        let rx = backend::run(async move { vector_core::emoji_packs::unsubscribe_pack(&i).await });
        cx.spawn(async move |this, cx| {
            let res = rx.await.unwrap_or_else(|_| Err(t::cancelled().to_string()));
            this.update(cx, |this, cx| match res {
                Ok(()) => {
                    this.media.borrow_mut().packs.subscribed.remove(&id);
                    this.reload_picker_packs(cx);
                }
                Err(e) => this.notice(&t::packs_remove_failed(), e, cx),
            })
            .ok();
        })
        .detach();
    }

    fn reload_subscribed_packs(&mut self, cx: &mut Context<Self>) {
        self.reload_picker_packs(cx);
        if !self.live {
            return;
        }
        let rx = backend::run(async {
            vector_core::emoji_packs::load_subscriptions()
                .unwrap_or_default()
                .iter()
                .filter_map(|a| vector_core::emoji_packs::naddr_from_addr(a).ok())
                .collect::<std::collections::HashSet<_>>()
        });
        cx.spawn(async move |this, cx| {
            let Ok(ids) = rx.await else { return };
            this.update(cx, |this, cx| {
                this.media.borrow_mut().packs.subscribed = ids;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn on_pack(&mut self, act: crate::packs::Act, cx: &mut Context<Self>) {
        use crate::packs::{Act, State};
        match act {
            Act::Copy(naddr) => {
                let n = naddr.clone();
                let rx = self.live.then(|| {
                    backend::run(async move {
                        vector_core::emoji_packs::share_naddr(&n).await.unwrap_or(n)
                    })
                });
                cx.spawn(async move |this, cx| {
                    let share = match rx {
                        Some(rx) => rx.await.unwrap_or_else(|_| naddr.clone()),
                        None => naddr.clone(),
                    };
                    this.update(cx, |this, cx| {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(format!(
                            "https://vectorapp.io/emojis/pack/{share}"
                        )));
                        this.media.borrow_mut().packs.copied =
                            Some((naddr, web_time::Instant::now()));
                        cx.notify();
                    })
                    .ok();
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(1600))
                        .await;
                    this.update(cx, |_, cx| cx.notify()).ok();
                })
                .detach();
            }
            Act::Toggle(naddr) => {
                let State::Ready(pack) = self.media.borrow_mut().packs.get(&naddr) else {
                    return;
                };
                let id = pack.id.clone();
                let subscribed = self.media.borrow().packs.subscribed.contains(&id);
                let max = if self.live {
                    vector_core::emoji_packs::effective_max_equipped_packs()
                } else {
                    10
                };
                if !subscribed && self.emoji_picker.read(cx).pack_count() >= max {
                    self.notice(
                        &t::packs_full_title(),
                        t::packs_full_text(max).into(),
                        cx,
                    );
                    return;
                }
                self.media.borrow_mut().packs.busy.insert(id.clone());
                cx.notify();
                let live = self.live;
                let (n, i) = (naddr.clone(), id.clone());
                let rx = if live {
                    backend::run(async move {
                        if subscribed {
                            vector_core::emoji_packs::unsubscribe_pack(&i).await
                        } else {
                            vector_core::emoji_packs::subscribe_pack(&n)
                                .await
                                .map(|_| ())
                        }
                    })
                } else {
                    let (tx, rx) = futures::channel::oneshot::channel();
                    tx.send(Ok(())).ok();
                    rx
                };
                cx.spawn(async move |this, cx| {
                    // The label stays a beat: a local toggle lands in milliseconds.
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(350))
                        .await;
                    let res = rx.await.unwrap_or_else(|_| Err(t::cancelled().to_string()));
                    this.update(cx, |this, cx| {
                        let mut media = this.media.borrow_mut();
                        media.packs.busy.remove(&id);
                        match res {
                            Ok(()) if subscribed => {
                                media.packs.subscribed.remove(&id);
                                drop(media);
                                this.reload_picker_packs(cx);
                            }
                            Ok(()) => {
                                media.packs.subscribed.insert(id);
                                drop(media);
                                this.reload_picker_packs(cx);
                                if this
                                    .pack_details
                                    .as_ref()
                                    .is_some_and(|d| d.naddr.eq_ignore_ascii_case(&naddr))
                                {
                                    this.pack_details = None;
                                    this.toast =
                                        Some((t::packs_equipped(), web_time::Instant::now()));
                                }
                            }
                            Err(e) => {
                                drop(media);
                                this.notice(
                                    &if subscribed { t::packs_remove_failed() } else { t::packs_add_failed() },
                                    e,
                                    cx,
                                );
                            }
                        }
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
        }
    }

    /// A reference the expanded view was waiting on.
    fn embed_settled(&mut self, entity: &str, cx: &mut Context<Self>) {
        if self.embed_wanted.as_ref().is_some_and(|(e, _)| e == entity) {
            let (entity, url) = self.embed_wanted.take().unwrap_or_default();
            self.push_embed(entity, url, cx);
        }
    }

    fn fetch_embeds(&mut self, entities: Vec<String>, cx: &mut Context<Self>) {
        for entity in entities {
            if !self.live {
                let fix = self.store.borrow().fixture_embeds.get(&entity).cloned();
                let res = fix
                    .ok_or_else(|| "Not found on any relay".to_string()) // i18n-exempt: fixture
                    .and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()));
                self.media.borrow_mut().embeds.settle(&entity, res);
                self.embed_settled(&entity, cx);
                cx.notify();
                continue;
            }
            let reference = entity.clone();
            let rx = backend::run(async move { vector_core::nostr_embed::fetch(&reference).await });
            cx.spawn(async move |this, cx| {
                let res = match rx.await {
                    Ok(r) => r.and_then(crate::embeds::Embed::from_core),
                    Err(_) => return,
                };
                this.update(cx, |this, cx| {
                    if let Ok(e) = &res {
                        let store = this.store.borrow();
                        let unknown: Vec<String> = [Some(&e.author), e.reposted_by.as_ref()]
                            .into_iter()
                            .flatten()
                            .filter(|n| !store.profiles.contains_key(*n))
                            .cloned()
                            .collect();
                        drop(store);
                        for npub in unknown {
                            let _ = backend::run(async move {
                                vector_core::profile::sync::queue_profile_sync(
                                    npub,
                                    vector_core::profile::sync::SyncPriority::High,
                                    false,
                                )
                            });
                        }
                    }
                    this.media.borrow_mut().embeds.settle(&entity, res);
                    this.embed_settled(&entity, cx);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    /// Escape closes the topmost light overlay; true when it did.
    /// Enter saves an edited alias, as its Save button does.
    fn alias_enter(alias: Option<&crate::routes::Alias>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(a) = alias else { return };
        cx.subscribe_in(&a.input, window, |app, _, _: &SendText, window, cx| {
            let dirty = app.settings.as_ref().is_some_and(|s| {
                s.dialog.as_ref().and_then(|d| d.alias_ref()).is_some_and(|a| !a.busy && a.dirty(&s.book, cx))
            });
            if dirty {
                app.alias_act(crate::routes::AliasAct::Save, window, cx);
            }
        })
        .detach();
    }

    /// Enter confirms an open popup and Escape dismisses it; a popup with a field leaves both to it.
    fn popup_key(&mut self, e: &gpui::KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((p, _)) = self.popup.as_ref() else { return false };
        if p.input.is_some() || e.keystroke.modifiers.modified() {
            return false;
        }
        let yes = match e.keystroke.key.as_str() {
            "enter" => true,
            "escape" => p.cancel.is_none(),
            _ => return false,
        };
        self.answer_popup(yes, window, cx);
        true
    }

    /// The full-pane overlays that close on Escape, each through its own Close so a busy or
    /// unsaved one can refuse.
    /// The step a back arrow would take from the screen showing; false at a root.
    #[cfg_attr(not(any(target_os = "android", target_family = "wasm")), allow(dead_code))]
    fn back_step(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        match &self.screen {
            Screen::Main => {}
            Screen::Login(login) => return login.clone().update(cx, |l, cx| l.back_step(window, cx)),
            Screen::Booting(_) => return false,
        }
        if self.search.as_ref().is_some_and(|s| !s.closing) {
            self.search_escape(window, cx);
            return true;
        }
        if self.slim.details.is_some() {
            self.slim_close_details(cx);
        } else if self.profile.is_some() {
            self.on_profile(crate::profile::Act::Back, window, cx);
        } else if self.new_chat.is_some() {
            self.on_new_chat(crate::newchat::Act::Cancel, window, cx);
        } else if let Some(m) = self.create_community.as_ref() {
            let act = if m.step == 2 { crate::createcommunity::Act::Back } else { crate::createcommunity::Act::Cancel };
            self.on_create_community(act, window, cx);
        } else if self.settings.is_some() || self.nexus.is_some() {
            self.nav_to("chat", window, cx);
        } else if crate::theme::is_slim() && (self.open.is_some() || self.community.is_some() || self.slim.drawer) {
            self.slim_back(cx);
        } else {
            return false;
        }
        cx.notify();
        true
    }

    fn escape_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.menu.is_some() {
            return false;
        }
        if self.badge_card.take().is_some() {
            return true;
        }
        if let Some(s) = self.settings.as_mut()
            && s.open_select.take().is_some()
        {
            cx.notify();
            return true;
        }
        if self.settings.as_ref().is_some_and(|s| s.dialog.is_some()) {
            self.on_net(crate::netdialog::Act::Close, window, cx);
            return true;
        }
        if self.moderation.is_some() {
            self.on_moderation(crate::moderation::Act::Close, window, cx);
            return true;
        }
        if self.comm_settings.is_some() {
            self.on_comm_settings(crate::commsettings::Act::Close, window, cx);
            return true;
        }
        if self.switcher.is_some() {
            self.close_switcher(cx);
            return true;
        }
        if self.start.as_ref().is_some_and(|s| !s.search.focus_handle(cx).is_focused(window)) {
            self.start_escape(window, cx);
            return true;
        }
        false
    }

    /// Leaves whatever fills the window, a clip or the call's picture, unless a layer above it
    /// keeps Escape for itself.
    fn escape_fill(&mut self, cx: &mut Context<Self>) -> bool {
        let full = self.media.borrow().videos.full.clone();
        if let Some((att, input)) = full {
            self.media.borrow_mut().videos.act(&att, input, crate::video::Act::Fullscreen);
        } else if (crate::callpics::max_open(&self.call).is_some() || self.voice.full)
            && matches!(self.screen, Screen::Main)
            && self.scanner.is_none()
            && self.viewer.is_none()
            && self.model_viewer.is_none()
            && self.screen_pick.is_none()
            && self.popup.is_none()
        {
            if crate::callpics::max_open(&self.call).is_some() {
                self.call.maximized = None;
                self.call.max_controls = None;
            } else {
                self.voice.full = false;
            }
        } else {
            return false;
        }
        cx.notify();
        true
    }

    fn escape_overlay(&mut self) -> bool {
        if let Some(mut s) = self.scanner.take() {
            self.retired_frames.extend(s.frame.take());
            self.retired_frames.append(&mut s.retired);
            return true;
        }
        if self.viewer.is_some() || self.model_viewer.is_some() {
            return false;
        }
        if self.screen_pick.is_some() {
            self.close_screen_pick();
            return true;
        }
        if self.call.pref_open.take().is_some() {
            return true;
        }
        if self.menu.take().is_some()
            || self.net_info.take().is_some()
            || self.mini_profile.take().is_some()
            || self.edit_history.take().is_some()
            || self.reaction_details.take().is_some()
            || self.secret_guard.take().is_some()
            || self.perm_prompt.take().is_some()
            || self.publish.take_if(|f| !f.busy()).is_some()
            || self.launch.take().is_some()
            || self.nexus.as_mut().and_then(|n| n.picker.take()).is_some()
            || self.pack_details.take().is_some()
            || self.embed_modal.take().is_some()
            || self.invite_details.take().is_some()
        {
            return true;
        }
        if let Some(m) = self.poll_compose.take() {
            self.fades.poll.close(Some(m));
            return true;
        }
        let ccm = self.create_channel.take();
        let had = ccm.is_some();
        self.fades.ccm.close(ccm);
        had || self.invite.take().is_some()
    }

    /// Show `entity` in the expanded view, over whatever it shows now, once it resolves.
    fn push_embed(&mut self, entity: String, url: Option<String>, cx: &mut Context<Self>) {
        let state = self.media.borrow_mut().embeds.get(&entity);
        match state {
            crate::embeds::State::Ready(embed) => {
                let view = crate::embeds::View {
                    embed,
                    url,
                    revealed: false,
                };
                match self.embed_modal.as_mut() {
                    Some(m) => {
                        m.stack.push(view);
                        m.scroll.set_offset(gpui::point(px(0.), px(0.)));
                    }
                    None => {
                        self.embed_modal = Some(crate::embeds::Modal {
                            stack: vec![view],
                            scroll: gpui::ScrollHandle::new(),
                        })
                    }
                }
            }
            crate::embeds::State::Failed(err, _) => {
                self.toast = Some((err.into(), web_time::Instant::now()))
            }
            crate::embeds::State::Loading => {
                self.embed_wanted = Some((entity, url));
                let queued = std::mem::take(&mut self.media.borrow_mut().embeds.queue);
                self.fetch_embeds(queued, cx);
            }
        }
        cx.notify();
    }

    fn on_embed(&mut self, act: crate::embeds::Act, _window: &mut Window, cx: &mut Context<Self>) {
        use crate::embeds::Act;
        match act {
            Act::OpenUrl(url) => self.open_web(&url, cx),
            Act::Copy(text, label) => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                self.toast = Some((t::embed_copied(label), web_time::Instant::now()));
            }
            Act::Reveal(key) => {
                if key.is_empty() {
                    if let Some(v) = self.embed_modal.as_mut().and_then(|m| m.stack.last_mut()) {
                        v.revealed = true;
                    }
                } else {
                    self.media.borrow_mut().embeds.revealed.insert(key);
                }
            }
            Act::Profile(npub) => self.open_profile(npub, cx),
            Act::View(open) => {
                return self.on_act(String::new(), timeline::Act::View(open), _window, cx);
            }
            Act::Expand(entity, url) => {
                self.embed_modal = None;
                self.push_embed(entity, url, cx);
            }
            Act::Ref(entity) => self.push_embed(entity, None, cx),
            Act::Push(entity, url) => self.push_embed(entity, url, cx),
            Act::Back => {
                if let Some(m) = self.embed_modal.as_mut() {
                    m.stack.pop();
                    if m.stack.is_empty() {
                        self.embed_modal = None;
                    }
                }
            }
            Act::Close => self.embed_modal = None,
            Act::Video(v) => {
                let mut media = self.media.borrow_mut();
                match media.embed_videos.get(&v.url) {
                    Some(crate::embeds::VideoState::Loading(_)) => {
                        media.embed_autoplay.remove(&v.url);
                        let url = v.url.clone();
                        drop(media);
                        let _ = backend::run(async move { backend::embedvideo::cancel(&url) });
                    }
                    Some(crate::embeds::VideoState::Ready(_)) => {}
                    _ => {
                        media.embed_videos.insert(v.url.clone(), crate::embeds::VideoState::Loading(-1));
                        media.embed_autoplay.insert(v.url.clone());
                        drop(media);
                        self.fetch_embed_video(v, cx);
                    }
                }
            }
            Act::Clip(id, a) => {
                let url = id.strip_prefix("embed:").unwrap_or(&id);
                let mut media = self.media.borrow_mut();
                let input = match media.embed_videos.get(url) {
                    Some(crate::embeds::VideoState::Ready(spec)) => Some(spec.clone()),
                    _ => None,
                };
                media.videos.act(&id, input, a);
            }
        }
        cx.notify();
    }

    fn fetch_embed_preview(&mut self, v: crate::embeds::Media, cx: &mut Context<Self>) {
        let url = v.url.clone();
        let rx = backend::run(backend::embedvideo::preview(v.url, v.sha256));
        cx.spawn(async move |this, cx| {
            let spec = match rx.await {
                Ok(Ok(backend::embedvideo::Fetched::Held(h))) => crate::audio::AudioInputSpec::Held(h),
                Ok(Ok(backend::embedvideo::Fetched::Sealed(p, mime))) => crate::audio::AudioInputSpec::Sealed(p, mime),
                _ => return,
            };
            this.update(cx, |this, cx| {
                this.media.borrow_mut().embed_previews.insert(url, Some(spec));
                this.refresh_rows(false);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn fetch_embed_video(&mut self, v: crate::embeds::Media, cx: &mut Context<Self>) {
        let url = v.url.clone();
        let rx = backend::run(backend::embedvideo::play(v.url, v.size, v.sha256, v.fallbacks));
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err(t::backend_stopped().into()));
            this.update(cx, |this, cx| {
                use crate::embeds::VideoState;
                use backend::embedvideo::{Fetched, Playable};
                let mut media = this.media.borrow_mut();
                match result {
                    Ok(Playable::Fetched(Fetched::Held(h))) => {
                        media.embed_videos.insert(url, VideoState::Ready(crate::audio::AudioInputSpec::Held(h)));
                    }
                    Ok(Playable::Fetched(Fetched::Sealed(p, mime))) => {
                        media.embed_videos.insert(url, VideoState::Ready(crate::audio::AudioInputSpec::Sealed(p, mime)));
                    }
                    Ok(Playable::Stream(s)) => {
                        media.embed_videos.insert(url, VideoState::Ready(crate::audio::AudioInputSpec::Stream(s)));
                    }
                    Err(e) if backend::embedvideo::is_cancel(&e) => {
                        media.embed_videos.remove(&url);
                        media.embed_autoplay.remove(&url);
                    }
                    Err(e) => {
                        media.embed_autoplay.remove(&url);
                        media.embed_videos.insert(url, VideoState::Failed(e));
                    }
                }
                drop(media);
                this.refresh_rows(false);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn scan_invites(&mut self, cx: &mut Context<Self>) {
        let keys = {
            let store = self.store.borrow();
            let Some(chat) = self.open.as_deref().and_then(|id| store.chat(id)) else {
                return;
            };
            let stamp = (
                chat.id.clone(),
                chat.messages.len(),
                chat.messages
                    .last()
                    .map(|m| m.id.clone())
                    .unwrap_or_default(),
            );
            if self.invite_scan.as_ref() == Some(&stamp) {
                return;
            }
            self.invite_scan = Some(stamp);
            if store.is_request(chat) {
                return;
            }
            chat.messages
                .iter()
                .flat_map(|m| crate::newchat::invite_card_keys(&m.content))
                .filter(|k| !self.invite_previews.contains_key(k))
                .collect::<Vec<_>>()
        };
        for key in keys {
            self.resolve_invite(key, cx);
        }
    }

    fn resolve_invite(&mut self, key: String, cx: &mut Context<Self>) {
        if matches!(
            self.invite_previews.get(&key),
            Some(crate::newchat::Preview::Ready(_) | crate::newchat::Preview::Loading)
        ) {
            return;
        }
        self.invite_previews
            .insert(key.clone(), crate::newchat::Preview::Loading);
        if !self.live {
            let preview = std::env::var("VECTOR_INVITE_PREVIEW").ok().map(|name| {
                crate::backend::community::InvitePreview {
                    community_id: "c".repeat(64),
                    name,
                    description: "Late-night builders, ships and shenanigans.".into(), // i18n-exempt: fixture
                    icon: None,
                }
            });
            self.invite_previews.insert(
                key,
                preview.map_or(
                    crate::newchat::Preview::Failed,
                    crate::newchat::Preview::Ready,
                ),
            );
            return;
        }
        let rx = backend::run(backend::community::preview_invite(
            crate::newchat::invite_url(&key),
        ));
        cx.spawn(async move |this, cx| {
            let res = rx.await;
            this.update(cx, |this, cx| {
                let state = match res {
                    Ok(Ok(p)) => crate::newchat::Preview::Ready(p),
                    _ => crate::newchat::Preview::Failed,
                };
                this.invite_previews.insert(key, state);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn join_by_link(
        &mut self,
        key: String,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.toast = Some((t::community_joining(name.as_str()), web_time::Instant::now()));
        let rx = backend::run(backend::community::join_by_link(
            crate::newchat::invite_url(&key),
        ));
        cx.spawn_in(window, async move |this, cx| {
            let res = rx.await;
            this.update_in(cx, |this, window, cx| {
                if let Some(n) = this.new_chat.as_mut() {
                    n.joining = false;
                }
                match res {
                    Ok(Ok(id)) => {
                        this.new_chat = None;
                        let rx = backend::run(async { backend::community::list() });
                        cx.spawn_in(window, async move |this, cx| {
                            let Ok(list) = rx.await else { return };
                            let list: Vec<data::Community> = list
                                .into_iter()
                                .filter_map(|v| serde_json::from_value(v).ok())
                                .collect();
                            this.update_in(cx, |this, window, cx| {
                                *this.store.borrow_mut().communities.edit() = list;
                                this.open_community(id, window, cx);
                                cx.notify();
                            })
                            .ok();
                        })
                        .detach();
                    }
                    Ok(Err(e)) => this.notice(&t::community_join_failed(), e, cx),
                    Err(_) => {}
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn open_invite_details(
        &mut self,
        community: String,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.invite_details = Some(community);
        cx.notify();
    }

    fn reload_invites(&mut self, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        let rx = backend::run(backend::community::pending_invites());
        cx.spawn(async move |this, cx| {
            let Ok(list) = rx.await else { return };
            this.update(cx, |this, cx| {
                this.store.borrow_mut().invites =
                    list.into_iter().map(data::Invite::from).collect();
                this.load_invite_logos(cx);
                this.drop_expired_invites(0, cx);
                this.arm_invite_expiry(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Drops invites ended by `at` (or the clock, if later); true when any went.
    fn drop_expired_invites(&mut self, at: i64, cx: &mut Context<Self>) -> bool {
        let gone = {
            let mut store = self.store.borrow_mut();
            let now = at.max((store.now_ms() / 1000) as i64);
            let before = store.invites.len();
            store.invites.retain(|i| i.ends_at == 0 || i.ends_at > now);
            let gone = store.invites.len() != before;
            if gone && self.invite_details.as_ref().is_some_and(|id| !store.invites.iter().any(|i| &i.community_id == id)) {
                self.invite_details = None;
            }
            gone
        };
        if gone {
            cx.notify();
            if self.live {
                let _ = backend::run(backend::community::purge_expired_invites());
            }
        }
        gone
    }

    fn arm_invite_expiry(&mut self, cx: &mut Context<Self>) {
        let (next, now) = {
            let store = self.store.borrow();
            let next = store.invites.iter().map(|i| i.ends_at).filter(|&e| e > 0).min();
            (next, (store.now_ms() / 1000) as i64)
        };
        self.invite_expiry = next.map(|end| {
            let wait = std::time::Duration::from_secs(end.saturating_sub(now).max(0) as u64);
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                this.update(cx, |this, cx| {
                    this.drop_expired_invites(end, cx);
                    this.arm_invite_expiry(cx);
                })
                .ok();
            })
        });
    }

    /// Each known inviter's bundled logo, decrypted into the Community's art.
    fn load_invite_logos(&mut self, cx: &mut Context<Self>) {
        let want: Vec<(String, vector_core::community::CommunityImage)> = {
            let store = self.store.borrow();
            store
                .invites
                .iter()
                .filter(|i| store.knows(&i.inviter))
                .filter(|i| store.art.get(&i.community_id).is_none_or(|a| a.icon.is_none()))
                .filter_map(|i| Some((i.community_id.clone(), i.icon.clone()?)))
                .collect()
        };
        if want.is_empty() {
            return;
        }
        let rx = backend::run(async move {
            let mut out = Vec::new();
            for (id, img) in want {
                if let Ok(path) = backend::images::community_image(&img, false).await {
                    out.push((id, path));
                }
            }
            out
        });
        cx.spawn(async move |this, cx| {
            let Ok(found) = rx.await else { return };
            if found.is_empty() {
                return;
            }
            this.update(cx, |this, cx| {
                let mut store = this.store.borrow_mut();
                for (id, path) in found {
                    store.art.entry(id).or_default().icon = Some(path);
                }
                drop(store);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn answer_invite(
        &mut self,
        community: String,
        accept: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let _ = window;
        self.invite_details = None;
        let (name, ends_at, now) = {
            let mut store = self.store.borrow_mut();
            let (name, ends_at) = store
                .invites
                .iter()
                .find(|i| i.community_id == community)
                .map(|i| (i.name.clone(), i.ends_at))
                .unwrap_or_default();
            store.invites.retain(|i| i.community_id != community);
            (name, ends_at, (store.now_ms() / 1000) as i64)
        };
        cx.notify();
        if !self.live {
            return;
        }
        let ended = move || ends_at != 0 && ends_at <= (vector_core::clock::now_ms() / 1000) as i64;
        if accept && ends_at != 0 && ends_at <= now {
            let _ = backend::run(backend::community::purge_expired_invites());
            return;
        }
        if !accept {
            let _ = backend::run(backend::community::decline_invite(community));
            return;
        }
        self.toast = Some((t::community_joining(name.as_str()), web_time::Instant::now()));
        let rx = backend::run(backend::community::accept_invite(community.clone()));
        cx.spawn_in(window, async move |this, cx| {
            let res = rx.await;
            this.update_in(cx, |this, window, cx| match res {
                Ok(Ok(())) => {
                    let rx = backend::run(async { backend::community::list() });
                    cx.spawn_in(window, async move |this, cx| {
                        let Ok(list) = rx.await else { return };
                        let list: Vec<data::Community> = list
                            .into_iter()
                            .filter_map(|v| serde_json::from_value(v).ok())
                            .collect();
                        this.update_in(cx, |this, window, cx| {
                            // Kicked or banned before the join landed: the community is gone again.
                            let landed = list.iter().any(|c| c.community_id == community);
                            *this.store.borrow_mut().communities.edit() = list;
                            if landed {
                                this.open_community(community, window, cx);
                            } else {
                                this.show_toast(&t::community_removed_by_admin(), cx);
                            }
                            cx.notify();
                        })
                        .ok();
                    })
                    .detach();
                }
                // An invite that ended while the join ran is simply gone, not a failure.
                Ok(Err(_)) if ended() => this.reload_invites(cx),
                Ok(Err(e)) => {
                    this.notice(&t::community_join_refused(), e, cx);
                    this.reload_invites(cx);
                }
                Err(_) => {}
            })
            .ok();
        })
        .detach();
    }

    /// A community's channels read again from the database, whose queries hide a banned author.
    fn reread_community(&mut self, community_id: &str, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        let channels: Vec<String> = {
            let store = self.store.borrow();
            store
                .chats
                .iter()
                .filter(|c| store.community_of(&c.id).is_some_and(|m| m.community_id == community_id))
                .map(|c| c.id.clone())
                .collect()
        };
        if channels.is_empty() {
            return;
        }
        let rx = backend::run(async move {
            let mut out = Vec::with_capacity(channels.len());
            for id in channels {
                let views = messaging::message_views(id.clone(), 200, 0).await;
                let lines = messaging::system_lines(&id);
                out.push((id, views, lines));
            }
            out
        });
        cx.spawn(async move |this, cx| {
            let Ok(read) = rx.await else { return };
            this.update(cx, |this, cx| {
                for (id, views, lines) in read {
                    // A ban or unban changes whose presence lines show.
                    this.store.borrow_mut().system.insert(id.clone(), lines);
                    if this.open.as_deref() == Some(id.as_str()) {
                        this.refresh_rows(true);
                    }
                    let Ok(mut views) = views else { continue };
                    views.reverse();
                    views.sort_by_key(|m| m.at);
                    this.history_done.remove(&id);
                    if let Some(chat) = this.store.borrow_mut().chat_mut(&id) {
                        chat.messages = views;
                    }
                    if this.open.as_deref() == Some(id.as_str()) {
                        this.relayout_keeping_top();
                    }
                }
                this.store.borrow_mut().resort();
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Back to Messages: the chat list returns in place of the channels.
    /// `wsOpenDmHome`: the last DM, else the first the Messages tab lists, else the bare list.
    /// A blocked sender or a waiting request is not a conversation to return to.
    fn open_dm_home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target = {
            let store = self.store.borrow();
            let home = |c: &&vector_core::chat::SerializableChat| {
                c.chat_type == vector_core::ChatType::DirectMessage
                    && !store.profiles.get(&c.id).is_some_and(|p| p.is_blocked)
                    && !store.is_request(c)
            };
            self.last_dm.as_deref().and_then(|id| store.chat(id)).filter(home).map(|c| c.id.clone()).or_else(|| {
                store
                    .chats
                    .iter()
                    .filter(|c| c.id != store.my_npub && store.listed(c) && !store.is_archived(c))
                    .find(home)
                    .map(|c| c.id.clone())
            })
        };
        match target {
            Some(id) => self.open_chat(id.into(), window, cx),
            None => {
                self.open = None;
                cx.notify();
            }
        }
    }

    /// Its own timer: an idle window draws nothing, so a sweep tied to drawing never runs.
    /// The system asking for memory back sheds every picture off screen at once.
    /// `GPUI_MEDIA_CENSUS=1`: every 10 s, to stderr, what holds memory by subsystem: the process's
    /// footprint and malloc, decoded pictures by kind, the asset cache's pictures, shaped text,
    /// the GPU atlas and the stores. Counts and bytes only.
    fn start_memory_census(window: &mut Window, cx: &mut Context<Self>) {
        if !gpui::redraw_census::on() {
            return;
        }
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(std::time::Duration::from_secs(10)).await;
                // Walking malloc's zones and asking Metal take milliseconds: off the UI thread.
                let mem = cx.background_executor().spawn(async { crate::memprobe::mem() }).await;
                gpui::redraw_census::stamp();
                let line = this.update_in(cx, |app, window, cx| {
                    let caches = app.media.borrow().dev_caches();
                    let kind = |k: &str| {
                        let c = &caches[k];
                        format!("{k} {}x {:.1} MB {}f", c["entries"], c["mb"].as_f64().unwrap_or(0.), c["frames"]) // i18n-exempt: diagnostic log
                    };
                    let (assets, asset_bytes, asset_frames) = cx.image_assets_census();
                    let (lines, line_bytes) = window.text_system().layout_census();
                    let (arena, arena_used) = cx.element_arena_census();
                    let store = app.store.borrow();
                    let messages: usize = store.chats.iter().map(|c| c.messages.len()).sum();
                    let reactions: usize = store.chats.iter().flat_map(|c| &c.messages).map(|m| m.reactions.len()).sum();
                    format!(
                        "memory census: footprint {} MB, malloc in use {} of {} MB, graphics {} MB, gpu atlas {} MB, instances {} MB | pictures: {}; {}; {}; {}; {}; video {} | assets (avatars, banners, files) {assets}x {:.1} MB {asset_frames}f | shaped lines {lines} {:.1} MB | element arena {:.1} MB, last frame {:.1} MB | chats {} messages {messages} reactions {reactions} profiles {}", // i18n-exempt: diagnostic log
                        mem["footprint"], mem["malloc_in_use"], mem["malloc_allocated"], mem["graphics"], mem["gpu_atlas"], mem["gpu_instances"],
                        kind("custom"), kind("images"), kind("thumbs"), kind("linked"), kind("streams"), caches["video_clips"],
                        asset_bytes as f64 / 1048576.,
                        line_bytes as f64 / 1048576.,
                        arena as f64 / 1048576.,
                        arena_used as f64 / 1048576.,
                        store.chats.len(),
                        store.profiles.len(),
                    )
                });
                match line {
                    Ok(line) => eprintln!("{line}"),
                    Err(_) => break,
                }
                let Ok(gpui_side) = this.update(cx, |app, _| crate::memprobe::store_heap(&app.store.borrow())) else { break };
                let core_side = crate::memprobe::core_heap();
                let (pooled, open, planes) = vector_core::community::transport::plane_census();
                let mut plane_relays = 0;
                for plane in &planes {
                    plane_relays += plane.relays().await.len();
                }
                let relays = match vector_core::nostr_client() {
                    Some(client) => client.relays().await.len(),
                    None => 0,
                };
                let Ok((md_bytes, md_chats)) = this.update(cx, |_, _| crate::markdown::cache::held()) else { break };
                // SAFETY: reads the bundled SQLite's process-wide allocation counters.
                let (sqlite, sqlite_peak) = unsafe { (rusqlite::ffi::sqlite3_memory_used(), rusqlite::ffi::sqlite3_memory_highwater(0)) };
                let (loads, reloads, reload_max) = gpui::redraw_census::image_loads_take();
                #[cfg(target_os = "macos")]
                let (vt_opened, vt_max, vt_pooled) = crate::vt::census_take();
                #[cfg(not(target_os = "macos"))]
                let (vt_opened, vt_max, vt_pooled) = (0, 0, 0);
                eprintln!(
                    "picture census: loads {loads}, of evicted pictures {reloads} (largest {:.1} MB) | hardware decoders opened {vt_opened} (largest {:.1} MP), pooled {vt_pooled}", // i18n-exempt: diagnostic log
                    reload_max as f64 / 1048576., vt_max as f64 / 1e6,
                );
                let Ok(events) = this.update(cx, |app, _| {
                    let mut by = std::mem::take(&mut app.full_redraw_events).into_iter().collect::<Vec<_>>();
                    by.sort_by(|a, b| b.1.cmp(&a.1));
                    by.iter().take(12).map(|(n, c)| format!("{n} {c}")).collect::<Vec<_>>().join(", ")
                }) else { break };
                eprintln!("events that redrew the whole window: {events}"); // i18n-exempt: diagnostic log
                eprintln!(
                    "heap census: {gpui_side} | {core_side} | transport chosen {:?}, running {:?} | relays {relays}, planes pooled {pooled} open {open} on {plane_relays} relays | sqlite {:.1} MB (peak {:.1}) | markdown {:.1} MB in {md_chats} chats", // i18n-exempt: diagnostic log
                    vector_core::transport::preference(), vector_core::transport::host::active().map(|a| a.kind),
                    sqlite as f64 / 1048576., sqlite_peak as f64 / 1048576., md_bytes as f64 / 1048576.,
                );
            }
        })
        .detach();
    }

    fn start_sweeps(window: &mut Window, cx: &mut Context<Self>) {
        let handle = window.window_handle();
        let this = cx.entity().downgrade();
        cx.on_memory_warning(move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                let _ = this.update(cx, |this, cx| this.shed_pictures(window, cx));
            });
        })
        .detach();
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(std::time::Duration::from_secs(15)).await;
                if this.update_in(cx, |this, window, cx| this.sweep_pictures(true, window, cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// Decoded pictures off screen for a while, out of memory and off the GPU; `timed`, GPUI's
    /// own image cache too.
    fn sweep_pictures(&mut self, timed: bool, window: &mut Window, cx: &mut Context<Self>) {
        const IDLE: std::time::Duration = std::time::Duration::from_secs(60);
        let (gone, frames, released) = {
            let mut media = self.media.borrow_mut();
            let released = timed && media.videos.let_go();
            let gone = media.sweep(IDLE, |image| window.image_on_screen(image));
            (gone, std::mem::take(&mut media.videos.retired), released)
        };
        let any = released || !gone.is_empty() || !frames.is_empty();
        for image in gone {
            let _ = window.drop_image(image);
        }
        {
            let store = self.store.borrow();
            let mut retired = std::mem::take(&mut *store.banner_retired.borrow_mut());
            // A closed Community's banner goes too: the next open reads its bake again.
            if self.community.is_none()
                && let Some((_, Some(image))) = store.banner_shown.borrow_mut().take()
            {
                retired.push(image);
            }
            for image in retired {
                let _ = window.drop_image(image);
            }
        }
        for old in frames {
            let _ = window.drop_image(old.clone());
            self.media.borrow_mut().videos.recycle(old);
        }
        if timed {
            cx.evict_idle_images(IDLE, Some(window));
        }
        if any {
            crate::trim::soon();
        }
    }

    fn shed_pictures(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let gone = self.media.borrow_mut().sweep(std::time::Duration::ZERO, |image| window.image_on_screen(image));
        for image in gone {
            let _ = window.drop_image(image);
        }
        cx.evict_idle_images(std::time::Duration::ZERO, Some(window));
        crate::trim::soon();
    }

    fn leave_community(&mut self) {
        if self.community.take().is_some() {
            self.open = None;
            if self.live {
                messaging::set_active_chat(None);
            }
        }
    }

    /// A dragged channel landed: shown in its new place at once, then published; the list
    /// re-reads what the Community kept once the move lands.
    fn drop_channel(&mut self, moved: String, at: crate::community::DropAt, cx: &mut Context<Self>) {
        use crate::community::DropAt;
        let Some(cid) = self.community.as_ref().map(|v| v.id.clone()) else { return };
        let (category, index) = {
            let mut store = self.store.borrow_mut();
            let Some(com) = store.communities.edit().iter_mut().find(|c| c.community_id == cid) else { return };
            let Some(from) = com.channels.iter().position(|c| c.channel_id == moved) else { return };
            let (category, index) = match &at {
                DropAt::Into(cat) => (Some(cat.clone()), 0),
                DropAt::Before(t) | DropAt::After(t) => {
                    let Some(cat) = com.channel(t).map(|c| c.category_id.clone()) else { return };
                    let group: Vec<&str> = com.channels.iter().filter(|c| c.channel_id != moved && c.category_id == cat).map(|c| c.channel_id.as_str()).collect();
                    let Some(i) = group.iter().position(|c| c == t) else { return };
                    (cat, i + usize::from(matches!(at, DropAt::After(_))))
                }
            };
            let was = com.channels.iter().filter(|c| c.category_id == category).position(|c| c.channel_id == moved);
            if com.channels[from].category_id == category && was == Some(index) {
                return;
            }
            let mut ch = com.channels.remove(from);
            ch.category_id = category.clone();
            let group: Vec<usize> = com.channels.iter().enumerate().filter(|(_, c)| c.category_id == category).map(|(i, _)| i).collect();
            let to = group.get(index).copied().or_else(|| group.last().map(|i| i + 1)).unwrap_or(com.channels.len());
            com.channels.insert(to, ch);
            (category, index)
        };
        crate::pane::notify(&self.panes.side, cx);
        cx.notify();
        if !self.live {
            return;
        }
        let rx = backend::run(backend::community::move_channel(cid, moved, category, index));
        self.after_move(rx, cx);
    }

    /// A dragged Category landed before or after another: shown at once, then published.
    fn drop_category(&mut self, moved: String, target: String, before: bool, cx: &mut Context<Self>) {
        if moved == target {
            return;
        }
        let Some(cid) = self.community.as_ref().map(|v| v.id.clone()) else { return };
        let index = {
            let mut store = self.store.borrow_mut();
            let Some(com) = store.communities.edit().iter_mut().find(|c| c.community_id == cid) else { return };
            let Some(from) = com.categories.iter().position(|k| k.category_id == moved) else { return };
            let k = com.categories.remove(from);
            let Some(t) = com.categories.iter().position(|k| k.category_id == target) else {
                com.categories.insert(from, k);
                return;
            };
            let index = t + usize::from(!before);
            com.categories.insert(index, k);
            if index == from {
                return;
            }
            index
        };
        crate::pane::notify(&self.panes.side, cx);
        cx.notify();
        if !self.live {
            return;
        }
        let rx = backend::run(backend::community::move_category(cid, moved, index));
        self.after_move(rx, cx);
    }

    /// A move published: the Community's own order read back, or why it didn't land.
    fn after_move(&mut self, rx: futures::channel::oneshot::Receiver<Result<(), String>>, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let res = rx.await;
            this.update(cx, |this, cx| {
                if let Ok(Err(e)) = res {
                    this.notice(&t::community_move_failed(), e, cx);
                }
                this.reload_communities(cx);
            })
            .ok();
        })
        .detach();
    }

    fn reload_communities(&mut self, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        let open = self.community.as_ref().map(|v| v.id.clone());
        let rx = backend::run(async move {
            let named = open.map(|id| {
                let n = backend::community::nicknames(&id);
                (id, n)
            });
            (
                backend::community::list(),
                named,
                backend::community::hidden_banners(),
            )
        });
        cx.spawn(async move |this, cx| {
            let Ok((list, named, hidden)) = rx.await else {
                return;
            };
            let list: Vec<data::Community> = list
                .into_iter()
                .filter_map(|v| serde_json::from_value(v).ok())
                .collect();
            this.update(cx, |this, cx| {
                // A refresh that read back what is shown redraws nothing.
                let changed = {
                    let mut store = this.store.borrow_mut();
                    let mut changed = *store.communities != list || store.hidden_banners != hidden;
                    *store.communities.edit() = list;
                    store.hidden_banners = hidden;
                    if let Some((id, n)) = named {
                        changed |= store.nicknames.get(&id) != Some(&n);
                        store.nicknames.edit().insert(id, n);
                    }
                    changed
                };
                this.resolve_art(None, cx);
                this.prefetch_banners(cx);
                this.prefetch_rosters(cx);
                let gone = this
                    .community
                    .as_ref()
                    .is_some_and(|v| this.store.borrow().community(&v.id).is_none());
                if gone {
                    this.leave_community();
                }
                if changed || gone || !*QUIET_REFRESH {
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn open_profile(&mut self, npub: String, cx: &mut Context<Self>) {
        cx.hold_next_frame(OPEN_HOLD);
        let back = self.open.take();
        self.new_chat = None;
        if self.live {
            backend::prefs::refresh(npub.clone());
            let watched = npub.clone();
            self.profile_poll = Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(std::time::Duration::from_secs(30)).await;
                    let open = this.update(cx, |this, _| this.profile.as_ref().is_some_and(|p| p.npub == watched));
                    if !open.unwrap_or(false) {
                        return;
                    }
                    if backend::notify::focused() {
                        backend::prefs::refresh(watched.clone());
                    }
                }
            }));
        }
        self.profile = Some(crate::profile::Screen::new(npub.clone(), back));
        cx.notify();
        if !self.live {
            // Fixtures: VECTOR_BADGES=invites,fawkes,bug,v2026 (counts; 0 for none) on our own profile.
            if let Ok(spec) = std::env::var("VECTOR_BADGES")
                && npub == self.store.borrow().my_npub
            {
                let n: Vec<u32> = spec
                    .split(',')
                    .map(|v| v.trim().parse().unwrap_or(0))
                    .collect();
                let at = |i: usize| n.get(i).copied().unwrap_or(0);
                if let Some(p) = self.profile.as_mut() {
                    p.badges = backend::badges::Badges {
                        invites: at(0),
                        fawkes: at(1) > 0,
                        bug: at(2) as u8,
                        v2026: at(3) > 0,
                    };
                }
            }
            return;
        }
        self.load_profile_badges(npub, cx);
    }

    /// The open profile's badges, read again when ours change.
    fn load_profile_badges(&mut self, npub: String, cx: &mut Context<Self>) {
        let mine = npub == self.store.borrow().my_npub;
        let rx = backend::run(backend::badges::of(npub.clone(), mine));
        cx.spawn(async move |this, cx| {
            let Ok(badges) = rx.await else { return };
            this.update(cx, |this, cx| {
                if let Some(p) = this.profile.as_mut().filter(|p| p.npub == npub) {
                    p.badges = badges;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn on_profile(
        &mut self,
        act: crate::profile::Act,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::profile::Act;
        let Some(p) = self.profile.as_mut() else {
            return;
        };
        let npub = p.npub.clone();
        match act {
            Act::Mention(who) => {
                let at = gpui::Bounds::new(window.mouse_position(), gpui::size(px(0.), px(0.)));
                self.show_mini(who, None, Some(at), cx)
            }
            Act::Link(url) => self.follow_url(&url, window, cx),
            Act::Back => {
                let back = p.back.clone();
                self.profile = None;
                match back {
                    Some(id) => self.open_chat(id, window, cx),
                    None => cx.notify(),
                }
            }
            Act::Message => self.open_chat(npub.into(), window, cx),
            Act::ToggleMute => {
                if !self.live {
                    if let Some(chat) = self.store.borrow_mut().chat_mut(&npub) {
                        chat.muted = !chat.muted;
                    }
                    cx.notify();
                    return;
                }
                let rx = backend::run(backend::prefs::toggle_mute(npub.clone()));
                cx.spawn(async move |this, cx| {
                    let Ok(Some(muted)) = rx.await else { return };
                    this.update(cx, |this, cx| {
                        if let Some(chat) = this.store.borrow_mut().chat_mut(&npub) {
                            chat.muted = muted;
                        }
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
            Act::Share | Act::CopyNpub => {
                let (text, done) = if act == Act::Share {
                    (
                        format!("https://vectorapp.io/profile/{npub}"),
                        t::profile_link_copied(),
                    )
                } else {
                    (npub.clone(), t::profile_npub_copied())
                };
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                p.copied = Some((act, web_time::Instant::now()));
                self.show_toast(&done, cx);
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(2010))
                        .await;
                    this.update(cx, |_, cx| cx.notify()).ok();
                })
                .detach();
            }
            Act::More => {
                if p.more_closed.take().is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(250)) {
                    return;
                }
                p.more_open = !p.more_open;
                cx.notify();
            }
            Act::CloseMore => {
                if p.more_open {
                    p.more_open = false;
                    p.more_closed = Some(web_time::Instant::now());
                    cx.notify();
                }
            }
            Act::Nickname => {
                p.more_open = false;
                let input = cx.new(|cx| {
                    TextInput::new(t::profile_nickname(), cx)
                        .with_look(kit::field_look())
                        .keep_on_submit()
                        .submit_empty()
                });
                cx.subscribe_in(&input, window, |app, _, _: &SendText, window, cx| {
                    app.answer_popup(true, window, cx)
                })
                .detach();
                cx.subscribe_in(&input, window, |app, _, _: &CancelInput, window, cx| {
                    app.answer_popup(false, window, cx)
                })
                .detach();
                window.focus(&input.focus_handle(cx), cx);
                let mut popup = kit::Popup::notice(t::profile_nickname_title());
                popup.icon = None;
                popup.confirm = t::dialog_confirm();
                popup.cancel = Some(t::dialog_cancel());
                popup.input = Some(input);
                self.popup = Some((popup, PopupAct::Nickname { npub }));
                cx.notify();
            }
            Act::Block => {
                p.more_open = false;
                let blocked = self
                    .store
                    .borrow()
                    .profiles
                    .get(&npub)
                    .is_some_and(|p| p.is_blocked);
                if blocked {
                    self.set_blocked(npub, false, cx);
                } else {
                    let mut popup = kit::Popup::notice(t::block_user_title());
                    popup.text = Some(t::block_user_text());
                    popup.confirm = t::dialog_confirm();
                    popup.cancel = Some(t::dialog_cancel());
                    self.popup = Some((popup, PopupAct::Block { npub }));
                    cx.notify();
                }
            }
            Act::SetStatus => self.open_status(window, cx),
            Act::Qr => self.show_profile_qr(&npub, window, cx),
            Act::Edit => {
                let Some(me) = self.store.borrow().me().cloned() else {
                    return;
                };
                let look = crate::composer::Look {
                    line_height: px(20.),
                    color: c(TEXT),
                    ..kit::field_look()
                };
                let name = cx.new(|cx| {
                    let mut i = TextInput::new("", cx)
                        .with_look(look.clone())
                        .centered()
                        .keep_on_submit();
                    i.set_text(&me.name, cx);
                    i
                });
                let bio = cx.new(|cx| {
                    let mut i = TextInput::new("", cx)
                        .with_look(look)
                        .centered()
                        .multiline(px(100000.))
                        .keep_on_submit();
                    i.set_text(me.about(), cx);
                    i
                });
                for input in [&name, &bio] {
                    cx.subscribe(input, |_, _, _: &crate::composer::InputChanged, cx| {
                        cx.notify()
                    })
                    .detach();
                }
                window.focus(&name.focus_handle(cx), cx);
                p.edit = Some(crate::profile::Edit {
                    name,
                    bio,
                    removed_banner: false,
                    snap_name: me.name.trim().to_string(),
                    snap_about: me.about().trim().to_string(),
                    avatar: None,
                    banner: None,
                });
                cx.notify();
            }
            Act::RemoveBanner => {
                if let Some(e) = p.edit.as_mut() {
                    e.removed_banner = true;
                }
                cx.notify();
            }
            Act::Pick(banner) => self.pick_picture(banner, window, cx),
            Act::ExitEdit(cancel) => {
                let Some(mut e) = p.edit.take() else { return };
                cx.notify();
                if cancel {
                    return;
                }
                for (pick, banner) in [(e.avatar.take(), false), (e.banner.take(), true)] {
                    if let Some(pick) = pick {
                        self.save_picture(&npub, pick, banner, cx);
                    }
                }
                let name = e.name.read(cx).text().trim().to_string();
                let about = e.bio.read(cx).text().trim().to_string();
                let (name_changed, about_changed) = (name != e.snap_name, about != e.snap_about);
                if let Some(me) = self.store.borrow_mut().profiles.edit().get_mut(&npub) {
                    me.name = name.clone();
                    me.set_about(about.clone());
                    if e.removed_banner {
                        me.clear_banner();
                    }
                }
                self.show_toast(&t::profile_saved(), cx);
                if !self.live || !(name_changed || about_changed || e.removed_banner) {
                    return;
                }
                // Empty leaves a field as it is; a blank clears it.
                let name = if name_changed { name } else { String::new() };
                let banner = if e.removed_banner {
                    " ".to_string()
                } else {
                    String::new()
                };
                let about = if about_changed {
                    if about.is_empty() {
                        " ".to_string()
                    } else {
                        about
                    }
                } else {
                    String::new()
                };
                let rx = backend::run(vector_core::profile::sync::update_profile(
                    name,
                    String::new(),
                    banner,
                    about,
                    &sync::ProfileHandler,
                ));
                cx.spawn(async move |this, cx| {
                    if let Ok(true) = rx.await {
                        return;
                    }
                    this.update(cx, |this, cx| {
                        let mut popup = kit::Popup::notice(t::profile_update_failed());
                        popup.text =
                            Some(t::profile_update_failed_text());
                        this.popup = Some((popup, PopupAct::Notice));
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
            Act::Switcher => {
                if self.switcher.is_some() {
                    self.close_switcher(cx);
                } else {
                    self.open_switcher(cx);
                }
            }
            Act::Badge(which) => {
                self.badge_card = Some(crate::badgecard::Card::of(which, p.badges));
                cx.notify();
            }
            Act::SwitcherEdit => {
                if let Some(s) = self.switcher.as_mut() {
                    s.editing = !s.editing;
                    let editing = s.editing;
                    if let Some(p) = self.profile.as_mut() {
                        p.switcher = Some(editing);
                    }
                    cx.notify();
                }
            }
        }
    }

    fn show_profile_qr(&mut self, npub: &str, window: &mut Window, cx: &mut Context<Self>) {
        let side = (((self.vw * 0.72).min(320.) - 32.) * window.scale_factor()).round() as u32;
        if let Some(image) = crate::qr::image(&format!("https://vectorapp.io/profile/{npub}"), side) {
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            self.qr = Some((image, focus));
            cx.notify();
        }
    }

    /// `openQrScanner`: needs a camera decoder this client doesn't carry yet.
    fn open_switcher(&mut self, cx: &mut Context<Self>) {
        let active = self.store.borrow().my_npub.clone();
        if !self.live {
            let rows = self.fixture_accounts();
            self.show_switcher(rows, active, false, cx);
            return;
        }
        let rx = backend::run(async { (account::accounts(), account::account_cap()) });
        cx.spawn(async move |this, cx| {
            let Ok((accounts, cap)) = rx.await else {
                return;
            };
            this.update(cx, |this, cx| {
                let at_cap = accounts.len() >= cap;
                let rows = accounts
                    .into_iter()
                    .map(|a| crate::switcher::Row {
                        npub: a.npub,
                        name: a.name,
                        avatar: a.avatar.map(Into::into),
                    })
                    .collect();
                this.show_switcher(rows, active, at_cap, cx);
            })
            .ok();
        })
        .detach();
    }

    fn open_settings(&mut self, cat: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        cx.hold_next_frame(OPEN_HOLD);
        use crate::settings::{Home, Settings};
        let slim = self.is_slim;
        let search = cx.new(|cx| TextInput::new(t::search(), cx).with_look(settings_search_look(slim)));
        cx.subscribe_in(
            &search,
            window,
            |_, _, _: &crate::composer::InputChanged, _, cx| cx.notify(),
        )
        .detach();
        let seen = backend::device::get("settings_seen")
            .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
            .unwrap_or_default();
        let sql_keys: Vec<(&'static str, bool)> = crate::settings::toggles()
            .filter_map(|t| match t.home {
                Home::Sql(default) => Some((t.key, default)),
                _ => None,
            })
            .collect();
        let sql = if self.live {
            backend::prefs::sql_bools(&sql_keys)
        } else {
            sql_keys.iter().map(|(_, d)| *d).collect()
        };
        let mut on: HashMap<&'static str, bool> =
            sql_keys.iter().map(|(k, _)| *k).zip(sql).collect();
        on.insert("encryption", self.security.update(cx, |f, _| f.sync()));
        for t in crate::settings::toggles() {
            if let Home::Device(yes, no, default) = t.home {
                on.insert(
                    t.key,
                    match backend::device::get(t.key) {
                        Some(v) if v == yes => true,
                        Some(v) if v == no => false,
                        _ => default,
                    },
                );
            }
        }
        let synced = if self.live {
            Some(backend::prefs::synced_settings())
        } else {
            None
        };
        #[cfg(target_os = "android")]
        on.insert("gallery_shown", !vector_media::android::storage::gallery_hidden());
        on.insert("advanced", synced.as_ref().is_some_and(|s| s.advanced));
        on.insert("players", !self.store.borrow().players_off);
        on.insert(
            "streamer_on",
            synced.as_ref().is_some_and(|s| s.streamer.on),
        );
        on.insert(
            "streamer_wallpapers",
            synced.as_ref().is_none_or(|s| s.streamer.hide_wallpapers),
        );
        let me = self.store.borrow().my_npub.clone();
        on.insert(
            "stream_consent",
            self.store
                .borrow()
                .profiles
                .get(&me)
                .is_some_and(|p| p.stream_consent),
        );
        let theme = if self.live {
            backend::prefs::sql("theme")
        } else {
            None
        }
        .unwrap_or_else(|| "vector".into());
        let notif_privacy = if self.live {
            backend::prefs::sql("notif_content_privacy")
        } else {
            None
        }
        .unwrap_or_else(|| "full".into());
        self.profile = None;
        self.new_chat = None;
        self.switcher = None;
        self.settings = Some(Settings {
            cat,
            search,
            scroll: gpui::ScrollHandle::new(),
            offers: crate::settings::Offers {
                voice: self.live || std::env::var_os("VECTOR_TRANSCRIPT").is_some(),
                routing: vector_core::transport::supported().len() > 1,
                updates: crate::settings::UPDATES,
            },
            theme,
            open_select: None,
            on,
            flipped: HashSet::new(),
            streamer_notif: synced
                .map(|s| s.streamer.notif)
                .unwrap_or_else(|| "none".into()),
            notif_privacy,
            auto_lock: self.autolock.minutes().to_string(),
            storage: None,
            relays: None,
            servers: None,
            clock: None,
            dialog: None,
            sec_kind: self.security.read(cx).kind().to_string(),
            bio_supported: self.live && backend::biometric::supported(),
            signer: if self.live {
                backend::bunker::status()
            } else {
                std::env::var("VECTOR_SIGNER").ok()
            }
            .map(|npub| (npub, vector_core::bunker_state().as_label()))
            .or_else(|| {
                let (npub, installed) = backend::nip55::status().filter(|_| self.live)?;
                Some((npub, if installed { "online" } else { "offline" }))
            }),
            signer_offline: self.live && backend::nip55::status().is_some(),
            sec_advanced: false,
            updates: self.updates.clone(),
            audio: None,
            battery: crate::settings::Battery::read(),
            push: if self.live { backend::push::status() } else { None },
            sliders: Default::default(),
            dragging: Default::default(),
            donut: Default::default(),
            auto_limit: if self.live {
                backend::prefs::sql("max_auto_download_bytes")
                    .and_then(|v| v.parse().ok())
                    .filter(|v: &u64| *v > 0)
            } else {
                None
            }
            .unwrap_or(10_485_760),
            video_quality: crate::message::video_quality(),
            clearing: false,
            moving: None,
            notif_sound: if self.live {
                backend::prefs::sql("notif_sound")
            } else {
                None
            }
            .unwrap_or_else(|| "default".into()),
            sound_custom: false,
            blocked: None,
            voice: None,
            seen: seen.into_iter().collect(),
            jumped: None,
            net: Default::default(),
            book: Default::default(),
            slim: self.is_slim,
            slim_open: None,
            narrow: false,
            phone: false,
            slim_geo: Default::default(),
            langs: Default::default(),
            translate: self.translate_view.clone(),
            slim_shut: Vec::new(),
            slim_scroll: gpui::ScrollHandle::new(),
        });
        self.load_routing(window, cx);
        self.load_blocked(cx);
        self.load_audio(cx);
        self.load_voice(cx);
        self.load_storage(cx);
        self.load_network(cx);
        if self.settings.as_ref().is_some_and(|s| s.cat == "appearance") {
            self.load_languages(false, cx);
        }
        self.mark_settings_seen(None);
        cx.notify();
    }

    /// `renderBlossomInfo`: what is held paints first, then the document, then the stats it moved.
    fn load_server_dialog(&mut self, url: String, enabled: bool, cx: &mut Context<Self>) {
        use crate::serverinfo::Load;
        fn with(app: &mut VectorApp, url: &str, f: impl FnOnce(&mut crate::netdialog::NetDialog)) {
            let Some(d) = app.settings.as_mut().and_then(|s| s.dialog.as_mut()) else { return };
            if matches!(d, crate::netdialog::NetDialog::Server { info, .. } if info.url == url) {
                f(d);
            }
        }
        if !self.live {
            let demo = self.store.borrow().fixture_servers.get(&url).cloned().unwrap_or_default();
            with(self, &url, |d| {
                let crate::netdialog::NetDialog::Server { stats, doc, caps, .. } = d else { return };
                *stats = Some(demo["stats"].clone()).filter(|v| v.is_object());
                *doc = Load::Ok(Some(demo["info"].clone()).filter(|v| v.is_object()));
                *caps = Load::Ok(demo["caps"].as_array().cloned().unwrap_or_default());
            });
            return;
        }
        let (u, e) = (url.clone(), enabled);
        let rx = backend::run(async move {
            let caps = backend::network::server_caps(u.clone()).await;
            let snap = backend::network::server_snapshot(u.clone(), e).await;
            (caps, snap)
        });
        let (u, e) = (url.clone(), enabled);
        let fresh = backend::run(async move {
            let doc = backend::network::server_info(u.clone()).await;
            let stats = backend::network::server_stats(u, e).await;
            (doc, stats)
        });
        cx.spawn(async move |this, cx| {
            if let Ok((caps, (held, stats, status))) = rx.await {
                this.update(cx, |app, cx| {
                    with(app, &url, |d| {
                        let crate::netdialog::NetDialog::Server { info, stats: s, doc, caps: c, .. } = d else { return };
                        *c = match caps {
                            Ok(list) => Load::Ok(list),
                            Err(_) => Load::Error,
                        };
                        *s = stats;
                        info.status = status;
                        if held.is_some() {
                            *doc = Load::Ok(held);
                        }
                    });
                    cx.notify();
                })
                .ok();
            }
            let Ok((doc, (stats, status))) = fresh.await else { return };
            this.update(cx, |app, cx| {
                with(app, &url, |d| {
                    let crate::netdialog::NetDialog::Server { info, stats: s, doc: dd, .. } = d else { return };
                    *dd = match doc {
                        Ok(v) => Load::Ok(v),
                        Err(_) => Load::Error,
                    };
                    *s = stats;
                    info.status = status;
                });
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn on_net(&mut self, act: crate::netdialog::Act, _window: &mut Window, cx: &mut Context<Self>) {
        use crate::netdialog::{Act, NetDialog};
        let Some(s) = self.settings.as_mut() else {
            return;
        };
        let Some(d) = s.dialog.as_mut() else { return };
        cx.notify();
        match (act, d) {
            (Act::Close, _) => s.dialog = None,
            (Act::Mode(m), NetDialog::AddRelay { mode, .. }) => *mode = m,
            (Act::Add, NetDialog::AddRelay { input, mode }) => {
                let typed = input.read(cx).text().trim().to_string();
                if typed.is_empty() {
                    let mut popup = kit::Popup::notice(t::settings_relay_invalid());
                    popup.icon = None;
                    popup.text = Some(t::settings_relay_empty());
                    self.popup = Some((popup, PopupAct::Notice));
                    return;
                }
                // Plain ws:// only for .i2p and .onion hosts, where the network encrypts end to end.
                let lower = typed.to_lowercase();
                let tls = lower.starts_with("wss://");
                let bare = typed
                    .get(
                        if tls {
                            6
                        } else if lower.starts_with("ws://") {
                            5
                        } else {
                            0
                        }..,
                    )
                    .unwrap_or("")
                    .to_string();
                let host = bare
                    .split(['/', ':', '?', '#'])
                    .next()
                    .unwrap_or("")
                    .to_lowercase();
                let native = host.ends_with(".i2p") || host.ends_with(".onion");
                let url = format!("{}{bare}", if native && !tls { "ws://" } else { "wss://" });
                let mode = mode.to_string();
                let rx = backend::run(async move {
                    backend::network::add_custom_relay(url, Some(mode))
                        .await
                        .map(|_| ())
                });
                cx.spawn(async move |this, cx| {
                    let result = rx.await.unwrap_or_else(|_| Err("cancelled".into()));
                    this.update(cx, |this, cx| {
                        match result {
                            Ok(()) => {
                                if let Some(s) = this.settings.as_mut() {
                                    s.dialog = None;
                                }
                            }
                            Err(e) => {
                                let mut popup = kit::Popup::notice(t::settings_relay_add_failed());
                                popup.icon = None;
                                popup.text = Some(e.into());
                                this.popup = Some((popup, PopupAct::Notice));
                            }
                        }
                        this.load_network(cx);
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
            (Act::ToggleModeList, NetDialog::Relay { mode_open, .. }) => *mode_open = !*mode_open,
            (Act::RelayMode(m), NetDialog::Relay { row, mode_open, .. }) => {
                *mode_open = false;
                if row.is_default || row.mode == m {
                    return;
                }
                row.mode = m.to_string();
                let (url, mode) = (row.url.clone(), m.to_string());
                self.net_change(
                    backend::run(async move {
                        backend::network::update_relay_mode(url, mode)
                            .await
                            .map(|_| ())
                    }),
                    false,
                    cx,
                );
            }
            (
                Act::CopyLogs,
                NetDialog::Relay {
                    row, logs, copied, ..
                },
            ) => {
                let text = logs
                    .iter()
                    .map(|l| {
                        let at = crate::dates::at_secs(l.timestamp as i64)
                            .map(|t| crate::dates::time(&t, crate::dates::Clock::SECONDS))
                            .unwrap_or_default();
                        // i18n-exempt: diagnostic log copied for support
                        format!("[{at}] {}: {}", l.level.to_uppercase(), l.message)
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(format!(
                    // i18n-exempt: diagnostic log copied for support
                    "Relay: {}\n\n{text}",
                    row.url
                )));
                *copied = true;
            }
            (Act::RelayAction, NetDialog::Relay { row, .. }) => {
                let url = row.url.clone();
                if row.is_default && row.enabled {
                    let mut popup = kit::Popup::notice(t::settings_relay_disable_title());
                    popup.text = Some(t::settings_relay_disable_text());
                    popup.confirm = t::dialog_confirm();
                    popup.cancel = Some(t::dialog_cancel());
                    self.popup = Some((popup, PopupAct::DisableRelay { url }));
                } else if row.is_default {
                    self.net_change(
                        backend::run(async move {
                            backend::network::toggle_default_relay(url, true)
                                .await
                                .map(|_| ())
                        }),
                        true,
                        cx,
                    );
                } else {
                    let mut popup = kit::Popup::notice(t::settings_relay_remove_title());
                    popup.text = Some(t::settings_relay_remove_text(crate::settings::host(&url)));
                    popup.confirm = t::dialog_confirm();
                    popup.cancel = Some(t::dialog_cancel());
                    self.popup = Some((popup, PopupAct::RemoveRelay { url }));
                }
            }
            (Act::ChartHover(i), NetDialog::Server { chart, .. }) => chart.hover = i,
            (Act::Alias(a), _) => return self.alias_act(a, _window, cx),
            (Act::ServerAction, NetDialog::Server { info, .. }) => {
                let url = info.url.clone();
                if info.is_custom {
                    let mut popup = kit::Popup::notice(t::settings_server_remove_title());
                    popup.text = Some(t::settings_server_remove_text(url.as_str()));
                    popup.confirm = t::dialog_confirm();
                    popup.cancel = Some(t::dialog_cancel());
                    self.popup = Some((popup, PopupAct::RemoveServer { url }));
                } else {
                    let enabled = !info.enabled;
                    info.enabled = enabled;
                    self.net_change(
                        backend::run(
                            async move { backend::network::toggle_server(url, enabled).await },
                        ),
                        false,
                        cx,
                    );
                }
            }
            _ => {}
        }
    }

    /// Apply a relay or server change, then reread the lists; `close` ends the dialog on success.
    fn net_change(
        &mut self,
        rx: futures::channel::oneshot::Receiver<Result<(), String>>,
        close: bool,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err("cancelled".into()));
            this.update(cx, |this, cx| {
                match result {
                    Ok(()) if close => {
                        if let Some(s) = this.settings.as_mut() {
                            s.dialog = None;
                        }
                    }
                    Ok(()) => {}
                    Err(e) => {
                        let mut popup = kit::Popup::notice(t::settings_error());
                        popup.text = Some(e.into());
                        this.popup = Some((popup, PopupAct::Notice));
                    }
                }
                this.load_network(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The relay dialog's status, ping and log, every second while it is open.
    fn refresh_relay_dialog(&mut self, cx: &mut Context<Self>) {
        use crate::netdialog::NetDialog;
        let Some(NetDialog::Relay { row, .. }) =
            self.settings.as_ref().and_then(|s| s.dialog.as_ref())
        else {
            return;
        };
        if !self.live {
            return;
        }
        let url = row.url.clone();
        let rx = backend::run(async move {
            vector_core::db::scoped(async move {
                let row = backend::network::relay_rows()
                    .await
                    .into_iter()
                    .find(|r| r.url.eq_ignore_ascii_case(&url));
                (
                    row,
                    backend::network::relay_metrics_of(&url),
                    backend::network::relay_logs_of(&url),
                )
            })
            .await
        });
        cx.spawn(async move |this, cx| {
            let Ok((fresh, m, l)) = rx.await else { return };
            let open = this
                .update(cx, |this, cx| {
                    let Some(Some(NetDialog::Relay {
                        row, metrics, logs, ..
                    })) = this.settings.as_mut().map(|s| s.dialog.as_mut())
                    else {
                        return false;
                    };
                    if let Some(f) = fresh {
                        row.status = f.status;
                        row.enabled = f.enabled;
                    }
                    *metrics = m;
                    *logs = l;
                    cx.notify();
                    true
                })
                .unwrap_or(false);
            if open {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(1))
                    .await;
                this.update(cx, |this, cx| this.refresh_relay_dialog(cx))
                    .ok();
            }
        })
        .detach();
    }

    /// Read the relay and server lists and the clock, and keep them fresh while Network shows.
    fn load_network(&mut self, cx: &mut Context<Self>) {
        if !self.live {
            if let Some(s) = self.settings.as_mut() {
                let (relays, servers) = fixture_network();
                s.relays = Some(relays);
                s.servers = Some(servers);
                self.routes_settle(cx);
                let Some(s) = self.settings.as_mut() else { return };
                s.clock = Some(vector_core::clock::Status {
                    decentralised: true,
                    measured_offset_ms: 0,
                    offset_ms: 0,
                    answered: 0,
                    agreeing: 0,
                    checked_at: 0,
                });
            }
            return;
        }
        let rx = backend::run(async {
            vector_core::db::scoped(async {
                (
                    backend::network::relay_rows().await,
                    backend::network::server_rows(),
                    vector_core::clock::status(),
                )
            })
            .await
        });
        cx.spawn(async move |this, cx| {
            let Ok((relays, servers, clock)) = rx.await else {
                return;
            };
            let again = this
                .update(cx, |this, cx| {
                    let Some(s) = this.settings.as_mut() else {
                        return false;
                    };
                    s.relays = Some(relays);
                    s.servers = Some(servers);
                    s.clock = Some(clock);
                    let network = s.cat == "network";
                    this.routes_settle(cx);
                    cx.notify();
                    network
                })
                .unwrap_or(false);
            if again {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(2))
                    .await;
                this.update(cx, |this, cx| {
                    if this.settings.as_ref().is_some_and(|s| s.cat == "network") {
                        this.load_network(cx);
                    }
                })
                .ok();
            }
        })
        .detach();
    }

    /// The Voice page's models and switches. A selection that is gone or can't run here falls
    /// back as `loadWhisperModels` does.
    fn load_voice(&mut self, cx: &mut Context<Self>) {
        if !self.settings.as_ref().is_some_and(|s| s.offers.voice) {
            return;
        }
        fn read() -> (Vec<backend::transcribe::Model>, u64, String, bool, bool) {
            let (model, translate) = backend::transcribe::choice();
            (
                backend::transcribe::models(),
                backend::transcribe::memory_mb(),
                model,
                translate,
                backend::transcribe::auto_transcribe(),
            )
        }
        let rx = if self.live {
            backend::run(vector_core::db::scoped(async { read() }))
        } else {
            let (tx, rx) = futures::channel::oneshot::channel();
            let _ = tx.send(read());
            rx
        };
        cx.spawn(async move |this, cx| {
            let Ok((models, memory_mb, model, translate, transcribe)) = rx.await else { return };
            this.update(cx, |this, cx| {
                let Some(s) = this.settings.as_mut() else { return };
                let (download, error) = s.voice.take().map_or((None, String::new()), |v| (v.download, v.error));
                let mut v = crate::settings::VoiceView {
                    models,
                    memory_mb,
                    selected: "small",
                    auto_translate: translate,
                    auto_transcribe: transcribe,
                    download,
                    error,
                };
                let want = v.models.iter().find(|m| m.name == model).map(|m| m.name);
                v.selected = match v.models.iter().find(|m| Some(m.name) == want) {
                    Some(m) if m.downloaded && memory_mb >= m.ram as u64 => m.name,
                    _ => v.fallback(want.unwrap_or("")),
                };
                if want != Some(v.selected) && this.live {
                    backend::transcribe::set("whisper_model_name", v.selected);
                }
                s.voice = Some(v);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Refresh the storage chart; a fresh report drops the chart's selection.
    fn load_audio(&mut self, cx: &mut Context<Self>) {
        use crate::settings::AudioView;
        if !self.live {
            if let Some(s) = self.settings.as_mut() {
                let named = |v: &[&str]| v.iter().map(|n| n.to_string()).collect::<Vec<_>>();
                s.audio = Some(AudioView {
                    settings: vector_core::calls::settings::AudioSettings {
                        noise_suppress: false,
                        mic_volume: 0.8,
                        ..Default::default()
                    },
                    devices: backend::mic::DeviceList {
                        inputs: named(&["Built-in Microphone", "USB Headset"]), // i18n-exempt: fixture
                        outputs: named(&["Built-in Speakers", "USB Headset"]), // i18n-exempt: fixture
                        default_input: "Built-in Microphone".into(), // i18n-exempt: fixture
                        default_output: "Built-in Speakers".into(), // i18n-exempt: fixture
                        prefs: Default::default(),
                    },
                    direct: false,
                    testing: false,
                    level: 0.,
                    call: self.call.live_mic(),
                });
            }
            return;
        }
        let rx = backend::run(async {
            vector_core::db::scoped(async {
                let settings = backend::mic::audio_settings();
                let direct = backend::mic::direct();
                let devices = vector_core::rt::spawn_blocking(backend::mic::devices)
                    .await
                    .unwrap_or_default();
                (settings, devices, direct)
            })
            .await
        });
        cx.spawn(async move |this, cx| {
            let Ok((settings, devices, direct)) = rx.await else {
                return;
            };
            this.update(cx, |this, cx| {
                if let Some(s) = this.settings.as_mut() {
                    let testing = s.audio.as_ref().is_some_and(|a| a.testing);
                    s.audio = Some(AudioView {
                        settings,
                        devices,
                        direct,
                        testing,
                        level: 0.,
                        call: this.call.live_mic(),
                    });
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn reload_devices(&mut self, cx: &mut Context<Self>) {
        let rx = backend::run(async {
            vector_core::db::scoped(async {
                vector_core::rt::spawn_blocking(backend::mic::devices)
                    .await
                    .unwrap_or_default()
            })
            .await
        });
        cx.spawn(async move |this, cx| {
            let Ok(devices) = rx.await else { return };
            this.update(cx, |this, cx| {
                if let Some(a) = this.settings.as_mut().and_then(|s| s.audio.as_mut()) {
                    a.devices = devices;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn saved_pill_pos() -> Option<gpui::Point<gpui::Pixels>> {
        let v: Value = serde_json::from_str(&backend::device::get("call_pill_pos")?).ok()?;
        Some(gpui::point(
            px(v.get("x")?.as_f64()? as f32),
            px(v.get("y")?.as_f64()? as f32),
        ))
    }

    fn fixture_call(&mut self, state: &str, cx: &mut Context<Self>) {
        let alice = "npub190vqdjtlpcq27xslcveglfmr4ynfwg7gmw86cnun4acakxrdd6gqnp929a";
        let (phase, outgoing) = match state {
            "ringing" => ("ringing", false),
            "calling" => ("ringing", true),
            _ => ("active", true),
        };
        let video = state.starts_with("video");
        self.call.apply_state(&serde_json::json!({ "id": "fixture", "peer": alice, "outgoing": outgoing, "phase": phase, "active_ms": 83_000, "volume": 1.0,
            "video_mine": { "camera": video, "screen": false }, "video_peer": { "camera": video, "screen": video }, "peer_decodes": if video { vec!["h264"] } else { vec![] },
            "share_audio_peer": video, "share_volume": 0.8 }));
        if video && std::env::var("VECTOR_CALL_PICS").is_ok() {
            let load = |f: &str| {
                image::open(format!("reference/media/{f}"))
                    .ok()
                    .map(|i| i.to_rgba8())
            };
            self.video.show_fixture(
                [load("portrait.png"), load("cover.png")],
                [load("photo.png"), None],
                Vec::new(),
            );
        }
        if phase == "active" {
            for (i, rtt) in [
                62, 58, 64, 71, 66, 60, 59, 63, 120, 95, 70, 64, 61, 60, 58, 62, 66, 63, 61, 60,
            ]
            .iter()
            .enumerate()
            {
                let concealed = if i == 9 { 3 } else { 0 } + if i > 9 { 3 } else { 0 };
                self.call.apply_stats(&serde_json::json!({ "id": "fixture", "rtt_ms": rtt, "path": "relay", "bitrate_kbps": 64, "received": (i + 1) * 50, "concealed": concealed,
                    "video": { "camera": { "fps": 30, "kbps": 780, "width": 1280, "height": 720 }, "screen": { "fps": 0, "kbps": 0, "width": 0, "height": 0 } } }));
            }
            self.call
                .apply_level(&serde_json::json!({ "id": "fixture", "mic": 0.62, "peer": 0.7 }));
            self.call.expanded = state == "open" || state == "video-open";
            self.call.maximized = (state == "video-max").then_some(1);
        }
        self.sync_call_meter();
        cx.notify();
    }

    /// A call appeared or changed: the panel's switches are read once, and the clock ticks while it lasts.
    fn call_started(&mut self, cx: &mut Context<Self>) {
        if self.call.id.is_some() && self.call_audio.is_none() && self.live {
            self.call_audio = Some(backend::mic::audio_settings());
        }
        if self.call_ticking || self.call.id.is_none() {
            return;
        }
        self.call_ticking = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(500))
                    .await;
                let going = this
                    .update(cx, |this, cx| {
                        this.call.expire();
                        cx.notify();
                        if this.call.id.is_none() {
                            this.call_ticking = false;
                            this.call_audio = None;
                        }
                        this.call_ticking
                    })
                    .unwrap_or(false);
                if !going {
                    break;
                }
            }
        })
        .detach();
    }

    /// `answerIfPending`: the call answered from its notification is ringing here now.
    fn answer_if_pending(&mut self, cx: &mut Context<Self>) {
        use crate::call::Phase;
        let Some((id, until)) = &self.answer_pending else { return };
        if self.call.id.as_ref() != Some(id) {
            return;
        }
        let ringing = self.call.phase == Some(Phase::Ringing);
        if !ringing || self.call.outgoing || web_time::Instant::now() > *until {
            if !ringing {
                self.answer_pending = None;
            }
            return;
        }
        self.answer_pending = None;
        self.with_realtime_consent(CallGo::Accept, cx);
    }

    /// Off Clearnet, a call connects only once the account agrees for this session.
    fn with_realtime_consent(&mut self, then: CallGo, cx: &mut Context<Self>) {
        if self.live
            && vector_core::transport::realtime::check()
                .is_err_and(|e| e == vector_core::transport::realtime::CONSENT_REQUIRED)
        {
            self.popup = Some((realtime_popup(), PopupAct::Realtime(then)));
            cx.notify();
            return;
        }
        self.call_go(then, cx);
    }

    fn call_go(&mut self, then: CallGo, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        let rx = match then {
            CallGo::Start(npub) => backend::run(backend::calls::start(npub)),
            CallGo::Accept => backend::run(backend::calls::accept()),
        };
        self.toast_err(rx, cx);
    }

    fn on_call(&mut self, act: crate::call::Act, window: &mut Window, cx: &mut Context<Self>) {
        use crate::call::{Act, Switch};
        match act {
            Act::Accept => self.with_realtime_consent(CallGo::Accept, cx),
            Act::Reject => self.call_cmd(backend::calls::reject(), cx),
            Act::Hangup => {
                if !self.live {
                    self.call.clear();
                }
                self.call_cmd(backend::calls::hangup(), cx);
            }
            Act::Mic if self.call.mic_off => self.mic_access(cx),
            Act::Route(r) => self.call_cmd(async move { crate::route::set(&r) }, cx),
            Act::Mic => {
                let on = !self.call.muted;
                self.call.muted = on;
                self.call_cmd(backend::calls::set_muted(on), cx);
            }
            Act::Toggle => {
                self.call.expanded = !self.call.expanded;
                self.call.hover = None;
                if let Some(p) = self.call.pos {
                    let size = gpui::size(
                        px(if self.call.expanded {
                            300.
                        } else {
                            f32::from(self.call.pill_size().width)
                        }),
                        self.call.pill_size().height,
                    );
                    self.call.pos = Some(crate::call::clamp(
                        p,
                        size,
                        window.viewport_size(),
                        CHROME_H,
                    ));
                }
            }
            Act::Move(p) => {
                self.call.pos = Some(crate::call::clamp(
                    p,
                    self.call.pill_size(),
                    window.viewport_size(),
                    CHROME_H,
                ))
            }
            Act::Moved => {
                if let Some(p) = self.call.pos {
                    backend::device::set(
                        "call_pill_pos",
                        serde_json::json!({ "x": f32::from(p.x), "y": f32::from(p.y) }).to_string(),
                    );
                }
            }
            Act::Volume(v) => {
                if (v - self.call.volume).abs() > f32::EPSILON {
                    self.call.volume = v;
                    self.call_cmd(backend::calls::set_volume(v), cx);
                }
            }
            Act::ShareVolume(v) => {
                if (v - self.call.share_volume).abs() > f32::EPSILON {
                    self.call.share_volume = v;
                    self.call_cmd(backend::calls::set_share_volume(v), cx);
                }
            }
            Act::Audio(which, on) => {
                let mut a = self.call_audio.unwrap_or_default();
                match which {
                    Switch::AutoGain => a.auto_gain = on,
                    Switch::EchoCancel => a.echo_cancel = on,
                    Switch::NoiseSuppress => a.noise_suppress = on,
                }
                self.call_audio = Some(a);
                if let Some(v) = self.settings.as_mut().and_then(|s| s.audio.as_mut()) {
                    v.settings = a;
                }
                if self.live {
                    let rx = backend::run(async move {
                        vector_core::db::scoped(async move { backend::mic::set_audio_settings(a) })
                            .await
                    });
                    self.toast_err(rx, cx);
                }
            }
            Act::Hover(i) => {
                if self.call.hover == i {
                    return;
                }
                self.call.hover = i;
            }
            Act::Video(k, on) => self.set_video(k, on, cx),
            Act::Maximize(m) => {
                self.call.maximized = m;
                self.call.zoom = Default::default();
                self.call.max_controls = m.map(|_| web_time::Instant::now() + std::time::Duration::from_millis(2500));
            }
            Act::View(a) => {
                let g = self.call.zoom_geom.get();
                if !self.call.zoom.act(g, a) {
                    return;
                }
            }
            Act::WakeControls => {
                let shown = self.call.max_controls.is_some_and(|t| t > web_time::Instant::now());
                self.call.max_controls = Some(web_time::Instant::now() + std::time::Duration::from_millis(2500));
                if shown {
                    return;
                }
            }
            Act::PrefOpen(o) => self.call.pref_open = o,
            Act::ChangeScreen => {
                if self.video.capturing(crate::callvideo::VideoKind::Screen) {
                    self.open_screen_pick(true, cx);
                }
            }
            Act::ShareAudio(on) => {
                self.call.share_audio_mine = on;
                self.call_cmd(backend::calls::set_share_audio(on), cx);
            }
            Act::Pref(k, fps, v) => {
                self.call.pref_open = None;
                let p = &mut self.call.prefs[k];
                if fps { p.1 = v } else { p.0 = v }
                let (rung, rate) = *p;
                let kind = [crate::callvideo::VideoKind::Camera, crate::callvideo::VideoKind::Screen][k];
                if self.live
                    && let Err(e) = backend::calls::set_video_prefs(kind, rung, rate)
                {
                    self.show_toast(&e, cx);
                }
            }
        }
        cx.notify();
    }

    /// One of our pictures on or off. Opening a camera can wait on a system prompt, so it
    /// runs off the UI thread; the call hears of it only once the camera is open.
    fn set_video(&mut self, k: usize, on: bool, cx: &mut Context<Self>) {
        use crate::callvideo::VideoKind;
        let kind = [VideoKind::Camera, VideoKind::Screen][k];
        if !on {
            let had = self.video.capturing(kind)
                || self.call.video_mine[k]
                || self
                    .voice
                    .session
                    .as_ref()
                    .is_some_and(|s| [s.camera, s.sharing][k]);
            self.video.stop(kind);
            self.call.video_mine[k] = false;
            if had && self.live {
                let rx = self.video_backend(k, false);
                self.toast_err(rx, cx);
            }
            return;
        }
        if self.video.capturing(kind) || self.video.starting[k] {
            return;
        }
        #[cfg(not(target_family = "wasm"))]
        let opened = {
            if kind == VideoKind::Screen {
                self.open_screen_pick(false, cx);
                return;
            }
            let Some(open) = self.video.camera_opener(kind) else {
                self.show_toast(&t::call_camera_failed(), cx);
                return;
            };
            cx.background_executor().spawn(async move { open() })
        };
        // The page asks for the camera or screen itself, and for the screen only inside the tap.
        #[cfg(target_family = "wasm")]
        let opened = {
            let cap = if kind == VideoKind::Screen {
                self.video.screen_opener(crate::callvideo::screen::Target::Monitor(0)).map(|o| o())
            } else {
                self.video.camera_opener(kind).map(|o| o())
            };
            let Some(cap) = cap else {
                self.show_toast(&if kind == VideoKind::Screen { t::call_screen_failed() } else { t::call_camera_failed() }, cx);
                return;
            };
            async move { cap }
        };
        self.video.starting[k] = true;
        let live = self.live;
        let voice = !self.call.live() && self.voice.session.is_some();
        cx.spawn(async move |this, cx| {
            let cap = opened.await;
            let told = match &cap {
                Ok(_) if live => {
                    let rx = if voice {
                        backend::run(backend::voice::set_video(kind, true))
                    } else {
                        backend::run(backend::calls::set_video(kind, true))
                    };
                    rx.await.unwrap_or_else(|_| Err(t::call_not_in_call().to_string()))
                }
                _ => Ok(()),
            };
            this.update(cx, |this, cx| {
                this.video.starting[k] = false;
                match (cap, told) {
                    (Ok(cap), Ok(())) => {
                        this.video.attach(kind, cap);
                        this.call.video_mine[k] = true;
                    }
                    (Err(e), _) | (_, Err(e)) => this.show_toast(&e, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The screen picker; its sources are found off the UI thread, a grab apiece.
    fn open_screen_pick(&mut self, change: bool, cx: &mut Context<Self>) {
        if self.screen_pick.is_some() {
            return;
        }
        self.screen_pick = Some(crate::screenpick::Picker::new(change));
        cx.spawn(async move |this, cx| {
            let found = cx.background_executor().spawn(async { crate::callvideo::screen::sources() }).await;
            this.update(cx, |this, cx| {
                if let Some(p) = this.screen_pick.as_mut() {
                    p.fill(found);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn close_screen_pick(&mut self) {
        if let Some(p) = self.screen_pick.take() {
            self.video.pics().retired.extend(p.images());
        }
    }

    fn on_screen_pick(&mut self, act: crate::screenpick::Act, cx: &mut Context<Self>) {
        use crate::callvideo::VideoKind;
        use crate::screenpick::Act;
        let Some(p) = self.screen_pick.as_mut() else { return };
        match act {
            Act::Select(i) => p.selected = Some(i),
            Act::Cancel => self.close_screen_pick(),
            Act::Share => {
                let Some(target) = p.chosen() else { return };
                let change = p.change;
                self.close_screen_pick();
                let Some(open) = self.video.screen_opener(target) else {
                    self.show_toast(&t::call_screen_failed(), cx);
                    return;
                };
                if !change {
                    self.video.starting[1] = true;
                }
                let told = (self.live && !change).then(|| self.video_backend(1, true));
                cx.spawn(async move |this, cx| {
                    let cap = cx.background_executor().spawn(async move { open() }).await;
                    let told = match (&cap, told) {
                        (Ok(_), Some(rx)) => {
                            rx.await.unwrap_or_else(|_| Err(t::call_not_in_call().to_string()))
                        }
                        _ => Ok(()),
                    };
                    this.update(cx, |this, cx| {
                        this.video.starting[1] = false;
                        match (cap, told) {
                            (Ok(cap), Ok(())) if change => this.video.replace(VideoKind::Screen, cap),
                            (Ok(cap), Ok(())) => {
                                this.video.attach(VideoKind::Screen, cap);
                                this.call.video_mine[1] = true;
                            }
                            (Err(e), _) | (_, Err(e)) => this.show_toast(&e, cx),
                        }
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
        }
        cx.notify();
    }

    fn call_cmd(
        &self,
        fut: impl std::future::Future<Output = Result<(), String>> + backend::MaybeSend + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.live {
            let rx = backend::run(fut);
            self.toast_err(rx, cx);
        }
    }

    /// A drag moves the slider every frame; the store hears it a few times a second.
    fn save_audio(&mut self, now: bool, cx: &mut Context<Self>) {
        if !self.live || (!now && self.audio_save_pending) {
            return;
        }
        self.audio_save_pending = true;
        cx.spawn(async move |this, cx| {
            if !now {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(80))
                    .await;
            }
            this.update(cx, |this, cx| {
                this.audio_save_pending = false;
                let Some(settings) = this
                    .settings
                    .as_ref()
                    .and_then(|s| s.audio.as_ref())
                    .map(|a| a.settings)
                else {
                    return;
                };
                let rx = backend::run(async move {
                    vector_core::db::scoped(
                        async move { backend::mic::set_audio_settings(settings) },
                    )
                    .await
                });
                this.toast_err(rx, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Reports a failed backend step as a toast.
    fn toast_err(
        &self,
        rx: futures::channel::oneshot::Receiver<Result<(), String>>,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            if let Ok(Err(e)) = rx.await {
                this.update(cx, |this, cx| {
                    if e == vector_media::mic_access::DENIED {
                        this.mic_access(cx)
                    } else {
                        this.show_toast(&e, cx)
                    }
                })
                .ok();
            }
        })
        .detach();
    }

    /// The test runs while Calls is on screen: leaving it stops the microphone.
    fn mic_test(&mut self, cx: &mut Context<Self>) {
        let Some(a) = self.settings.as_mut().and_then(|s| s.audio.as_mut()) else {
            return;
        };
        if a.testing {
            a.testing = false;
            a.level = 0.;
            backend::mic::test_stop();
            return;
        }
        if !self.live {
            return;
        }
        let rx = backend::run(backend::mic::test_start());
        cx.spawn(async move |this, cx| {
            let started = rx
                .await
                .unwrap_or_else(|_| Err(t::settings_mic_test_stopped().to_string()));
            let ok = this
                .update(cx, |this, cx| match started {
                    Ok(()) => {
                        if let Some(a) = this.settings.as_mut().and_then(|s| s.audio.as_mut()) {
                            a.testing = true;
                        }
                        this.reload_devices(cx);
                        cx.notify();
                        true
                    }
                    Err(e) => {
                        if e == vector_media::mic_access::DENIED {
                            this.mic_access(cx);
                        } else {
                            this.show_toast(&e, cx);
                        }
                        false
                    }
                })
                .unwrap_or(false);
            if !ok {
                return;
            }
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(100))
                    .await;
                let going = this
                    .update(cx, |this, _| {
                        this.settings
                            .as_ref()
                            .filter(|s| s.cat == "audio")
                            .and_then(|s| s.audio.as_ref())
                            .is_some_and(|a| a.testing)
                    })
                    .unwrap_or(false);
                if !going {
                    backend::mic::test_stop();
                    break;
                }
            }
        })
        .detach();
    }

    fn load_storage(&mut self, cx: &mut Context<Self>) {
        if !self.live {
            if let Some(s) = self.settings.as_mut() {
                // Fixtures: `VECTOR_STORAGE=ext:bytes,...` stands in for a disk report.
                let dist = std::env::var("VECTOR_STORAGE").unwrap_or_default();
                s.storage = Some(
                    dist.split(',')
                        .filter_map(|kv| kv.split_once(':'))
                        .filter_map(|(k, v)| Some((k.to_string(), v.parse().ok()?)))
                        .collect(),
                );
            }
            return;
        }
        let rx = backend::run(async {
            vector_core::db::scoped(async { backend::storage::distribution() }).await
        });
        cx.spawn(async move |this, cx| {
            let Ok(dist) = rx.await else { return };
            this.update(cx, |this, cx| {
                if let Some(s) = this.settings.as_mut() {
                    s.storage = Some(dist);
                    s.donut.hover = None;
                    s.donut.picked = None;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn confirm_storage_delete(&mut self) {
        let Some(s) = self.settings.as_ref() else {
            return;
        };
        let Some(dist) = s.storage.as_ref() else {
            return;
        };
        let segs = crate::settings::segments(dist);
        let Some(seg) = s.donut.picked.and_then(|i| segs.get(i)) else {
            return;
        };
        let cat = &crate::settings::STORE_CATS[seg.cat];
        let size = crate::media::format_bytes(seg.size);
        let text = format!("{}<br><br>{}", kit::escape(&(cat.text)(&size)), kit::escape(&(cat.again)()));
        let category = match cat.key {
            Some("/ai_models") => "ai",
            Some(_) => "cache",
            None => "files",
        };
        let exts = crate::settings::slice_exts(seg.cat, dist);
        let mut popup = kit::Popup::notice((cat.title)());
        popup.icon = Some("icons/vector_warning.svg");
        popup.text = Some(text.into());
        popup.confirm = t::dialog_confirm();
        popup.cancel = Some(t::dialog_cancel());
        self.popup = Some((popup, PopupAct::DeleteSlice { category, exts }));
    }

    /// Cached embed videos the clear took: the next sight fetches them again.
    fn forget_sealed_embeds(&mut self) {
        use crate::audio::AudioInputSpec::Sealed;
        use crate::embeds::VideoState;
        let mut media = self.media.borrow_mut();
        let media = &mut *media;
        let gone: Vec<String> = media
            .embed_videos
            .iter()
            .filter(|(_, s)| matches!(s, VideoState::Ready(Sealed(p, _)) if !p.exists()))
            .map(|(u, _)| u.clone())
            .collect();
        for url in gone {
            media.embed_videos.remove(&url);
            media.videos.forget(&crate::embeds::clip_id(&url));
        }
        let gone: Vec<String> = media
            .embed_previews
            .iter()
            .filter(|(_, s)| matches!(s, Some(Sealed(p, _)) if !p.exists()))
            .map(|(u, _)| u.clone())
            .collect();
        for url in gone {
            media.embed_previews.remove(&url);
            media.videos.forget(&crate::embeds::preview_id(&url));
        }
    }

    fn after_storage_clear(
        &mut self,
        rx: futures::channel::oneshot::Receiver<Result<u64, String>>,
        slice: bool,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err("cancelled".into()));
            this.update(cx, |this, cx| {
                if let Some(s) = this.settings.as_mut() {
                    s.clearing = false;
                    s.donut.busy = false;
                }
                if result.is_ok() {
                    this.forget_sealed_embeds();
                }
                match result {
                    Ok(freed) if slice => this.show_toast(
                        &t::settings_storage_freed(vector_core::crypto::format_bytes(freed)),
                        cx,
                    ),
                    Ok(_) => {}
                    Err(e) => {
                        let mut popup = kit::Popup::notice(if slice {
                            t::settings_storage_delete_failed()
                        } else {
                            t::settings_storage_clear_failed()
                        });
                        popup.icon = Some("icons/vector_warning.svg");
                        popup.text = Some(if slice {
                            t::settings_storage_delete_failed_text(e)
                        } else {
                            t::settings_storage_clear_failed_text(e)
                        });
                        this.popup = Some((popup, PopupAct::Notice));
                    }
                }
                this.load_storage(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Keep Files on or off; the switch goes back if the change doesn't happen.
    fn set_keep_media(&mut self, on: bool, cx: &mut Context<Self>) {
        if let Some(s) = self.settings.as_mut() {
            s.on.insert("keep_media", on);
            s.flipped.insert("keep_media");
        }
        if !self.live {
            return;
        }
        let rx = backend::run(backend::storage::set_keep_media(on));
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err("cancelled".into()));
            this.update(cx, |this, cx| {
                if let Err(e) = result {
                    if let Some(s) = this.settings.as_mut() {
                        s.on.insert("keep_media", !on);
                    }
                    let mut popup = kit::Popup::notice(t::settings_keep_files());
                    popup.icon = Some("icons/vector_warning.svg");
                    popup.text = Some(e.into());
                    this.popup = Some((popup, PopupAct::Notice));
                } else if !on {
                    if let Some(s) = this.settings.as_mut() {
                        s.on.insert("keep_unencrypted", false);
                    }
                    this.load_storage(cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Turning Keep Files off asks first when it has kept anything.
    fn toggle_keep_media(&mut self, on: bool, cx: &mut Context<Self>) {
        if on || !self.live {
            return self.set_keep_media(on, cx);
        }
        let rx =
            backend::run(async { vector_core::db::scoped(backend::storage::kept_summary()).await });
        cx.spawn(async move |this, cx| {
            let (files, bytes, busy) = rx.await.unwrap_or((0, 0, false));
            this.update(cx, |this, cx| {
                if busy {
                    let mut popup = kit::Popup::notice(t::settings_keep_downloading());
                    popup.icon = Some("icons/vector_warning.svg");
                    popup.text = Some(t::settings_keep_downloading_text());
                    this.popup = Some((popup, PopupAct::Notice));
                    return cx.notify();
                }
                if files == 0 {
                    return this.set_keep_media(false, cx);
                }
                let mut popup = kit::Popup::notice(t::settings_keep_stop_title());
                popup.icon = Some("icons/vector_warning.svg");
                popup.text = Some(
                    t::settings_keep_stop_text(files, crate::media::format_bytes(bytes)),
                );
                popup.confirm = t::dialog_confirm();
                popup.cancel = Some(t::dialog_cancel());
                this.popup = Some((popup, PopupAct::StopKeeping));
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Turning Keep Unencrypted on asks first: other apps can then read what Vector keeps.
    fn toggle_keep_unencrypted(&mut self, on: bool, cx: &mut Context<Self>) {
        if !on || !self.live {
            return self.set_keep_unencrypted(on, cx);
        }
        let mut popup = kit::Popup::notice(t::settings_keep_plain_title());
        popup.icon = Some("icons/vector_warning.svg");
        popup.text = Some(
            t::settings_keep_plain_text(backend::mediaport::public_folder()),
        );
        popup.confirm = t::dialog_confirm();
        popup.cancel = Some(t::dialog_cancel());
        self.popup = Some((popup, PopupAct::KeepPlain));
        cx.notify();
    }

    /// Keep Unencrypted on or off; the switch goes back if the change doesn't happen.
    fn set_keep_unencrypted(&mut self, on: bool, cx: &mut Context<Self>) {
        if let Some(s) = self.settings.as_mut() {
            s.on.insert("keep_unencrypted", on);
            s.flipped.insert("keep_unencrypted");
        }
        if !self.live {
            return cx.notify();
        }
        let rx = backend::run(backend::mediaport::set_keep_unencrypted(on));
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err("cancelled".into()));
            this.update(cx, |this, cx| {
                if let Err(e) = result {
                    if let Some(s) = this.settings.as_mut() {
                        s.on.insert("keep_unencrypted", !on);
                    }
                    let mut popup = kit::Popup::notice(t::settings_keep_plain());
                    popup.icon = Some("icons/vector_warning.svg");
                    popup.text = Some(e.into());
                    this.popup = Some((popup, PopupAct::Notice));
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Pick, check and store a custom notification sound.
    fn pick_sound(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            filters: crate::pickers::sound(),
            prompt: None,
        });
        let dir = backend::default_data_dir().join("cache").join("sounds");
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else { return };
            let paths = cx.background_executor().spawn(async move { crate::picked::on_disk(paths) }).await;
            let Some(path) = paths.into_iter().next() else { return };
            let imported = cx.background_executor().spawn(async move { backend::sound::import(&path, &dir) }).await;
            this.update(cx, |this, cx| {
                cx.notify();
                let stored = match imported {
                    Ok(p) => p,
                    Err(e) => {
                        let (title, text) = match e.as_str() {
                            "FILE_TOO_LARGE" => (t::settings_sound_too_large(), t::settings_sound_too_large_text()),
                            "AUDIO_TOO_LONG" => (t::settings_sound_too_long(), t::settings_sound_too_long_text()),
                            _ => return log::warn!("custom sound: {e}"),
                        };
                        let mut popup = kit::Popup::notice(title);
                        popup.text = Some(text);
                        this.popup = Some((popup, PopupAct::Notice));
                        return;
                    }
                };
                let Some(s) = this.settings.as_mut() else { return };
                s.sound_custom = false;
                s.notif_sound = format!("custom:{}", stored.display());
                backend::sound::purge();
                if this.live {
                    backend::prefs::set_sql("notif_sound", s.notif_sound.clone());
                }
            })
            .ok();
        })
        .detach();
    }

    fn load_blocked(&mut self, cx: &mut Context<Self>) {
        let fill = |this: &mut Self, list: Vec<vector_core::SlimProfile>| {
            let store = this.store.borrow();
            let rows = list
                .into_iter()
                .map(|p| {
                    let name = [&p.nickname, &p.name, &p.display_name]
                        .into_iter()
                        .find(|n| !n.is_empty())
                        .cloned()
                        .unwrap_or_default();
                    crate::settings::Blocked {
                        avatar: store.avatar_path(&p.id),
                        npub: p.id,
                        name,
                        veiled: false,
                    }
                })
                .collect();
            drop(store);
            if let Some(s) = this.settings.as_mut() {
                s.blocked = Some(rows);
            }
        };
        if !self.live {
            let list = self
                .store
                .borrow()
                .profiles
                .values()
                .filter(|p| p.is_blocked)
                .map(|p| p.to_slim())
                .collect();
            fill(self, list);
            return;
        }
        let rx = backend::run(vector_core::profile::sync::get_blocked_users());
        cx.spawn(async move |this, cx| {
            let Ok(list) = rx.await else { return };
            this.update(cx, |this, cx| {
                fill(this, list);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The block now being read stops wearing its NEW pill.
    fn mark_settings_seen(&mut self, anchor: Option<&'static str>) {
        let Some(s) = self.settings.as_mut() else {
            return;
        };
        let cats = crate::settings::categories(&s.offers);
        let Some(cat) = cats.iter().find(|c| c.id == s.cat) else {
            return;
        };
        let Some(id) = anchor.or(cat.anchors.first().map(|a| a.id)) else {
            return;
        };
        if !s.fresh_ids(&cats).contains(&id) {
            return;
        }
        s.seen.insert(id.to_string());
        let list: Vec<&String> = s.seen.iter().collect();
        if let Ok(json) = serde_json::to_string(&list) {
            backend::device::set("settings_seen", json);
        }
    }

    fn on_settings(
        &mut self,
        act: crate::settings::Act,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let into_network = matches!(
            act,
            crate::settings::Act::Category("network") | crate::settings::Act::Anchor("network", _)
        ) && self.settings.as_ref().is_some_and(|s| s.cat != "network");
        let into_language = matches!(
            act,
            crate::settings::Act::Category("appearance") | crate::settings::Act::Anchor("appearance", _) | crate::settings::Act::Fold("appearance")
        );
        self.settings_act(act, window, cx);
        if into_network {
            self.load_network(cx);
        }
        if into_language {
            self.load_languages(false, cx);
        }
    }

    /// The Language section's list, fetched as the section opens unless fetched lately.
    fn load_languages(&mut self, force: bool, cx: &mut Context<Self>) {
        let Some(s) = self.settings.as_mut().filter(|_| self.live) else { return };
        if s.langs.checking || (!force && backend::langpacks::fresh(10 * 60)) {
            return;
        }
        s.langs.checking = true;
        s.langs.error = None;
        let rx = backend::run(backend::langpacks::refresh());
        cx.spawn(async move |this, cx| {
            let res = rx.await.unwrap_or_else(|_| Err(t::language_index_invalid().to_string()));
            this.update(cx, |this, cx| {
                if let Some(s) = this.settings.as_mut() {
                    s.langs.checking = false;
                    s.langs.error = res.as_ref().err().cloned();
                }
                if res.is_ok() {
                    this.update_languages(cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The daily look for newer builds of the installed packs.
    fn check_languages(&mut self, cx: &mut Context<Self>) {
        if !self.live || !backend::langpacks::due() {
            return;
        }
        let rx = backend::run(backend::langpacks::refresh());
        cx.spawn(async move |this, cx| {
            if rx.await.is_ok_and(|r| r.is_ok()) {
                this.update(cx, |this, cx| this.update_languages(cx)).ok();
            }
        })
        .detach();
    }

    /// Newer builds of the installed packs, fetched quietly and swapped in live.
    fn update_languages(&mut self, cx: &mut Context<Self>) {
        let updates = backend::langpacks::updates();
        if updates.is_empty() || !backend::langpacks::begin_updates() {
            return;
        }
        let rx = backend::run(async move {
            let mut packs = vec![];
            for e in updates {
                if let Ok(p) = backend::langpacks::download(e, Default::default()).await {
                    packs.push(p);
                }
            }
            packs
        });
        cx.spawn(async move |this, cx| {
            let packs = rx.await.unwrap_or_default();
            backend::langpacks::end_updates();
            this.update(cx, |_, cx| {
                for p in packs {
                    crate::lang::install(p, false, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Picking a language not here yet: download it, then switch to it.
    fn download_language(&mut self, tag: String, cx: &mut Context<Self>) {
        let Some(s) = self.settings.as_mut() else { return };
        let Some(entry) = backend::langpacks::index().and_then(|i| i.entry(&tag).cloned()) else { return };
        if s.langs.busy.is_some() {
            return;
        }
        let progress = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        s.langs.busy = Some((tag.clone(), progress.clone()));
        s.langs.failed = None;
        let rx = backend::run(backend::langpacks::download(entry, progress));
        cx.spawn(async move |this, cx| {
            let res = rx.await.unwrap_or_else(|_| Err(t::language_pack_unsaved().to_string()));
            this.update(cx, |this, cx| {
                if let Some(s) = this.settings.as_mut() {
                    s.langs.busy = None;
                }
                match res {
                    Ok(pack) => crate::lang::install(pack, true, cx),
                    Err(e) => {
                        if let Some(s) = this.settings.as_mut() {
                            s.langs.failed = Some((tag, e));
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(std::time::Duration::from_millis(100)).await;
            let going = this
                .update(cx, |this, cx| {
                    let on = this.settings.as_ref().is_some_and(|s| s.langs.busy.is_some());
                    if on {
                        cx.notify();
                    }
                    on
                })
                .unwrap_or(false);
            if !going {
                break;
            }
        })
        .detach();
    }

    fn settings_act(
        &mut self,
        act: crate::settings::Act,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::settings::{Act, Home};
        let Some(s) = self.settings.as_mut() else {
            return;
        };
        cx.notify();
        let mut pack_reload = false;
        let mut translate_add = None;
        match act {
            Act::CopyPlace(cat, anchor) => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(format!(
                    "https://vectorapp.io/go#settings/{cat}/{anchor}"
                )));
                self.show_toast(&t::settings_link_copied(), cx);
            }
            Act::Fold(id) => {
                s.open_select = None;
                if s.search.read(cx).text().trim().is_empty() {
                    let prev = s.slim_open;
                    s.slim_open = (s.slim_open != Some(id)).then_some(id);
                    let mut g = s.slim_geo.borrow_mut();
                    g.glide = None;
                    // The tapped row stays put while a category above it folds away.
                    if let Some(p) = prev.filter(|p| *p != id)
                        && let (Some(above), Some(here)) = (g.rows.get(p), g.rows.get(id))
                        && above.top() < here.top()
                    {
                        let h = g.bodies.get(p).copied().unwrap_or(0.);
                        let o = s.slim_scroll.offset();
                        s.slim_scroll.set_offset(gpui::point(o.x, (o.y + px(h)).min(px(0.))));
                    }
                    g.follow = s.slim_open;
                    drop(g);
                    if s.slim_open.is_some() {
                        s.cat = id;
                        self.mark_settings_seen(None);
                    }
                } else if let Some(i) = s.slim_shut.iter().position(|x| *x == id) {
                    s.slim_shut.remove(i);
                } else {
                    s.slim_shut.push(id);
                }
            }
            Act::Category(id) => {
                s.open_select = None;
                s.jumped = None;
                s.slim_open = Some(id);
                if s.cat != id {
                    s.cat = id;
                    s.scroll = gpui::ScrollHandle::new();
                    self.mark_settings_seen(None);
                }
            }
            Act::Anchor(cat, anchor) => {
                s.open_select = None;
                s.slim_open = Some(cat);
                if s.cat != cat {
                    s.cat = cat;
                    s.scroll = gpui::ScrollHandle::new();
                }
                let cats = crate::settings::categories(&s.offers);
                if let Some(ix) = cats.iter().find(|c| c.id == cat).and_then(|c| c.anchors.iter().position(|a| a.id == anchor)) {
                    s.scroll.scroll_to_top_of_item(ix);
                }
                s.jumped = Some(anchor);
                self.mark_settings_seen(Some(anchor));
            }
            Act::Scrolled => s.jumped = None,
            Act::Toggle("keep_media", value) => self.toggle_keep_media(value, cx),
            Act::Toggle("keep_unencrypted", value) => self.toggle_keep_unencrypted(value, cx),
            Act::Toggle("encryption", value) => {
                s.on.insert("encryption", value);
                s.flipped.insert("encryption");
                self.security.update(cx, |f, cx| f.toggle(value, cx));
            }
            Act::Toggle("clock_decentralised", value) => {
                s.on.insert("clock_decentralised", value);
                s.flipped.insert("clock_decentralised");
                if self.live {
                    let rx = backend::run(async move { vector_core::db::scoped(async move { vector_core::clock::set_decentralised(value).map(|_| vector_core::clock::status()) }).await });
                    cx.spawn(async move |this, cx| {
                        let Ok(Ok(status)) = rx.await else { return };
                        this.update(cx, |this, cx| {
                            if let Some(s) = this.settings.as_mut() {
                                s.clock = Some(status);
                                cx.notify();
                            }
                        })
                        .ok();
                    })
                    .detach();
                }
            }
            Act::Toggle(key @ ("voiceTranslate" | "voiceTranscribe"), value) => {
                let Some(v) = s.voice.as_mut() else { return };
                s.flipped.insert(key);
                let sql = if key == "voiceTranslate" {
                    v.auto_translate = value;
                    "whisper_auto_translate"
                } else {
                    v.auto_transcribe = value;
                    "whisper_auto_transcribe"
                };
                if self.live {
                    backend::transcribe::set(sql, value);
                }
                self.media.borrow_mut().audio.auto_transcribe = None;
            }
            Act::TranslateEngine(hy) => {
                backend::translate::choose_hy(hy);
                crate::pane::notify(&self.panes.timeline, cx);
            }
            Act::Toggle(key, value) => {
                let Some(t) = crate::settings::toggle_of(key) else { return };
                if key == crate::autolock::HIDDEN_KEY {
                    self.autolock.hidden = value;
                    autolock_ops::poke(&self.autolock_poke);
                }
                if key == "auto_download_enabled" {
                    self.media.borrow_mut().auto_download.on = value;
                }
                if key == "web_previews" {
                    self.media.borrow_mut().web_previews_off = !value;
                }
                if key == "strip_tracking" {
                    crate::untrack::set_enabled(value);
                }
                if key == "display_image_types" {
                    self.media.borrow_mut().image_types = value;
                }
                if key == "autocorrect" {
                    self.input.update(cx, |t, _| t.set_autocorrect(value));
                }
                if key == "emoticon_suggestions" {
                    self.emoticons = value;
                }
                if key == "time_suggestions" {
                    self.time_suggestions = value;
                }
                if key == "chat_bg_enabled" {
                    self.chat_bg = value;
                }
                if key == "cc_rail_hidden" {
                    self.slim.hidden = value;
                }
                if key == "floating_player" {
                    self.popout.enabled = value;
                    if !value && let Some(i) = self.popout.close() {
                        let mut media = self.media.borrow_mut();
                        match i.kind {
                            crate::popout::Kind::Audio => media.audio.pause(&i.att),
                            crate::popout::Kind::Video => media.videos.stop(&i.att),
                        }
                    }
                }
                if !self.live && key == "streamer_on" {
                    self.store.borrow_mut().streamer.on = value;
                }
                if key == "notif_global_mute" && value {
                    backend::sound::purge();
                }
                s.on.insert(key, value);
                s.flipped.insert(key);
                match t.home {
                    Home::Device(yes, no, _) => {
                        backend::device::set(key, if value { yes } else { no });
                        if key == crate::tray::ENABLED_KEY {
                            crate::tray::sync();
                        }
                    }
                    Home::Sql(_) if self.live => backend::prefs::set_sql(key, value.to_string()),
                    Home::Synced if self.live => {
                        use vector_core::synced_prefs as sp;
                        let rx = backend::run(async move {
                            backend::prefs::edit_synced(|| match key {
                                "advanced" => sp::set_advanced(value),
                                "players" => sp::set_players(value),
                                "streamer_on" => sp::set_streamer_on(value),
                                _ => sp::set_streamer_wallpapers(value),
                            })
                        });
                        self.settle_toggle(key, rx, cx);
                    }
                    #[cfg(target_os = "android")]
                    Home::Native => {
                        let rx = backend::run(backend::mediaport::set_gallery_shown(value));
                        cx.spawn(async move |this, cx| {
                            if let Ok(Err(e)) = rx.await {
                                this.update(cx, |this, cx| {
                                    if let Some(s) = this.settings.as_mut() {
                                        s.on.insert(key, !value);
                                    }
                                    this.show_toast(&e, cx);
                                })
                                .ok();
                            }
                        })
                        .detach();
                    }
                    Home::Profile if self.live => {
                        let rx = backend::run(async move {
                            vector_core::db::scoped_result(vector_core::profile::sync::set_stream_consent(value, &backend::sync::ProfileHandler)).await
                        });
                        cx.spawn(async move |this, cx| {
                            let stuck = matches!(rx.await, Ok(Ok(true))) == value;
                            this.update(cx, |this, cx| {
                                if let Some(s) = this.settings.as_mut() {
                                    s.on.insert(key, if stuck { value } else { !value });
                                }
                                cx.notify();
                            })
                            .ok();
                        })
                        .detach();
                    }
                    _ => {}
                }
            }
            Act::Net(a) => self.net_act(a, window, cx),
            Act::Help(key) => {
                if let Some((title, text)) = crate::settings::help(key) {
                    let mut popup = kit::Popup::notice(title);
                    popup.icon = None;
                    popup.text = Some(text.into());
                    self.popup = Some((popup, PopupAct::Notice));
                }
            }
            Act::Select(id) => s.open_select = if s.open_select == Some(id) { None } else { Some(id) },
            Act::Pick(id, value) => {
                s.open_select = None;
                match id {
                    "whisper-model" => {
                        if let Some(v) = s.voice.as_mut()
                            && let Some(m) = v.models.iter().find(|m| m.name == value)
                        {
                            v.selected = m.name;
                            v.error.clear();
                            if self.live {
                                backend::transcribe::set("whisper_model_name", m.name);
                            }
                            self.media.borrow_mut().audio.auto_transcribe = None;
                        }
                    }
                    "theme" => {
                        s.theme = value.to_string();
                        if crate::theme::set_theme(value) {
                            // Cached panes and replayed rows hold the old colours.
                            window.refresh();
                        }
                        if self.live {
                            backend::prefs::set_sql("theme", value.to_string());
                            pack_reload = true;
                        }
                    }
                    "auto-lock" => {
                        s.auto_lock = value.to_string();
                        if self.live {
                            backend::prefs::set_sql(crate::autolock::MINUTES_KEY, value.to_string());
                        }
                        self.autolock = crate::autolock::Config::from_settings(Some(value), self.autolock.hidden);
                        autolock_ops::poke(&self.autolock_poke);
                    }
                    "notif-privacy" => {
                        s.notif_privacy = value.to_string();
                        if self.live {
                            backend::prefs::set_sql("notif_content_privacy", value.to_string());
                        }
                    }
                    "video-quality" => {
                        s.video_quality = value.to_string();
                        if self.live {
                            backend::prefs::set_sql(crate::message::video_compression::QUALITY_SETTING, value.to_string());
                        }
                    }
                    "tray-icon" => {
                        backend::device::set(crate::tray::STYLE_KEY, value);
                        crate::tray::sync();
                    }
                    "auto-limit" => {
                        let bytes: u64 = value.parse().unwrap_or(10_485_760);
                        s.auto_limit = bytes;
                        self.media.borrow_mut().auto_download.limit = bytes;
                        if self.live {
                            backend::prefs::set_sql("max_auto_download_bytes", value.to_string());
                        }
                    }
                    "translate-into" => {
                        backend::translate::set_target(value);
                        crate::pane::notify(&self.panes.timeline, cx);
                    }
                    "translate-add" => {
                        if s.translate.busy.is_none()
                            && let Some(need) = backend::translate::need_for(value, &backend::translate::target())
                        {
                            translate_add = Some((value, need));
                        }
                    }
                    "notif-sound" if value == "custom" => s.sound_custom = true,
                    "notif-sound" => {
                        s.sound_custom = false;
                        s.notif_sound = value.to_string();
                        backend::sound::purge();
                        if self.live {
                            backend::prefs::set_sql("notif_sound", value.to_string());
                        }
                    }
                    "streamer-notif" => {
                        s.streamer_notif = value.to_string();
                        if self.live {
                            let _ = backend::run(async move { backend::prefs::edit_synced(|| vector_core::synced_prefs::set_streamer_notif(value)) });
                        }
                    }
                    _ => {}
                }
            }
            Act::Unblock(npub) => {
                let name = self.store.borrow().name(&npub);
                let mut popup = kit::Popup::notice(t::unblock_user_title());
                popup.text = Some(t::unblock_user_text(name));
                popup.confirm = t::dialog_confirm();
                popup.cancel = Some(t::dialog_cancel());
                self.popup = Some((popup, PopupAct::Unblock { npub }));
            }
            Act::PerfBench => self.perf_bench(false, window, cx),
            Act::PerfSession => self.perf_session(window, cx),
            Act::PerfHandoff => {
                let note = crate::handoff::step();
                self.show_toast(&note, cx);
                crate::pane::notify(&self.panes.settings, cx);
            }
            Act::CopyLogs => {
                let log = backend::default_data_dir().join("vector.log");
                match std::fs::read_to_string(log).ok().filter(|l| !l.trim().is_empty()) {
                    Some(text) => {
                        let lines = text.lines().filter(|l| !l.trim().is_empty()).count();
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                        self.show_toast(&t::settings_logs_copied(lines), cx);
                    }
                    None => self.show_toast(&t::settings_logs_none(), cx),
                }
            }
            Act::AddServer => {
                let input = cx.new(|cx| TextInput::new("blossom.primal.net", cx).with_look(kit::field_look()).keep_on_submit());
                cx.subscribe_in(&input, window, |app, _, _: &SendText, window, cx| app.answer_popup(true, window, cx)).detach();
                cx.subscribe_in(&input, window, |app, _, _: &CancelInput, window, cx| app.answer_popup(false, window, cx)).detach();
                window.focus(&input.focus_handle(cx), cx);
                let mut popup = kit::Popup::notice(t::settings_server_add_title());
                popup.icon = None;
                let i2p = self
                    .net_view
                    .as_ref()
                    .and_then(|v| v.get("supported")?.as_array().map(|a| a.iter().any(|k| k == "i2p")))
                    .unwrap_or(false);
                popup.text = Some(if i2p { t::settings_server_add_text_i2p() } else { t::settings_server_add_text() });
                popup.confirm = t::dialog_confirm();
                popup.cancel = Some(t::dialog_cancel());
                popup.input = Some(input);
                self.popup = Some((popup, PopupAct::AddServer));
            }
            Act::AddRelay => {
                let input = cx.new(|cx| TextInput::new("relay.example.com", cx).with_look(kit::field_look()).keep_on_submit());
                cx.subscribe_in(&input, window, |app, _, _: &SendText, window, cx| app.on_net(crate::netdialog::Act::Add, window, cx)).detach();
                cx.subscribe_in(&input, window, |app, _, _: &CancelInput, window, cx| app.on_net(crate::netdialog::Act::Close, window, cx)).detach();
                cx.observe(&input, |_, _, cx| cx.notify()).detach();
                window.focus(&input.focus_handle(cx), cx);
                s.dialog = Some(crate::netdialog::NetDialog::AddRelay { input, mode: "both" });
            }
            Act::OpenRelay(url) => {
                let Some(row) = s.relays.iter().flatten().find(|r| r.url == url).cloned() else { return };
                let alias = crate::routes::Alias::new(&s.book, &row.url, true, cx);
                Self::alias_enter(alias.as_ref(), window, cx);
                let url = row.url.clone();
                s.dialog = Some(crate::netdialog::NetDialog::Relay { row, metrics: Default::default(), logs: Vec::new(), mode_open: false, copied: false, alias, circuit: None });
                self.dialog_route(url, cx);
                self.refresh_relay_dialog(cx);
            }
            Act::OpenServer(url) => {
                let Some(info) = s.servers.iter().flatten().find(|r| r.url == url).cloned() else { return };
                let (enabled, url) = (info.enabled, info.url.clone());
                let alias = crate::routes::Alias::new(&s.book, &url, false, cx);
                Self::alias_enter(alias.as_ref(), window, cx);
                s.dialog = Some(crate::netdialog::NetDialog::Server {
                    info,
                    stats: None,
                    doc: crate::serverinfo::Load::Loading,
                    caps: crate::serverinfo::Load::Loading,
                    chart: Default::default(),
                    alias,
                    circuit: None,
                });
                self.dialog_route(url.clone(), cx);
                self.load_server_dialog(url, enabled, cx);
            }
            Act::DonutHover(at) => s.donut.hover = at,
            Act::DonutPick(i) => s.donut.picked = if s.donut.picked == Some(i) { None } else { Some(i) },
            Act::DonutDelete => self.confirm_storage_delete(),
            Act::VoiceDownload => {
                let Some(v) = s.voice.as_mut() else { return };
                if v.download.is_some() || v.current().is_none_or(|m| m.downloaded) {
                    return;
                }
                v.download = Some("0%".into());
                v.error.clear();
                let rx = backend::run(backend::transcribe::download(v.selected.to_string()));
                cx.spawn(async move |this, cx| {
                    let res = rx.await.unwrap_or_else(|_| Err("cancelled".into()));
                    this.update(cx, |this, cx| {
                        if let Some(v) = this.settings.as_mut().and_then(|s| s.voice.as_mut()) {
                            v.download = None;
                            if let Err(e) = &res
                                && !e.contains("cancelled")
                            {
                                v.error = t::settings_voice_download_failed(e.as_str()).to_string();
                            }
                        }
                        this.media.borrow_mut().audio.auto_transcribe = None;
                        this.load_voice(cx);
                    })
                    .ok();
                })
                .detach();
            }
            Act::VoiceCancel => backend::transcribe::cancel_download(),
            Act::VoiceDelete => {
                let Some(m) = s.voice.as_ref().and_then(|v| v.current()) else { return };
                let mut popup = kit::Popup::notice(t::settings_voice_delete_title());
                popup.text = Some(t::settings_voice_delete_text(&*m.name));
                popup.confirm = t::dialog_confirm();
                popup.cancel = Some(t::dialog_cancel());
                self.popup = Some((popup, PopupAct::DeleteModel(m.name)));
            }
            Act::ClearStorage => {
                if !s.clearing {
                    let mut popup = kit::Popup::notice(t::settings_storage_clear_title());
                    popup.icon = Some("icons/vector_warning.svg".into());
                    popup.text = Some(t::settings_storage_clear_text());
                    popup.confirm = t::dialog_confirm();
                    popup.cancel = Some(t::dialog_cancel());
                    self.popup = Some((popup, PopupAct::ClearStorage));
                }
            }
            Act::PreviewSound => backend::sound::play(backend::sound::Sound::parse(&s.notif_sound)),
            Act::PickSound => self.pick_sound(cx),
            Act::ChangeCredential => self.security.update(cx, |f, cx| f.change(cx)),
            Act::SwitchUnlock => self.security.update(cx, |f, cx| f.switch_unlock(cx)),
            Act::ShowKeys => self.security.update(cx, |f, cx| f.show_keys(cx)),
            Act::LockNow => self.lock_now(true, window, cx),
            Act::Reauthorize if s.signer_offline => self.reauthorize_nip55(cx),
            Act::Reauthorize => self.open_reauth(window, cx),
            Act::Transfer => self.security.update(cx, |f, cx| f.open_transfer(true, cx)),
            Act::SecAdvanced => s.sec_advanced = !s.sec_advanced,
            Act::CheckUpdates => {
                if self.updates.phase == crate::settings::UpdPhase::Available {
                    if let Some(asset) = self.update_asset.clone() {
                        self.download_update(asset, cx);
                    } else if backend::install::store().is_some() {
                        // The website carries every build and links out to each store.
                        if !backend::install::open_store() {
                            self.open_web("https://vectorapp.io", cx);
                        }
                    } else if let Some(url) = self.update_url.clone() {
                        self.open_web(&url, cx);
                    }
                } else if self.live {
                    self.check_updates(false, cx);
                }
            }
            Act::RestartUpdate => self.restart_update(cx),
            Act::Volume(key, v) => {
                if let Some(a) = s.audio.as_mut() {
                    if key == "mic" {
                        a.settings.mic_volume = v;
                    } else {
                        a.settings.speaker_volume = v;
                    }
                    self.save_audio(false, cx);
                }
            }
            Act::AudioSwitch(key, v) => {
                s.flipped.insert(key);
                if let Some(a) = s.audio.as_mut() {
                    match key {
                        "autoGain" => a.settings.auto_gain = v,
                        "echoCancel" => a.settings.echo_cancel = v,
                        _ => a.settings.noise_suppress = v,
                    }
                    self.save_audio(true, cx);
                }
            }
            Act::Direct(on) => {
                s.flipped.insert("direct");
                if let Some(a) = s.audio.as_mut() {
                    a.direct = on;
                }
                if self.live {
                    let rx = backend::run(async move { vector_core::db::scoped(backend::mic::set_direct(on)).await });
                    self.toast_err(rx, cx);
                }
            }
            Act::Background(on) => {
                s.flipped.insert("background");
                if let Some(b) = s.battery.as_mut() {
                    b.enabled = on;
                    b.warning = false;
                    #[cfg(target_os = "android")]
                    if on && !crate::android::battery_exempt() {
                        b.asked = Some(crate::settings::BatteryAsk::Enable);
                        crate::android::request_battery_exemption();
                    } else {
                        crate::android::set_background(on);
                    }
                }
            }
            Act::Push(on) => {
                s.flipped.insert("push");
                s.push = Some(backend::push::Push::Busy);
                #[cfg(any(target_os = "android", target_family = "wasm"))]
                self.set_push(on, cx);
                #[cfg(not(any(target_os = "android", target_family = "wasm")))]
                let _ = on;
            }
            Act::BatteryWarning => {
                if let Some(b) = s.battery.as_mut() {
                    b.asked = Some(crate::settings::BatteryAsk::Warning);
                    #[cfg(target_os = "android")]
                    crate::android::request_battery_exemption();
                }
            }
            Act::MicTest => self.mic_test(cx),
            Act::Device(kind, name) => {
                s.open_select = None;
                let Some(a) = s.audio.as_mut() else { return };
                let mut prefs = a.devices.prefs.clone();
                if kind == "input" {
                    prefs.input = name;
                } else {
                    prefs.output = name;
                }
                a.devices.prefs = prefs.clone();
                if self.live {
                    let rx = backend::run(async move { vector_core::db::scoped(async move { vector_core::rt::spawn_blocking(move || backend::mic::set_devices(prefs)).await.map_err(|e| e.to_string())? }).await });
                    cx.spawn(async move |this, cx| {
                        let result = rx.await.unwrap_or(Ok(()));
                        this.update(cx, |this, cx| {
                            if let Err(e) = result {
                                this.show_toast(&e, cx);
                            }
                            this.reload_devices(cx);
                        })
                        .ok();
                    })
                    .detach();
                }
            }
            Act::Beta(on) => {
                s.flipped.insert("beta");
                backend::updates::set_beta(on);
                self.update_url = None;
                self.set_updates(|u| {
                    *u = crate::settings::Updates { beta: on, ..Default::default() };
                });
                if self.live {
                    self.check_updates(false, cx);
                }
            }
            Act::ClearSound => {
                s.sound_custom = false;
                s.notif_sound = "default".into();
                backend::sound::purge();
                if self.live {
                    backend::prefs::set_sql("notif_sound", "default".into());
                }
            }
            Act::Logout => {
                let mut popup = kit::Popup::notice(t::settings_logout_title());
                popup.text = Some(t::settings_logout_text());
                popup.confirm = t::dialog_confirm();
                popup.cancel = Some(t::dialog_cancel());
                self.popup = Some((popup, PopupAct::Logout));
            }
            Act::Language(tag) => {
                if tag == vector_i18n::language() {
                } else if vector_i18n::languages().iter().any(|l| l.tag == tag) {
                    crate::lang::set(&tag, cx);
                } else {
                    self.download_language(tag, cx);
                }
            }
            Act::LanguagesRetry => self.load_languages(true, cx),
            Act::HelpTranslate => self.open_web(crate::lang::TRANSLATE_URL, cx),
            Act::TranslateRemove(lang) => {
                backend::translate::remove(lang, &backend::translate::target());
            }
            Act::TranslateHyRemove => backend::translate::hy_remove(),
            Act::TranslateHyGet => {
                if s.translate.hy_busy.is_some() {
                    return;
                }
                let progress = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
                self.translate_state(|v| {
                    v.hy_busy = Some(progress.clone());
                    v.hy_failed = None;
                });
                let rx = backend::run(backend::translate::hy_download(progress));
                cx.spawn(async move |this, cx| {
                    let res = rx.await.unwrap_or_else(|_| Err(crate::t::translate_unsaved().to_string()));
                    this.update(cx, |this, cx| {
                        this.translate_state(|v| {
                            v.hy_busy = None;
                            v.hy_failed = res.clone().err();
                        });
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
                cx.spawn(async move |this, cx| loop {
                    cx.background_executor().timer(std::time::Duration::from_millis(250)).await;
                    let going = this
                        .update(cx, |this, cx| {
                            let on = this.translate_view.hy_busy.is_some();
                            if on {
                                cx.notify();
                            }
                            on
                        })
                        .unwrap_or(false);
                    if !going {
                        break;
                    }
                })
                .detach();
            }
            Act::Link(key) => self.open_web(match key {
                "donate" => "https://vector-privacy.gitbook.io/vector-privacy/vector-messenger/more/donations",
                "gitbook" => "https://docs.vectorapp.io",
                _ => "https://vectorapp.io/privacy-policy",
            }, cx),
            Act::ClearSearch => {
                s.slim_shut.clear();
                let search = s.search.clone();
                search.update(cx, |input, cx| input.clear(window, cx));
                window.focus(&search.focus_handle(cx), cx);
            }
        }
        if pack_reload {
            self.reload_picker_packs(cx);
        }
        if let Some((lang, need)) = translate_add {
            self.translate_add(lang, need, cx);
        }
    }

    /// A synced toggle shows what stuck once the save answers.
    fn settle_toggle(
        &mut self,
        key: &'static str,
        rx: futures::channel::oneshot::Receiver<
            Result<vector_core::synced_prefs::SyncedSettings, String>,
        >,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            let Ok(Ok(view)) = rx.await else { return };
            this.update(cx, |this, cx| {
                this.store.borrow_mut().streamer.set(&view.streamer);
                this.store.borrow_mut().players_off = view.players_off;
                if let Some(s) = this.settings.as_mut() {
                    let stuck = match key {
                        "advanced" => view.advanced,
                        "players" => !view.players_off,
                        "streamer_on" => view.streamer.on,
                        _ => view.streamer.hide_wallpapers,
                    };
                    s.on.insert(key, stuck);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn open_new_chat(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let filter = cx.new(|cx| {
            TextInput::new(t::newchat_search(), cx).with_look(
                crate::composer::Look {
                    placeholder: white_a(0.35),
                    ..kit::field_look()
                },
            )
        });
        cx.subscribe_in(
            &filter,
            window,
            |app, input, _: &crate::composer::InputChanged, _, cx| {
                let text = input.read(cx).text().to_string();
                if let Some(key) = crate::newchat::invite_key(&text) {
                    app.resolve_invite(key, cx);
                }
                app.pasted_npub(&text, cx);
                cx.notify();
            },
        )
        .detach();
        window.focus(&filter.focus_handle(cx), cx);
        let dm: Option<HashSet<String>> = if self.live {
            None
        } else {
            Some(
                self.store
                    .borrow()
                    .chats
                    .iter()
                    .filter(|c| matches!(c.chat_type, vector_core::ChatType::DirectMessage))
                    .map(|c| c.id.clone())
                    .collect(),
            )
        };
        self.profile = None;
        self.switcher = None;
        self.new_chat = Some(crate::newchat::NewChat {
            filter,
            picked: None,
            strangers: Vec::new(),
            contacts: dm,
            joining: false,
        });
        if self.live {
            let rx = backend::run(async {
                vector_core::db::events::get_dm_contact_npubs().unwrap_or_default()
            });
            cx.spawn(async move |this, cx| {
                let Ok(list) = rx.await else { return };
                this.update(cx, |this, cx| {
                    if let Some(n) = this.new_chat.as_mut() {
                        n.contacts = Some(list.into_iter().collect());
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
        cx.notify();
    }

    fn upload_new_community_icon(
        &mut self,
        community: String,
        icon: crate::commsettings::Pick,
        cx: &mut Context<Self>,
    ) {
        let rx = backend::run(backend::community::set_image(
            community,
            icon.path,
            false,
            icon.crop,
            |_| {},
        ));
        cx.spawn(async move |this, cx| {
            let ok = matches!(rx.await, Ok(Ok(())));
            this.update(cx, |this, cx| {
                if ok {
                    this.reload_communities(cx);
                } else {
                    this.show_toast(&t::create_community_avatar_failed(), cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn open_create_community(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = cx.new(|cx| {
            TextInput::new(t::create_community_name_placeholder(), cx)
                .max_chars(crate::createcommunity::NAME_MAX)
                .keep_on_submit()
                .with_look(crate::composer::Look {
                    weight: FontWeight::MEDIUM,
                    size: px(16.),
                    line_height: px(24.),
                    color: c(0xffffff),
                    placeholder: white_a(0.35),
                    ..kit::field_look()
                })
        });
        cx.subscribe(&name, |_, _, _: &crate::composer::InputChanged, cx| {
            cx.notify()
        })
        .detach();
        cx.subscribe_in(
            &name,
            window,
            |app, _, _: &crate::composer::SendText, window, cx| {
                app.on_create_community(crate::createcommunity::Act::Next, window, cx)
            },
        )
        .detach();
        let filter = cx.new(|cx| {
            TextInput::new(t::create_community_friends_search(), cx).with_look(
                crate::composer::Look {
                    placeholder: white_a(0.35),
                    ..kit::field_look()
                },
            )
        });
        cx.subscribe(&filter, |this, input, _: &crate::composer::InputChanged, cx| {
            // `ccPasteNpub`: a pasted npub enters the list picked.
            let text = input.read(cx).text().to_string();
            if let Some(npub) = crate::newchat::extract_npub(&text).filter(|n| *n != this.store.borrow().my_npub)
                && let Some(m) = this.create_community.as_mut()
            {
                m.picked.insert(npub);
            }
            cx.notify()
        })
        .detach();
        window.focus(&name.focus_handle(cx), cx);
        let contacts: Option<HashSet<String>> = if self.live {
            None
        } else {
            Some(
                self.store
                    .borrow()
                    .chats
                    .iter()
                    .filter(|c| matches!(c.chat_type, vector_core::ChatType::DirectMessage))
                    .map(|c| c.id.clone())
                    .collect(),
            )
        };
        self.leave_community();
        self.profile = None;
        self.settings = None;
        self.new_chat = None;
        self.open = None;
        self.create_community = Some(crate::createcommunity::CreateCommunity {
            step: 1,
            name,
            public: false,
            busy: false,
            progress: None,
            error: None,
            created: None,
            link: None,
            link_qr: None,
            link_error: None,
            copied: false,
            filter,
            picked: HashSet::new(),
            contacts,
            icon: None,
            scroll: gpui::ScrollHandle::new(),
        });
        if self.live {
            let rx = backend::run(async {
                vector_core::db::events::get_dm_contact_npubs().unwrap_or_default()
            });
            cx.spawn(async move |this, cx| {
                let Ok(list) = rx.await else { return };
                this.update(cx, |this, cx| {
                    if let Some(m) = this.create_community.as_mut() {
                        m.contacts = Some(list.into_iter().collect());
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
        cx.notify();
    }

    fn make_invite_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(m) = self.create_community.as_mut() else {
            return;
        };
        let Some((id, _)) = m.created.clone() else {
            return;
        };
        m.link_error = None;
        m.progress = Some((t::create_community_link_making().into(), 0.5));
        let side = (114. * window.scale_factor()).round() as u32;
        let rx = backend::run(backend::community::create_public_invite(id.clone(), None));
        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else { return };
            this.update(cx, |this, cx| {
                let still_here = this.create_community.as_ref().and_then(|m| m.created.as_ref()).is_some_and(|c| c.0 == id);
                let Some(m) = this.create_community.as_mut().filter(|_| still_here) else {
                    if res.is_ok() {
                        this.show_toast(&t::create_community_link_ready(), cx);
                    }
                    return;
                };
                m.progress = None;
                match res {
                    Ok(link) => {
                        m.link_qr = crate::qr::image(&link, side);
                        m.link = Some(link);
                    }
                    Err(e) => m.link_error = Some(e),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn on_create_community(
        &mut self,
        act: crate::createcommunity::Act,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::createcommunity::Act;
        let Some(m) = self.create_community.as_mut() else {
            return;
        };
        match act {
            Act::Next => {
                if m.step == 1 && !m.name.read(cx).text().trim().is_empty() {
                    m.step = 2;
                }
            }
            Act::Back => {
                if !m.busy && m.step == 2 {
                    m.step = 1;
                    window.focus(&m.name.focus_handle(cx), cx);
                }
            }
            Act::Public(public) => m.public = public,
            Act::PickIcon => return self.pick_new_community_icon(window, cx),
            Act::Create => {
                if m.busy {
                    return;
                }
                let name = m.name.read(cx).text().trim().to_string();
                if !self.live {
                    m.created = Some(("fixture".into(), "fixture".into()));
                    m.step = 3;
                    cx.notify();
                    return;
                }
                m.busy = true;
                m.error = None;
                m.progress = Some((t::create_community_stage_creating().into(), 0.));
                let rx = backend::run(backend::community::create_community(name));
                // `ccStaged`: the stages walk on an easing toward 90% while the publish runs.
                cx.spawn(async move |this, cx| {
                    let stages = [
                        t::create_community_stage_creating(),
                        t::create_community_stage_online(),
                        t::create_community_stage_owner(),
                        t::create_community_stage_done(),
                    ];
                    let t0 = web_time::Instant::now();
                    loop {
                        cx.background_executor().timer(std::time::Duration::from_millis(120)).await;
                        let p = 0.9 * (1. - (-2.3 * t0.elapsed().as_secs_f32() / 3.5).exp());
                        let stage = stages[((p / 0.9 * stages.len() as f32) as usize).min(stages.len() - 1)].clone();
                        let busy = this
                            .update(cx, |this, cx| {
                                let Some(m) = this.create_community.as_mut().filter(|m| m.busy && m.created.is_none()) else {
                                    return false;
                                };
                                m.progress = Some((stage.into(), p));
                                cx.notify();
                                true
                            })
                            .unwrap_or(false);
                        if !busy {
                            break;
                        }
                    }
                })
                .detach();
                cx.spawn_in(window, async move |this, cx| {
                    let Ok(res) = rx.await else { return };
                    this.update_in(cx, |this, window, cx| {
                        let Some(m) = this.create_community.as_mut() else {
                            return;
                        };
                        m.busy = false;
                        m.progress = None;
                        match res {
                            Ok(ids) => {
                                if let Some(icon) = m.icon.take() {
                                    this.upload_new_community_icon(ids.0.clone(), icon, cx);
                                }
                                let Some(m) = this.create_community.as_mut() else {
                                    return;
                                };
                                m.created = Some(ids);
                                m.step = 3;
                                let public = m.public;
                                if public {
                                    this.make_invite_link(window, cx);
                                } else if let Some(m) = this.create_community.as_ref() {
                                    window.focus(&m.filter.focus_handle(cx), cx);
                                }
                                this.reload_communities(cx);
                            }
                            Err(e) => {
                                m.error = Some(e.clone());
                                this.notice(&t::create_community_failed(), e, cx);
                            }
                        }
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
            Act::RetryLink => self.make_invite_link(window, cx),
            Act::Copy => {
                if let Some(link) = m.link.clone() {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(link));
                    m.copied = true;
                    cx.spawn(async move |this, cx| {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(1600))
                            .await;
                        this.update(cx, |this, cx| {
                            if let Some(m) = this.create_community.as_mut() {
                                m.copied = false;
                                cx.notify();
                            }
                        })
                        .ok();
                    })
                    .detach();
                }
            }
            Act::ShowQr => {
                let Some(link) = m.link.clone() else { return };
                let side = (((self.vw * 0.72).min(320.) - 32.) * window.scale_factor()).round() as u32;
                if let Some(image) = crate::qr::image(&link, side) {
                    let focus = cx.focus_handle();
                    window.focus(&focus, cx);
                    self.qr = Some((image, focus));
                }
            }
            Act::Toggle(npub) => {
                if !m.picked.remove(&npub) {
                    m.picked.insert(npub);
                }
            }
            Act::Invite => {
                let (Some((id, _)), false) = (m.created.clone(), m.busy || m.picked.is_empty())
                else {
                    return;
                };
                if !self.live {
                    return self.on_create_community(Act::Finish, window, cx);
                }
                let picked: Vec<String> = m.picked.iter().cloned().collect();
                let n = picked.len();
                m.busy = true;
                m.error = None;
                m.progress = Some((t::create_community_link_preparing().into(), 0.05));
                let (step, mut steps) = futures::channel::mpsc::unbounded::<usize>();
                let rx = backend::run(async move {
                    let mut failed = 0usize;
                    for (i, npub) in picked.into_iter().enumerate() {
                        step.unbounded_send(i).ok();
                        if backend::community::invite(id.clone(), npub).await.is_err() {
                            failed += 1;
                        }
                    }
                    failed
                });
                cx.spawn_in(window, async move |this, cx| {
                    use futures::StreamExt;
                    while let Some(i) = steps.next().await {
                        let live = this.update(cx, |this, cx| {
                            if let Some(m) = this.create_community.as_mut() {
                                m.progress = Some((
                                    t::create_community_inviting(i + 1, n).into(),
                                    (i as f32 / n as f32).max(0.05),
                                ));
                                cx.notify();
                            }
                        });
                        if live.is_err() {
                            return;
                        }
                    }
                    let Ok(failed) = rx.await else { return };
                    let done = this.update(cx, |this, cx| {
                        let m = this.create_community.as_mut()?;
                        let label = if failed == n { t::create_community_invites_failed() } else { t::create_community_invites_sent() };
                        m.progress = Some((label.into(), 1.));
                        cx.notify();
                        Some(())
                    });
                    if !matches!(done, Ok(Some(()))) {
                        return;
                    }
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(350))
                        .await;
                    this.update_in(cx, |this, window, cx| {
                        let Some(m) = this.create_community.as_mut() else {
                            return;
                        };
                        m.busy = false;
                        m.progress = None;
                        if failed > 0 {
                            this.show_toast(
                                &t::create_community_invites_some_failed(failed),
                                cx,
                            );
                        }
                        this.on_create_community(Act::Finish, window, cx);
                    })
                    .ok();
                })
                .detach();
            }
            Act::Finish => {
                let id = m.created.as_ref().map(|c| c.0.clone());
                self.create_community = None;
                if let Some(id) = id.filter(|_| self.live) {
                    self.open_community(id, window, cx);
                }
            }
            Act::Cancel => {
                if m.busy {
                    return;
                }
                self.create_community = None;
            }
        }
        cx.notify();
    }

    /// A pasted npub is picked: a known profile directly, anyone else as a stranger whose
    /// profile is fetched.
    fn pasted_npub(&mut self, text: &str, cx: &mut Context<Self>) {
        let Some(npub) = crate::newchat::extract_npub(text) else {
            return;
        };
        let Some(n) = self.new_chat.as_mut() else {
            return;
        };
        let store = self.store.borrow();
        if npub == store.my_npub {
            return;
        }
        let known = store.profiles.contains_key(&npub);
        drop(store);
        n.picked = Some(npub.clone());
        if known || n.strangers.contains(&npub) {
            return;
        }
        n.strangers.push(npub.clone());
        if self.live {
            let _ = backend::run(async move {
                vector_core::profile::sync::load_profile(npub, &sync::ProfileHandler).await
            });
        }
        cx.notify();
    }

    fn on_new_chat(
        &mut self,
        act: crate::newchat::Act,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::newchat::Act;
        let Some(n) = self.new_chat.as_mut() else {
            return;
        };
        match act {
            Act::Toggle(npub) => {
                n.picked = if n.picked.as_ref() == Some(&npub) {
                    None
                } else {
                    Some(npub)
                };
                cx.notify();
            }
            Act::Start => {
                let Some(npub) = n.picked.clone() else { return };
                self.new_chat = None;
                self.store.borrow_mut().ensure_dm(&npub);
                self.open_chat(npub.into(), window, cx);
            }
            Act::Cancel => {
                self.new_chat = None;
                self.open = None;
                cx.notify();
            }
            Act::Hub => self.open_web("https://vectorapp.io/hub", cx),
            Act::Join => {
                let text = n.filter.read(cx).text().to_string();
                let Some(key) = crate::newchat::invite_key(&text) else {
                    if let Some(link) = crate::newchat::go_link(&text) {
                        self.new_chat = None;
                        self.open_go_link(link, window, cx);
                    }
                    return;
                };
                let Some(crate::newchat::Preview::Ready(info)) =
                    self.invite_previews.get(&key).cloned()
                else {
                    return;
                };
                if n.joining {
                    return;
                }
                if self.store.borrow().community(&info.community_id).is_some() {
                    self.new_chat = None;
                    self.open_community(info.community_id, window, cx);
                    return;
                }
                n.joining = true;
                cx.notify();
                self.join_by_link(key, info.name, window, cx);
            }
        }
    }

    /// Fixtures: ourselves and the first two contacts by name, as the reference mock lists them.
    fn fixture_accounts(&self) -> Vec<crate::switcher::Row> {
        let store = self.store.borrow();
        let active = &store.my_npub;
        let mut others: Vec<&crate::data::UiProfile> = store
            .profiles
            .values()
            .filter(|p| &p.id != active)
            .map(|p| &**p)
            .collect();
        others.sort_by_key(|p| p.name.to_lowercase());
        std::iter::once(store.profiles.get(active).map(|p| &**p))
            .flatten()
            .chain(others.into_iter().take(2))
            .map(|p| crate::switcher::Row {
                npub: p.id.to_string(),
                name: [&p.nickname, &p.display_name, &p.name]
                    .into_iter()
                    .find(|n| !n.is_empty())
                    .map(|n| n.to_string()),
                avatar: store.avatar_path(&p.id),
            })
            .collect()
    }

    fn show_switcher(
        &mut self,
        rows: Vec<crate::switcher::Row>,
        active: String,
        at_cap: bool,
        cx: &mut Context<Self>,
    ) {
        // A refresh after a removal keeps delete mode.
        let editing = self.switcher.as_ref().is_some_and(|s| s.editing);
        match self.profile.as_mut() {
            Some(p) => p.switcher = Some(editing),
            None if !self.is_slim && !self.switcher_up => return,
            None => {}
        }
        self.switcher = Some(crate::switcher::Switcher {
            rows,
            active,
            editing,
            at_cap,
        });
        cx.notify();
    }

    fn close_switcher(&mut self, cx: &mut Context<Self>) {
        self.switcher = None;
        self.switcher_up = false;
        if let Some(p) = self.profile.as_mut() {
            p.switcher = None;
        }
        cx.notify();
    }

    fn on_switcher(
        &mut self,
        act: crate::switcher::Act,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::switcher::Act;
        match act {
            Act::Close => self.close_switcher(cx),
            Act::Pick(npub) => {
                self.close_switcher(cx);
                if !self.live {
                    return;
                }
                let rx = backend::run(account::switch(npub));
                cx.spawn_in(window, async move |this, cx| {
                    let result = rx.await.unwrap_or_else(|_| Err(t::backend_stopped().into()));
                    this.update_in(cx, |this, window, cx| match result {
                        Ok(()) => this.reboot(window, cx),
                        Err(e) => this.notice_plain(&t::account_switch_failed(), &e, cx),
                    })
                    .ok();
                })
                .detach();
            }
            Act::Delete(npub) => {
                let Some(s) = self.switcher.as_ref() else {
                    return;
                };
                // A veiled row can't say which account it is, and this can't be undone.
                if self.store.borrow().streamer.on && npub != self.store.borrow().my_npub {
                    return self.show_toast(&t::account_delete_streamer(), cx);
                }
                let row = s.rows.iter().find(|r| r.npub == npub);
                let label = row
                    .and_then(|r| r.name.clone())
                    .unwrap_or_else(|| t::account_this().to_string());
                let last = s.rows.len() == 1;
                let mut text = t::account_remove_text(label).to_string();
                if last {
                    text.push_str("\n\n");
                    text.push_str(&t::account_remove_last());
                }
                let mut popup = kit::Popup::notice(t::account_remove_title());
                popup.text = Some(text.into());
                popup.confirm = t::dialog_confirm();
                popup.cancel = Some(t::dialog_cancel());
                self.popup = Some((popup, PopupAct::RemoveAccount { npub }));
                cx.notify();
            }
            Act::Add => {
                self.close_switcher(cx);
                if !self.live {
                    return;
                }
                let me = self.store.borrow().my_npub.clone();
                self.adding = Some((me, false));
                let view = cx.new(|cx| LoginView::adding(window, cx));
                self.attach_login(view, cx, window);
            }
        }
    }

    fn remove_account(&mut self, npub: String, window: &mut Window, cx: &mut Context<Self>) {
        self.remove_account_or(npub, t::account_delete_failed(), window, cx);
    }

    fn remove_account_or(
        &mut self,
        npub: String,
        fail: SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.live {
            if let Some(s) = self.switcher.as_mut() {
                s.rows.retain(|r| r.npub != npub);
            }
            return;
        }
        let rx = backend::run(account::delete(npub));
        cx.spawn_in(window, async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err(t::backend_stopped().into()));
            this.update_in(cx, |this, window, cx| match result {
                Ok(true) => this.reboot(window, cx),
                Ok(false) => this.open_switcher(cx),
                Err(e) => this.notice_plain(&fail, &e, cx),
            })
            .ok();
        })
        .detach();
    }

    fn on_add_profile(
        &mut self,
        e: &crate::login::AddProfile,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::login::AddProfile;
        let Some((back, committed)) = self.adding.as_mut() else {
            return;
        };
        match e {
            AddProfile::Committed => *committed = true,
            AddProfile::Back if !*committed => {
                self.adding = None;
                self.screen = Screen::Main;
                cx.notify();
            }
            AddProfile::Back => {
                let back = back.clone();
                self.adding = None;
                // The account being returned to keeps its own network.
                let rx = backend::run(backend::transport::prelogin_abandon());
                cx.spawn_in(window, async move |this, cx| {
                    let _ = rx.await;
                    let _ = this.update_in(cx, |this, window, cx| {
                        let _ = account::set_active(&back);
                        this.reboot(window, cx);
                    });
                })
                .detach();
            }
        }
    }

    /// Pick a new banner or avatar in Edit Mode; an avatar is cropped square first.
    fn pick_picture(&mut self, banner: bool, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            filters: crate::pickers::picture(),
            prompt: Some(
                if banner {
                    t::profile_pick_banner()
                } else {
                    t::profile_pick_avatar()
                },
            ),
        });
        let window = window.window_handle();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let paths = cx.background_executor().spawn(async move { crate::picked::on_disk(paths) }).await;
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let Some(ext) = backend::upload::picture_ext(&path) else {
                this.update(cx, |this, cx| {
                    this.notice(
                        &t::profile_unsupported(),
                        t::profile_unsupported_text().into(),
                        cx,
                    )
                })
                .ok();
                return;
            };
            let file = path.clone();
            let decoded = cx
                .background_executor()
                .spawn(async move {
                    crate::pic::read(&file)
                        .ok()
                        .and_then(|b| crate::media::decode(&b, &ext, (2048, 2048)))
                })
                .await;
            let Some((image, w, h)) = decoded else {
                this.update(cx, |this, cx| {
                    this.notice(
                        &t::profile_unreadable(),
                        t::profile_unreadable_text().into(),
                        cx,
                    )
                })
                .ok();
                return;
            };
            let image = Arc::new(image);
            window
                .update(cx, |_, window, cx| {
                    this.update(cx, |this, cx| {
                        let Some(edit) = this.profile.as_mut().and_then(|p| p.edit.as_mut()) else {
                            return;
                        };
                        if banner {
                            edit.banner = Some(crate::profile::Pick {
                                path,
                                crop: None,
                                preview: image,
                            });
                            cx.notify();
                            return;
                        }
                        let cropper = cx.new(|cx| {
                            crate::cropper::Cropper::new(
                                image,
                                (w, h),
                                t::crop_avatar_title(),
                                t::crop_avatar_hint(),
                                true,
                                window,
                                cx,
                            )
                        });
                        cx.subscribe_in(
                            &cropper,
                            window,
                            |this, _, answer: &crate::cropper::Answer, window, cx| {
                                this.on_crop(answer, window, cx)
                            },
                        )
                        .detach();
                        this.cropper = Some((cropper, path));
                        cx.notify();
                    })
                    .ok();
                })
                .ok();
        })
        .detach();
    }

    /// The avatar as it will upload, previewed in place.
    fn on_crop(&mut self, answer: &crate::cropper::Answer, _: &mut Window, cx: &mut Context<Self>) {
        let Some((_, path)) = self.cropper.take() else {
            return;
        };
        cx.notify();
        let crate::cropper::Answer::Crop(crop) = answer else {
            return;
        };
        let crop = crop.clone();
        cx.spawn(async move |this, cx| {
            let file = path.clone();
            let c2 = crop.clone();
            let preview = cx
                .background_executor()
                .spawn(async move {
                    let bytes = crate::pic::read(&file).map_err(|e| e.to_string())?;
                    let (out, ext) = backend::upload::prepared(bytes, false, Some(c2))?;
                    crate::media::decode(&out, ext, (512, 512))
                        .map(|(i, _, _)| i)
                        .ok_or_else(|| t::profile_image_unreadable().to_string())
                })
                .await;
            this.update(cx, |this, cx| match preview {
                Ok(image) => {
                    if let Some(edit) = this.profile.as_mut().and_then(|p| p.edit.as_mut()) {
                        edit.avatar = Some(crate::profile::Pick {
                            path,
                            crop: Some(crop),
                            preview: Arc::new(image),
                        });
                        cx.notify();
                    }
                }
                Err(e) => this.notice(&t::profile_crop_failed(), e, cx),
            })
            .ok();
        })
        .detach();
    }

    /// Upload a picked picture and publish it; an uncropped banner shows as picked meanwhile.
    fn save_picture(
        &mut self,
        npub: &str,
        pick: crate::profile::Pick,
        banner: bool,
        cx: &mut Context<Self>,
    ) {
                let prev = self
            .store
            .borrow()
            .profiles
            .get(npub)
            .map(|p| p.banner_cached().to_string());
        if banner && let Some(me) = self.store.borrow_mut().profiles.edit().get_mut(npub) {
            me.set_banner_cached(pick.path.to_string_lossy().into_owned());
        }
        if !self.live {
            return;
        }
        let rx = backend::run(backend::upload::picture(pick.path, banner, pick.crop));
        let npub = npub.to_string();
        cx.spawn(async move |this, cx| {
            let err = match rx.await {
                Ok(Ok(_)) => return,
                Ok(Err(e)) => e,
                Err(e) => e.to_string(),
            };
            this.update(cx, |this, cx| {
                if banner
                    && let (Some(me), Some(prev)) =
                        (this.store.borrow_mut().profiles.edit().get_mut(&npub), prev)
                {
                    me.set_banner_cached(prev);
                }
                this.notice(&if banner { t::profile_banner_upload_failed() } else { t::profile_avatar_upload_failed() }, err, cx);
            })
            .ok();
        })
        .detach();
    }

    fn confirm_block_request(&mut self, npub: String, cx: &mut Context<Self>) {
        let mut popup = kit::Popup::notice(t::block_user_title());
        popup.text = Some(
            t::block_user_text()
                .into(),
        );
        popup.confirm = t::dialog_confirm();
        popup.cancel = Some(t::dialog_cancel());
        self.popup = Some((popup, PopupAct::BlockRequest { npub }));
        cx.notify();
    }

    /// Accept lets what they sent load as the settings allow, and moves the chat to Messages.
    fn accept_request(&mut self, npub: String, cx: &mut Context<Self>) {
        let lift = |this: &mut Self, npub: &str, cx: &mut Context<Self>| {
            if let Some(chat) = this.store.borrow_mut().chat_mut(npub) {
                chat.metadata
                    .insert(vector_core::chat::ACCEPTED_KEY, "true".into());
            }
            this.media.borrow_mut().meta_asked.clear();
            cx.notify();
        };
        if !self.live {
            lift(self, &npub, cx);
            return;
        }
        let rx = backend::run(backend::prefs::accept(npub.clone()));
        cx.spawn(async move |this, cx| {
            let ok = matches!(rx.await, Ok(Ok(())));
            this.update(cx, |this, cx| {
                if ok {
                    lift(this, &npub, cx)
                } else {
                    this.show_toast(&t::request_accept_failed(), cx)
                }
            })
            .ok();
        })
        .detach();
    }

    /// Re-ask which request senders share a Community with us when the requests change.
    fn sync_request_mutuals(&mut self, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        let asking: Vec<String> = {
            let store = self.store.borrow();
            store
                .chats
                .iter()
                .filter(|c| store.is_request(c))
                .map(|c| c.id.clone())
                .collect()
        };
        if asking == self.mutuals_asked {
            return;
        }
        self.mutuals_asked = asking.clone();
        if asking.is_empty() {
            self.store.borrow_mut().mutuals.clear();
            return;
        }
        let rx = backend::run(backend::prefs::request_mutuals());
        cx.spawn(async move |this, cx| {
            let Ok(next) = rx.await else { return };
            this.update(cx, |this, cx| {
                if this.mutuals_asked == asking {
                    this.store.borrow_mut().mutuals = next.into_iter().collect();
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// `blockedBySync`: account edits wait until the first sync lands, or it would undo them.
    pub(super) fn blocked_by_sync(&mut self, cx: &mut Context<Self>) -> bool {
        if self.live && self.syncing {
            self.show_toast(&t::account_syncing(), cx);
            return true;
        }
        false
    }

    fn set_blocked(&mut self, npub: String, block: bool, cx: &mut Context<Self>) {
        self.set_blocked_toast(npub, block, if block { t::block_user_done() } else { t::unblock_user_done() }, cx);
    }

    fn set_blocked_toast(&mut self, npub: String, block: bool, done: SharedString, cx: &mut Context<Self>) {
        if !self.live {
            if let Some(p) = self.store.borrow_mut().profiles.edit().get_mut(&npub) {
                p.is_blocked = block;
            }
            self.show_toast(&done, cx);
            return;
        }
        let rx = if block {
            backend::run(backend::prefs::block(npub.clone()))
        } else {
            backend::run(backend::prefs::unblock(npub.clone()))
        };
        cx.spawn(async move |this, cx| {
            let Ok(true) = rx.await else { return };
            this.update(cx, |this, cx| {
                if let Some(p) = this.store.borrow_mut().profiles.edit().get_mut(&npub) {
                    p.is_blocked = block;
                }
                this.show_toast(&done, cx);
            })
            .ok();
        })
        .detach();
    }

    fn set_nickname(&mut self, npub: String, nick: String, cx: &mut Context<Self>) {
        if nick.chars().count() >= 30 {
            let mut popup = kit::Popup::notice(t::profile_nickname_long_title());
            popup.text = Some(t::profile_nickname_long_text(nick.chars().count()));
            self.popup = Some((popup, PopupAct::Notice));
            cx.notify();
            return;
        }
        if let Some(p) = self.store.borrow_mut().profiles.edit().get_mut(&npub) {
            p.nickname = nick.clone();
        }
        cx.notify();
        if self.live {
            let _ = backend::run(backend::prefs::set_nickname(npub, nick));
        }
    }

    /// `showToast`: one line over a bottom gradient, for 1.5s plus 40ms a character.
    /// The account another device sent has arrived: the login screen signs in with it.
    fn finish_transfer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let security = self.security.clone();
        let Screen::Login(view) = &self.screen else {
            security.update(cx, |f, cx| {
                f.transfer_finished(Err(t::account_sign_out_first().into()), cx)
            });
            return;
        };
        let rx = view.update(cx, |v, cx| v.finish_transfer(window, cx));
        cx.spawn(async move |_, cx| {
            let result = rx.await.unwrap_or_else(|_| Err(t::backend_stopped().into()));
            security.update(cx, |f, cx| f.transfer_finished(result, cx));
        })
        .detach();
    }

    fn on_security(
        &mut self,
        e: &crate::security::Event,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match e {
            crate::security::Event::State { enabled, kind } => {
                if let Some(s) = self.settings.as_mut() {
                    s.on.insert("encryption", *enabled);
                    s.sec_kind = kind.clone();
                }
                cx.notify();
            }
            crate::security::Event::Toast(text) => self.show_toast(text, cx),
            crate::security::Event::Received => self.finish_transfer(window, cx),
            crate::security::Event::Scan => self.open_qr_scanner(window, cx),
        }
    }

    fn show_toast(&mut self, text: &str, cx: &mut Context<Self>) {
        let text = &*crate::coretext::say(text);
        let at = web_time::Instant::now();
        self.toast = Some((text.to_string().into(), at));
        let hold = (1500 + text.chars().count() as u64 * 40).min(6000);
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(hold))
                .await;
            this.update(cx, |_, cx| cx.notify()).ok();
            cx.background_executor()
                .timer(std::time::Duration::from_millis(320))
                .await;
            this.update(cx, |this, cx| {
                if this.toast.as_ref().is_some_and(|(_, t)| *t == at) {
                    this.toast = None;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn toast_view(&self, window: &mut Window) -> Option<AnyElement> {
        let (text, at) = self.toast.as_ref()?;
        let hold = (1500 + text.chars().count() as u64 * 40).min(6000) as f32 / 1000.;
        let e = at.elapsed().as_secs_f32();
        let opacity = if e < 0.3 {
            e / 0.3
        } else if e < hold {
            1.
        } else {
            (1. - (e - hold) / 0.3).max(0.)
        };
        if opacity < 1. && opacity > 0. {
            window.request_animation_frame();
        }
        Some(
            gpui::deferred(
                div()
                    .absolute()
                    .inset_0()
                    .opacity(opacity)
                    .child(div().absolute().inset_0().bg(gpui::linear_gradient(
                        180.,
                        gpui::linear_color_stop(ca(0, 0, 0, 0.), 0.5),
                        gpui::linear_color_stop(ca(0, 0, 0, 0.8), 1.),
                    )))
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom(px(80.))
                            .px(px(16.))
                            .flex()
                            .justify_center()
                            .child(
                                div()
                                    .min_w_0()
                                    .max_w_full()
                                    .text_center()
                                    .px(px(24.))
                                    .py(px(12.))
                                    .rounded(px(8.))
                                    .border_1()
                                    .border_color(c(0x2c2e2f))
                                    .bg(ca(0, 0, 0, 0.8))
                                    .text_size(px(14.))
                                    .line_height(px(24.))
                                    .text_color(c(0xffffff))
                                    .child(text.clone()),
                            ),
                    ),
            )
            .with_priority(20)
            .into_any_element(),
        )
    }
}

// ── #status-dialog ──────────────────────────────────────────────────────────────────────

/// A status is one line of at most this many characters.
const STATUS_MAX: usize = 120;

impl VectorApp {
    fn open_status(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let current = self
            .store
            .borrow()
            .me()
            .map(|p| p.status().title.clone())
            .unwrap_or_default();
        let look = crate::composer::Look {
            family: RUBIK,
            size: px(14.5),
            line_height: px(20.),
            color: c(0xffffff),
            placeholder: white_a(0.3),
            ..Default::default()
        };
        let input = cx.new(|cx| {
            let mut i = TextInput::new(t::profile_status_placeholder(), cx)
                .with_look(look)
                .twemoji()
                .keep_on_submit()
                .submit_empty();
            i.set_text(&current, cx);
            i
        });
        cx.subscribe(&input, |app, _, _: &SendText, cx| app.save_status(None, cx))
            .detach();
        cx.subscribe_in(&input, window, |app, _, _: &CancelInput, window, cx| {
            if app.picker_open && app.picker_status {
                app.close_picker(window, cx);
                return;
            }
            app.status = None;
            cx.notify();
        })
        .detach();
        cx.subscribe(&input, |_, input, _: &crate::composer::InputChanged, cx| {
            let text = input.read(cx).text().to_string();
            let clean: String = text.replace('\n', " ").chars().take(STATUS_MAX).collect();
            if clean != text {
                input.update(cx, |i, cx| i.set_text(&clean, cx));
            }
            cx.notify();
        })
        .detach();
        window.focus(&input.focus_handle(cx), cx);
        self.status = Some(input);
        cx.notify();
    }

    /// Publish the status (`Some("")` clears it), echoing it at once and rolling back on failure.
    fn save_status(&mut self, text: Option<String>, cx: &mut Context<Self>) {
        let Some(input) = self.status.take() else {
            return;
        };
        if self.picker_status {
            self.picker_open = false;
            self.picker_status = false;
        }
        let status = text.unwrap_or_else(|| input.read(cx).text().trim().to_string());
        let me = self.store.borrow().my_npub.clone();
        let old = self
            .store
            .borrow_mut()
            .profiles
            .edit()
            .get_mut(&me)
            .map(|p| std::mem::replace(&mut p.status_mut().title, status.clone()));
        cx.notify();
        if !self.live {
            return;
        }
        let rx = backend::run(vector_core::profile::sync::update_status(status));
        cx.spawn(async move |this, cx| {
            if let Ok(true) = rx.await {
                return;
            }
            this.update(cx, |this, cx| {
                if let (Some(old), Some(p)) = (old, this.store.borrow_mut().profiles.edit().get_mut(&me)) {
                    p.status_mut().title = old;
                }
                let mut popup = kit::Popup::notice(t::profile_status_failed());
                popup.text = Some(t::profile_status_failed_text());
                this.popup = Some((popup, PopupAct::Notice));
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn status_view(
        &self,
        store: &Store,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (input, shown) = self.fades.status.track(self.status.as_ref(), window)?;
        let panel = self.picker_open && self.picker_status;
        let raw = input.read(cx).text().to_string();
        let text = raw.trim().to_string();
        let empty = text.is_empty();
        let none = t::profile_status_none();
        let remaining = STATUS_MAX as i64 - raw.chars().count() as i64;
        let had = store.me().is_some_and(|p| !p.status().title.is_empty());
        let card =
            div()
                .id("status-dialog-card")
                .w(px(380.))
                .flex()
                .flex_col()
                .pt(px(14.))
                .px(px(16.))
                .pb(px(12.))
                .rounded(px(18.))
                .border_1()
                .border_color(c(0x2c2e2f))
                .bg(c(0x101010))
                .shadow(vec![gpui::BoxShadow {
                    color: ca(0, 0, 0, 0.55),
                    offset: gpui::point(px(0.), px(18.)),
                    blur_radius: px(60.),
                    spread_radius: px(0.),
                    inset: false,
                }])
                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .h(px(24.))
                        .mb(px(12.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(11.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(white_a(0.45))
                                .child(t::profile_status_title().to_uppercase()),
                        )
                        .child(
                            div()
                                .id("status-dialog-x")
                                .px(px(6.))
                                .py(px(4.))
                                .text_size(px(14.))
                                .line_height(px(14.))
                                .text_color(white_a(0.4))
                                .hover(|s| s.text_color(c(0xffffff)))
                                .cursor_pointer()
                                .on_click(cx.listener(|app, _, _, cx| {
                                    app.status = None;
                                    cx.notify();
                                }))
                                .child("✕"),
                        ),
                )
                .child(
                    div()
                        .mb(px(12.))
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .min_w_0()
                        .child(
                            div()
                                .size(px(34.))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(c(0x1a1a1a))
                                .child(avatar(store, &store.my_npub, 34.)),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .px(px(14.))
                                .py(px(7.))
                                .rounded_full()
                                .bg(c(0x1a1a1a))
                                .border_1()
                                .border_color(c(0x262626))
                                .when(empty, |d| d.opacity(0.45))
                                .child(
                                    div()
                                        .size(px(8.))
                                        .flex_shrink_0()
                                        .rounded_full()
                                        .bg(c(if empty { 0x555555 } else { ACCENT }))
                                        .when(!empty, |d| {
                                            d.shadow(vec![gpui::BoxShadow {
                                                color: crate::theme::ta(crate::theme::ACCENT, 0.6),
                                                offset: gpui::point(px(0.), px(0.)),
                                                blur_radius: px(6.),
                                                spread_radius: px(0.),
                                                inset: false,
                                            }])
                                        }),
                                )
                                .child(
                                    div()
                                        .min_w_0()
                                        .truncate()
                                        .text_size(px(13.5))
                                        .line_height(px(24.))
                                        .text_color(c(0xffffff))
                                        .child(crate::inline::emoji_line(
                                            if empty { &none } else { &text },
                                            crate::inline::Look::new(INTER, 13.5, 24., c(0xffffff)),
                                            16.,
                                            3.,
                                        )),
                                ),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .p(px(2.))
                        .pl(px(14.))
                        .rounded(px(12.))
                        .bg(c(0x1a1a1a))
                        .border_1()
                        .border_color(c(0x3d4040))
                        .child(div().flex_1().min_w_0().py(px(9.)).px(px(4.)).child(input))
                        .child(
                            div()
                                .min_w(px(22.))
                                .text_right()
                                .text_size(px(11.))
                                .text_color(if remaining <= 10 {
                                    c(0xffb347)
                                } else {
                                    white_a(0.35)
                                })
                                .when(remaining <= 30, |d| d.child(remaining.to_string())),
                        )
                        .child(
                            div()
                                .id("status-emoji-btn")
                                .ml(px(2.))
                                .size(px(40.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .opacity(0.7)
                                .hover(|s| s.opacity(1.))
                                .cursor_pointer()
                                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                                    cx.stop_propagation()
                                })
                                .on_click(cx.listener(|app, _, window, cx| {
                                    app.toggle_status_picker(window, cx)
                                }))
                                .child(
                                    svg()
                                        .path(if self.picker_open && self.picker_status {
                                            "icons/wink-face.svg"
                                        } else {
                                            "icons/smile-face.svg"
                                        })
                                        .size(px(20.))
                                        .text_color(c(0xffffff)),
                                ),
                        ),
                )
                .child(
                    div()
                        .mt(px(12.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .id("status-btn-clear")
                                .px(px(2.))
                                .py(px(6.))
                                .text_size(px(12.5))
                                .text_color(white_a(0.4))
                                .hover(|s| s.text_color(c(0xffffff)))
                                .cursor_pointer()
                                .when(!had, |d| d.invisible())
                                .on_click(cx.listener(|app, _, _, cx| {
                                    app.save_status(Some(String::new()), cx)
                                }))
                                .child(t::profile_status_clear()),
                        )
                        .child(
                            div()
                                .id("status-btn-save")
                                .px(px(26.))
                                .py(px(9.))
                                .rounded(px(10.))
                                .bg(c(ACCENT))
                                .text_color(c(0x06130d))
                                .text_size(px(14.))
                                .line_height(px(17.))
                                .font_weight(FontWeight::BOLD)
                                .cursor_pointer()
                                .on_click(cx.listener(|app, _, _, cx| app.save_status(None, cx)))
                                .child(t::dialog_save()),
                        ),
                );
        Some(
            gpui::deferred(gpui::pass_through(
                div()
                    .id("status-dialog")
                    .absolute()
                    .inset_0()
                    .flex()
                    .justify_center()
                    .map(|d| {
                        if panel {
                            d.items_start().pt(px(
                                24f32.max(f32::from(window.viewport_size().height) * 0.07)
                            ))
                        } else {
                            d.items_center()
                        }
                    })
                    .bg(ca(0, 0, 0, 0.72))
                    .occlude()
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(|app, _, window, cx| {
                            // The first outside press dismisses the panel; the next, the dialog.
                            if app.picker_open && app.picker_status {
                                app.close_picker(window, cx);
                                return;
                            }
                            app.status = None;
                            cx.notify();
                        }),
                    )
                    .opacity(shown)
                    .child(kit::pop_or_out("status-dialog-pop", card, 160, shown))
                    .when(panel, |d| {
                        d.child(
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .bottom(px(10.))
                                .flex()
                                .justify_center()
                                .child(
                                    div()
                                        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                                            cx.stop_propagation()
                                        })
                                        .child(self.emoji_picker.clone()),
                                ),
                        )
                    }),
            shown < 1.,
            ))
            .with_priority(10)
            .into_any_element(),
        )
    }
}

// ── #qr-overlay ─────────────────────────────────────────────────────────────────────────

impl VectorApp {
    fn qr_view(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let ((image, focus), shown) = self.fades.qr.track(self.qr.as_ref(), window)?;
        let tile = (self.vw * 0.72).min(320.);
        let close = |app: &mut Self, cx: &mut Context<Self>| {
            app.qr = None;
            cx.notify();
        };
        let card = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(22.))
            .p(px(24.))
            .rounded(px(18.))
            .border_1()
            .border_color(c(0x2c2e2f))
            .bg(c(0x101010))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .w(px(tile))
                    .p(px(16.))
                    .rounded(px(10.))
                    .bg(c(0xffffff))
                    .child(img(image).size(px(tile - 32.))),
            )
            .child(
                div()
                    .id("qr-overlay-close")
                    .w_full()
                    .py(px(12.))
                    .rounded(px(12.))
                    .bg(c(ACCENT))
                    .text_color(c(0x000000))
                    .text_size(px(16.))
                    .line_height(px(19.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_center()
                    .cursor_pointer()
                    .on_click(cx.listener(move |app, _, _, cx| close(app, cx)))
                    .child(t::dialog_close()),
            );
        Some(
            gpui::deferred(gpui::pass_through(
                div()
                    .id("qr-overlay")
                    .track_focus(&focus)
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(ca(0, 0, 0, 0.88))
                    .occlude()
                    .on_key_down(cx.listener(move |app, e: &gpui::KeyDownEvent, _, cx| {
                        if e.keystroke.key == "escape" {
                            close(app, cx);
                        }
                    }))
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(move |app, _, _, cx| close(app, cx)),
                    )
                    .opacity(shown)
                    .child(kit::pop_or_out("qr-overlay-pop", card, 160, shown)),
            shown < 1.,
            ))
            .with_priority(10)
            .into_any_element(),
        )
    }
}

/// Fixtures: the reference's relay and server rows.
fn fixture_network() -> (
    Vec<backend::network::RelayRow>,
    Vec<vector_core::blossom_servers::BlossomServerInfo>,
) {
    use backend::network::RelayRow;
    use vector_core::blossom_stats::ServerStatus;
    let relay =
        |url: &str, status: &'static str, is_default: bool, enabled: bool, mode: &str| RelayRow {
            url: url.into(),
            status,
            is_default,
            enabled,
            mode: mode.into(),
        };
    let relays = vec![
        relay("wss://jskitty.com/nostr", "connected", true, true, "both"),
        relay(
            "wss://asia.vectorapp.io/nostr",
            "connected",
            true,
            true,
            "both",
        ),
        relay(
            "wss://nostr.computingcache.com",
            "connecting",
            true,
            true,
            "both",
        ),
        relay("wss://relay.ditto.pub", "disabled", true, false, "both"),
        relay(
            "wss://relay.example.org",
            "disconnected",
            false,
            true,
            "read",
        ),
    ];
    let server =
        |url: &str,
         enabled: bool,
         state: &'static str,
         label: &'static str,
         tone: &'static str,
         latency_ms: Option<u32>| vector_core::blossom_servers::BlossomServerInfo {
            url: url.into(),
            is_default: true,
            is_custom: false,
            enabled,
            status: ServerStatus {
                state,
                label,
                tone,
                latency_ms,
            },
        };
    let servers = vec![
        server(
            "https://magnitude.vectorapp.io",
            true,
            "online",
            "Online", // i18n-exempt: fixture
            "connected",
            Some(84),
        ),
        server(
            "https://blossom.ditto.pub",
            true,
            "untested",
            "Untested", // i18n-exempt: fixture
            "disabled",
            None,
        ),
        server(
            "https://blossom.primal.net",
            false,
            "disabled",
            "Disabled", // i18n-exempt: fixture
            "disabled",
            None,
        ),
    ];
    (relays, servers)
}

// ── voice recorder ──────────────────────────────────────────────────────────────────────

/// Run blocking recorder work off the UI thread.
fn rec_thread<T: Send + 'static>(
    f: impl FnOnce() -> T + Send + 'static,
) -> futures::channel::oneshot::Receiver<T> {
    let (tx, rx) = futures::channel::oneshot::channel();
    // spawn-detached: device I/O on bytes in hand, no account state.
    crate::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx
}

impl VectorApp {
    fn rec_ui(&mut self, ui: crate::recorder::Ui, _: &mut Window, cx: &mut Context<Self>) {
        use crate::recorder::{Effect, State, Ui};
        match ui {
            Ui::Press(at) => {
                if self.open.is_none() {
                    return;
                }
                let Some(press) = self.rec.press(at) else { return };
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(crate::recorder::HOLD_MS))
                        .await;
                    this.update(cx, |app, cx| {
                        if app.rec.press == press && app.rec.state == State::Pending {
                            app.rec_start(press, cx);
                        }
                    })
                    .ok();
                })
                .detach();
            }
            Ui::Move(at) => match self.rec.moved(at) {
                Effect::Cancel => self.rec_cancel(),
                Effect::Lock => self.rec.lock(),
                _ => {}
            },
            Ui::Release => {
                if self.rec.released() == Effect::Stop {
                    self.rec_stop(cx);
                }
            }
            Ui::DotClick => {
                if self.rec.state == State::Locked {
                    self.rec_stop(cx);
                }
            }
            Ui::Delete => {
                if let Some(id) = self.rec.source {
                    let _ = crate::audio::engine().map(|e| e.stop(id));
                }
                vector_media::voice::AudioRecorder::global().cancel();
                self.rec.idle();
            }
            Ui::PlayPause => {
                let Some(id) = self.rec.source else { return };
                let Ok(e) = crate::audio::engine() else { return };
                if self.rec.playing {
                    let _ = e.pause(id);
                    self.rec.paused();
                } else {
                    let pos = self.rec.position();
                    let pos = if pos >= self.rec.duration { 0 } else { pos };
                    let _ = e.seek(id, pos);
                    if e.play(id).is_ok() {
                        self.rec.played(pos);
                    }
                }
            }
            Ui::Dictate => {
                if self.rec.state != crate::recorder::State::Preview || self.rec.dictating {
                    return;
                }
                self.rec.dictating = true;
                let source = self.rec.source;
                #[cfg(not(target_family = "wasm"))]
                let rx = rec_thread(|| tauri::async_runtime::block_on(backend::transcribe::transcribe_recording()));
                #[cfg(target_family = "wasm")]
                let rx = backend::run(backend::transcribe::transcribe_recording());
                cx.spawn(async move |this, cx| {
                    let res = rx.await.unwrap_or_else(|e| Err(e.to_string()));
                    this.update_in(cx, |app, window, cx| {
                        // Deleted meanwhile: the words go with it.
                        if app.rec.source != source || app.rec.state != crate::recorder::State::Preview {
                            return;
                        }
                        app.rec.dictating = false;
                        let text = match res {
                            Ok(t) if !t.is_empty() => t,
                            Ok(_) => return app.show_toast(&t::composer_no_words(), cx),
                            Err(_) => return app.show_toast(&t::composer_transcribe_failed(), cx),
                        };
                        if let Some(id) = app.rec.source {
                            let _ = crate::audio::engine().map(|e| e.stop(id));
                        }
                        app.rec.idle();
                        if matches!(app.mode, Mode::Edit { .. }) {
                            app.mode = Mode::Normal;
                            app.unhold_edit(cx);
                        }
                        app.input.update(cx, |i, cx| {
                            let now = i.text().trim().to_string();
                            // i18n-exempt: joins dictated words onto the draft
                            let joined = if now.is_empty() { text } else { format!("{} {text}", i.text()) };
                            i.set_text(&joined, cx)
                        });
                        window.focus(&app.input.read(cx).focus_handle(cx), cx);
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
            Ui::Seek(f) => {
                let Some(id) = self.rec.source else { return };
                let ms = (f.clamp(0., 1.) * self.rec.duration as f32) as u64;
                if let Ok(e) = crate::audio::engine() {
                    let _ = e.seek(id, ms);
                }
                self.rec.seek(ms);
            }
        }
        cx.notify();
    }

    fn rec_start(&mut self, press: u64, cx: &mut Context<Self>) {
        // The macOS access prompt runs on Tokio's blocking pool, so it asks from the runtime.
        #[cfg(target_family = "wasm")]
        let rx = {
            let rec = vector_media::voice::AudioRecorder::global();
            rec.prime();
            backend::run(rec.start_capture())
        };
        #[cfg(not(target_family = "wasm"))]
        let rx = backend::run(async {
            vector_media::mic_access::require().await?;
            rec_thread(|| {
                crate::audio::engine()?;
                vector_media::voice::AudioRecorder::global().start()
            })
            .await
            .unwrap_or_else(|e| Err(e.to_string()))
        });
        cx.spawn(async move |this, cx| {
            let done = rx.await.unwrap_or_else(|e| Err(e.to_string()));
            this.update(cx, |app, cx| {
                use crate::recorder::State;
                let live = app.rec.press == press && app.rec.state == State::Pending;
                match done {
                    Ok(()) if live => app.rec.recording(),
                    Ok(()) => vector_media::voice::AudioRecorder::global().cancel(),
                    Err(e) if e == vector_media::mic_access::DENIED => {
                        app.rec.idle();
                        app.mic_access(cx);
                    }
                    Err(e) => {
                        app.rec.idle();
                        app.notice(&t::composer_recording_error(), e, cx);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn rec_cancel(&mut self) {
        vector_media::voice::AudioRecorder::global().cancel();
        self.rec.cancel();
    }

    fn rec_stop(&mut self, cx: &mut Context<Self>) {
        self.rec.status = t::composer_processing();
        #[cfg(target_family = "wasm")]
        let rx = backend::run(vector_media::voice::AudioRecorder::global().finish());
        #[cfg(not(target_family = "wasm"))]
        let rx = rec_thread(|| vector_media::voice::AudioRecorder::global().stop());
        cx.spawn(async move |this, cx| {
            let done = rx.await.unwrap_or_else(|e| Err(e.to_string()));
            this.update(cx, |app, cx| {
                match done {
                    Ok(r) => {
                        app.rec.preview(r.id, r.duration_ms);
                        app.rec.can_dictate = {
                            let model = backend::transcribe::choice().0;
                            backend::transcribe::downloaded(&model)
                        };
                    }
                    Err(e) => {
                        log::warn!("recording stop failed: {e}");
                        app.rec.idle();
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn send_voice(&mut self, cx: &mut Context<Self>) {
        let Some(receiver) = self.open.clone() else { return };
        let reply = match std::mem::replace(&mut self.mode, Mode::Normal) {
            Mode::Reply { id, .. } => id,
            other => {
                self.mode = other;
                String::new()
            }
        };
        self.rec.idle();
        cx.notify();
        let rx = backend::run(messaging::send_voice(receiver.to_string(), reply));
        cx.spawn(async move |this, cx| {
            let err = match rx.await {
                Ok(Ok(())) => return,
                Ok(Err(e)) => e,
                Err(e) => e.to_string(),
            };
            this.update(cx, |this, cx| this.notice(&t::composer_voice_failed(), err, cx))
                .ok();
        })
        .detach();
    }
}

/// `VECTOR_SYNC_REPORT=epoch-error` fails the epoch read alone.
fn sync_report_fixture(f: Option<serde_json::Value>) -> (Result<serde_json::Value, String>, Result<serde_json::Value, String>) {
    let f = f.unwrap_or_default();
    let epoch = if std::env::var("VECTOR_SYNC_REPORT").is_ok_and(|v| v == "epoch-error") {
        Err("relay timed out".to_string()) // i18n-exempt: fixture
    } else {
        Ok(f["epoch"].clone())
    };
    (Ok(f["control"].clone()), epoch)
}

/// `startKeyLink`: a pin's link to share, when it names a place a link can carry.
fn start_key_link(key: &str) -> Option<String> {
    const PLACE: &str = "https://vectorapp.io/go#";
    let mut parts = key.split('/');
    match parts.next()? {
        "c" => {
            let community = parts.next()?;
            Some(match parts.next() {
                Some(ch) if !ch.is_empty() => format!("{PLACE}c/{community}/{ch}"),
                _ => format!("{PLACE}c/{community}"),
            })
        }
        "app" => Some(format!("{PLACE}nexus/{}", parts.next()?)),
        // i18n-exempt: go link
        "settings" | "nexus" | "requests" => Some(format!("{PLACE}{key}")),
        _ => None,
    }
}

/// What would make a relay move worse than it looks, each said once.
fn relay_cautions(checks: &[vector_core::community::v2::service::RelayCheck], relays: &[String]) -> Vec<String> {
    let named = |list: Vec<&str>| list.iter().map(|r| format!("<b>{}</b>", kit::escape(r))).collect::<Vec<_>>().join(", ");
    let mut out = Vec::new();
    let throttled: Vec<&str> = checks.iter().filter(|c| c.rate_limited).map(|c| c.relay.as_str()).collect();
    if !throttled.is_empty() {
        out.push(t::community_settings_caution_throttled(named(throttled)).into());
    }
    // i18n-exempt: core's network names
    for (net, tld) in [("Tor", ".onion"), ("I2P", ".i2p")] {
        let only: Vec<&str> = checks.iter().filter(|c| c.only_on == Some(net)).map(|c| c.relay.as_str()).collect();
        if only.is_empty() {
            continue;
        }
        let host = |r: &str| url::Url::parse(r).ok().and_then(|u| u.host_str().map(str::to_ascii_lowercase)).unwrap_or_default();
        let no_other_way_in = relays.iter().all(|r| host(r).ends_with(tld));
        let n = only.len();
        let said = match (tld, no_other_way_in) {
            (".onion", false) => t::community_settings_caution_tor(n, named(only)),
            (".onion", true) => t::community_settings_caution_tor_last(n, named(only)),
            (_, false) => t::community_settings_caution_i2p(n, named(only)),
            (_, true) => t::community_settings_caution_i2p_last(n, named(only)),
        };
        out.push(said.into());
    }
    out
}

/// The settings search: the nav's compact field, or a phone's full-width one.
fn settings_search_look(slim: bool) -> crate::composer::Look {
    crate::composer::Look {
        size: px(if slim { 17. } else { 14. }),
        line_height: px(if slim { 22. } else { 17. }),
        weight: FontWeight::NORMAL,
        placeholder: c(if slim { 0x6f6f6f } else { 0xb2b2b2 }),
        ..kit::field_look()
    }
}

/// Device keys holding folded channel categories and roster sections, as `<community>:<id>`.
const CHANNEL_FOLDS: &str = "ws_channel_sections_closed";
const MEMBER_FOLDS: &str = "ws_member_sections_closed";

/// A roster section's key here (`sec-…`) and the id the desktop stores it under.
fn member_fold_id(key: &str) -> Option<&str> {
    key.strip_prefix("sec-role:").or_else(|| key.strip_prefix("sec-"))
}

fn folds(store: &str) -> HashSet<String> {
    backend::device::get(store).and_then(|v| serde_json::from_str(&v).ok()).unwrap_or_default()
}

/// The sections folded in `community` last time, kept across restarts.
fn folded_sections(community: &str) -> HashSet<String> {
    let prefix = format!("{community}:");
    let mut out: HashSet<String> =
        folds(CHANNEL_FOLDS).into_iter().filter_map(|k| k.strip_prefix(&prefix).map(str::to_string)).collect();
    for id in folds(MEMBER_FOLDS).into_iter().filter_map(|k| k.strip_prefix(&prefix).map(str::to_string)) {
        out.insert(match id.as_str() {
            "admin" | "members" => format!("sec-{id}"),
            _ => format!("sec-role:{id}"),
        });
    }
    out
}

/// `ws_last_channel:<npub>`: the channel each community reopens to.
fn last_channels(me: &str) -> HashMap<String, String> {
    backend::device::get(&format!("ws_last_channel:{me}")).and_then(|v| serde_json::from_str(&v).ok()).unwrap_or_default()
}

fn remember_channel(me: &str, community: &str, channel: &str, communities: &[crate::data::Community]) {
    let mut last = last_channels(me);
    if last.get(community).map(String::as_str) == Some(channel) {
        return;
    }
    last.insert(community.to_string(), channel.to_string());
    last.retain(|id, _| communities.iter().any(|c| &c.community_id == id));
    if let Ok(v) = serde_json::to_string(&last) {
        backend::device::set(&format!("ws_last_channel:{me}"), v);
    }
}

fn remember_fold(community: &str, key: &str, closing: bool) {
    let (store, id) = match member_fold_id(key) {
        Some(id) => (MEMBER_FOLDS, id),
        None => (CHANNEL_FOLDS, key),
    };
    let mut set = folds(store);
    let entry = format!("{community}:{id}");
    if closing {
        set.insert(entry);
    } else {
        set.remove(&entry);
    }
    let mut list: Vec<_> = set.into_iter().collect();
    list.sort();
    backend::device::set(store, &serde_json::to_string(&list).unwrap_or_default());
}

#[cfg(feature = "devctl")]
impl VectorApp {
    pub(crate) fn dev_caches(&self) -> serde_json::Value {
        self.media.borrow().dev_caches()
    }

    pub(crate) fn dev_state(&self) -> serde_json::Value {
        let store = self.store.borrow();
        let screen = match &self.screen {
            Screen::Booting(_) => "booting",
            Screen::Login(_) => "login",
            Screen::Main => "main",
        };
        let communities: Vec<_> = store
            .communities
            .iter()
            .map(|c| {
                serde_json::json!({
                    "id": c.community_id,
                    "name": c.name,
                    "channels": c.channels.iter().map(|ch| serde_json::json!({
                        "id": ch.channel_id, "name": ch.name, "voice": ch.is_voice(), "category": ch.category_id,
                    })).collect::<Vec<_>>(),
                    "categories": c.categories.iter().map(|k| serde_json::json!({ "id": k.category_id, "name": k.name })).collect::<Vec<_>>(),
                    "owner": c.is_owner,
                })
            })
            .collect();
        let top = self.timeline.logical_scroll_top();
        serde_json::json!({
            "screen": screen,
            "open": self.open.as_ref().map(|s| s.to_string()),
            "community": self.community.as_ref().map(|v| serde_json::json!({
                "id": v.id, "members": v.members.len(), "panel": v.panel,
            })),
            "timeline_items": self.timeline.item_count(),
            "scroll": [top.item_ix, f32::from(top.offset_in_item)],
            "following": self.timeline.is_following_tail(),
            "hovered": self.hovered.is_some(),
            "read_anchor": format!("{:?}", self.read_anchor),
            "unread_jump": self.unread_jump.as_ref().map(|j| serde_json::json!({ "anchor": j.anchor, "count": j.count, "status": j.status, "paused": j.paused })),
            "history_done": self.open.as_ref().is_some_and(|o| self.history_done.contains(o.as_ref())),
            "loaded": self.open.as_ref().and_then(|o| store.chat(o)).map(|c| c.messages.len()),
            "held_messages": store.chats.iter().map(|c| c.messages.len()).sum::<usize>(),
            "unread_from": self.open.as_ref().and_then(|o| store.chat(o)).map(|c| c.unread_from.clone()),
            "communities": communities,
        })
    }

    pub(crate) fn dev_open_community(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.open_community(id, window, cx);
    }

    pub(crate) fn dev_open_channel(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.open_channel(id, window, cx);
    }

    pub(crate) fn dev_open_file(&mut self, path: std::path::PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.open_paths_preview(vec![path], window, cx);
    }

    pub(crate) fn dev_open_chat(&mut self, id: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        self.open_chat(id, window, cx);
    }

    /// Mark as Unread from a message that needn't be loaded: the chat reopens with its unread run.
    pub(crate) fn dev_mark_unread(&mut self, chat: String, id: String, cx: &mut Context<Self>) {
        if let Some(c) = self.store.borrow_mut().chat_mut(&chat) {
            c.unread_from = id.clone();
        }
        let rx = backend::run(backend::chatlist::mark_unread_from(chat, id));
        cx.spawn(async move |this, cx| {
            let _ = rx.await;
            this.update(cx, |this, cx| this.refresh_unread(cx)).ok();
        })
        .detach();
    }

    /// The sidebar's drops, as a drag would land them: `before`, `after` or `into` a target.
    pub(crate) fn dev_drop(&mut self, what: &str, moved: &str, how: &str, target: &str, cx: &mut Context<Self>) {
        use crate::community::DropAt;
        let (moved, target) = (moved.to_string(), target.to_string());
        match (what, how) {
            ("channel", "before") => self.drop_channel(moved, DropAt::Before(target), cx),
            ("channel", "after") => self.drop_channel(moved, DropAt::After(target), cx),
            ("channel", "into") => self.drop_channel(moved, DropAt::Into(target), cx),
            ("category", "before") => self.drop_category(moved, target, true, cx),
            ("category", "after") => self.drop_category(moved, target, false, cx),
            _ => {}
        }
    }

    pub(crate) fn dev_timeline(&self) -> &ListState {
        &self.timeline
    }

    pub(crate) fn dev_net(&mut self, v: Option<serde_json::Value>, cx: &mut Context<Self>) {
        self.net_view = v;
        cx.notify();
    }

    /// A backend event, as if the core had sent it.
    pub(crate) fn dev_emit(&mut self, name: &str, payload: Value, window: &mut Window, cx: &mut Context<Self>) {
        self.on_event(UiEvent::Core(name.to_string(), payload), window, cx);
    }

    pub(crate) fn dev_typing(&mut self, chat: &str, who: &str, cx: &mut Context<Self>) {
        self.set_typing(chat, vec![who.to_string()], cx);
    }

    pub(crate) fn dev_pin(&mut self, digits: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Screen::Login(view) = &self.screen {
            let digits = digits.to_string();
            view.update(cx, |v, cx| v.dev_pin(&digits, window, cx));
        }
    }
}

/// Asked before calls, voice and multiplayer Mini Apps connect directly, off Clearnet.
pub(crate) fn realtime_popup() -> kit::Popup {
    let mut p = kit::Popup::notice(match backend::calls::off_clearnet_label().flatten() {
        Some(network) => t::outside_connect_title(&network),
        None => t::outside_connect_title_unknown(),
    });
    p.icon = None;
    p.text = Some(t::outside_connect_text());
    p.confirm = t::outside_connect();
    p.cancel = Some(t::dialog_cancel());
    p
}
