//! The client: `run` opens it, from `main.rs` on the desktop and `gpui_android_main` on Android.

#[macro_use]
extern crate vector_core;

/// `std`'s panics once stderr is a broken pipe, and knows no ration. Above the modules, which
/// see it in place of `std`'s.
#[cfg(not(test))]
macro_rules! eprintln {
    ($($arg:tt)*) => {
        ::vector_core::logging::stderr_line(format_args!($($arg)*))
    };
}

mod album;
mod appearance;
#[cfg(target_os = "android")]
mod android;
mod applog;
mod assets;
mod handheld;
mod inputs;
#[cfg(any(target_os = "android", all(test, unix)))]
mod tlskeys;
use vector_media::calls;
use vector_media::{audio_devices, mic_access};
mod attachments;
mod bakes;
mod banner;
mod clock;
mod fitcache;
mod float;
mod harden;
mod audio;
mod audit;
mod autolock;
mod autostart;
mod flatpak;
mod jxl;
mod jxldec;
mod lazy;
mod backend;
#[cfg(test)]
mod voice_opus_tests;
mod badge;
mod pick;
mod botform;
mod botui;
mod badgecard;
mod tray;
mod call;
mod carousel;
mod chaneditor;
#[cfg(all(feature = "video", not(target_family = "wasm")))]
mod clipcut;
#[cfg(all(feature = "video", not(target_family = "wasm")))]
mod clipedit;
#[cfg(not(all(feature = "video", not(target_family = "wasm"))))]
#[path = "clipedit_off.rs"]
mod clipedit;
mod commsettings;
mod coretext;
mod community;
mod rail;
mod thumbhash;
mod voice;
mod miniprofile;
mod pings;
mod presence;
mod listening;
mod steam;
mod pininput;
mod pins;
mod forum;
mod search;
mod pickers;
mod picked;
mod picks;
mod edithistory;
mod textdiff;
mod thread;
#[cfg(target_family = "wasm")]
mod webclock;
#[cfg(test)]
mod atlas_border;
#[cfg(test)]
mod scene_cull;
#[cfg(test)]
mod textfuzz;
#[cfg(test)]
mod remotefuzz;
#[cfg(test)]
mod tree_audit;
mod payaddr;
mod reactpop;
mod quitguard;
mod rekey;
mod route;
mod share;
mod tilt;
mod relayinfo;
mod golinks;
mod scrollbar;
mod serverinfo;
mod secretguard;
mod cmdform;
mod commands;
mod composer;
mod createchannel;
mod pollcompose;
mod createcommunity;
#[allow(dead_code, clippy::all)]
mod crop;
mod quant;
mod cropper;
mod emojifit;
mod packimport;
mod data;
mod dates;
mod rangepick;
mod decorate;
mod chrome;
mod deeplink;
mod embeds;
mod emoji;
mod emojipop;
#[cfg(not(target_family = "wasm"))]
mod fileclip;
#[cfg(target_family = "wasm")]
#[allow(unused, clippy::all)]
mod fileclip {
    include!(concat!(env!("OUT_DIR"), "/webstub/fileclip.rs"));
}
mod fieldtext;
mod filepreview;
mod staged;
mod hidetags;
mod highlight;
#[cfg(test)]
mod i18n_audit;
mod inline;
mod spring;
mod invite;
mod kit;
mod motion;
mod scale;
mod keybinds;
mod keysheet;
mod livetext;
mod linkcard;
#[cfg(target_os = "macos")]
mod licences;
mod listbar;
mod login;
mod logoutguard;
mod markdown;
mod maths;
mod marks;
mod fontcheck;
mod lang;
mod langnames;
mod langsetup;
mod lyrics;
mod decodegate;
mod media;
mod spell;
mod profilewatch;
mod pull;
mod untrack;
mod memprobe;
mod model3d;
mod nearview;
mod topic;
mod tradeoffs;
mod trim;
mod handoff;
#[cfg(target_os = "linux")]
mod vkselect;
mod callvideo;
mod callpics;
mod doing;
mod downgrade;
mod screenpick;
#[cfg(not(target_family = "wasm"))]
mod miniapp;
#[cfg(target_family = "wasm")]
#[path = "miniapp/web.rs"]
mod miniapp;
mod mentions;
#[allow(dead_code, clippy::all)]
#[cfg(target_os = "macos")]
mod menus;
mod message;
mod moderation;
mod netdialog;
mod nochannels;
mod netglyph;
mod netinfo;
mod routes;
mod routing;
mod newchat;
mod hub;
mod overlay;
mod pad;
mod keyboard;
mod webhistory;
#[cfg(target_family = "wasm")]
mod webpassword;
mod capture;
mod nexus;
mod packdetails;
mod packs;
mod paste_md;
mod pic;
mod picker;
mod gifstar;
mod policies;
mod mediawin;
mod popout;
mod soundcloud;
mod preview;
mod profile;
mod programs;
mod qr;
mod qrdecode;
mod qrlock;
mod qrread;
mod recorder;
mod roles;
mod security;
mod settings;
#[allow(dead_code, unused_imports, unsafe_op_in_unsafe_fn, clippy::all)]
mod shared;
mod scan;
mod shortcodes;
#[allow(dead_code, unused_imports, unsafe_op_in_unsafe_fn, clippy::all)]
mod simd;
mod startmenu;
mod switcher;
mod textcolor;
mod t;
mod texttime;
mod theme;
mod timeline;
mod captions;
mod captionview;
mod transcript;
mod translation;
mod wallpaper;
#[cfg(not(target_family = "wasm"))]
mod winstate;
#[cfg(target_family = "wasm")]
#[allow(unused, clippy::all)]
mod winstate {
    include!(concat!(env!("OUT_DIR"), "/webstub/winstate.rs"));
}
mod transfer;
mod ui;
mod uploaderr;
#[allow(dead_code)]
mod util;
mod viewer;
mod viktor;
#[cfg(feature = "devctl")]
mod devctl;
mod pane;
mod nativemenu;
mod select;
mod touchsel;
mod sprite;
mod streamquality;
mod stretch;
mod uprate;
mod video;
mod av1;
mod avis;
mod formats;
#[cfg(feature = "alloc-owners")]
mod bigalloc;
#[cfg(feature = "bench")]
pub mod bench;
mod heif;
#[cfg(not(target_family = "wasm"))]
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
mod headers;
mod veil;
#[cfg(target_os = "macos")]
mod vt;
mod yuv;

use std::path::PathBuf;

use gpui::{App, Bounds, WindowBounds, WindowDecorations, WindowOptions, prelude::*, px, size};

#[cfg(target_os = "macos")]
gpui::actions!(vector, [QuitApp]);

/// `vector-app [--data-dir <dir>] [--fixtures [<file>]] [--open <npub>] [--size <w>x<h>]`
///
/// A live account by default; `--fixtures` renders the parity fixtures offline instead.
struct Args {
    fixtures: Option<PathBuf>,
    data_dir: Option<PathBuf>,
    open: Option<String>,
    size: (f32, f32),
    sized: bool,
}

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/reference/fixtures.json");

fn args() -> Args {
    let mut a = Args {
        fixtures: None,
        data_dir: None,
        open: None,
        size: (1200., 760.),
        sized: false,
    };
    let mut it = std::env::args().skip(1).peekable();
    while let Some(flag) = it.next() {
        match flag.as_str() {
            "--fixtures" => {
                let file = it.next_if(|v| !v.starts_with("--")).map(PathBuf::from);
                a.fixtures = Some(file.unwrap_or_else(|| PathBuf::from(FIXTURES)));
            }
            "--data-dir" => a.data_dir = it.next().map(PathBuf::from),
            "--open" => a.open = it.next(),
            "--size" => {
                a.sized = true;
                if let Some((w, h)) = it
                    .next()
                    .and_then(|s| s.split_once('x').map(|(w, h)| (w.parse(), h.parse())))
                    && let (Ok(w), Ok(h)) = (w, h)
                {
                    a.size = (w, h);
                }
            }
            _ => {}
        }
    }
    #[cfg(all(target_os = "android", feature = "test-build"))]
    if a.fixtures.is_none() {
        a.fixtures = android::fixtures();
    }
    a
}

#[cfg(feature = "dhat-heap")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

#[cfg(feature = "dhat-heap")]
pub static DHAT: std::sync::Mutex<Option<dhat::Profiler>> = std::sync::Mutex::new(None);

/// At quit: free everything held on ggml (Whisper, Hy) before exit's static destructors, whose
/// Metal teardown aborts while any buffer lives. One that won't let go in time ends the process.
#[cfg(hy)]
fn release_ggml_for_exit() {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let tr = backend::translate::translator();
    if let Some(tr) = tr {
        tr.stop_hy();
    }
    vector_media::whisper::release_for_exit();
    if tr.is_some_and(|tr| !tr.hy_freed_by(deadline)) {
        vector_core::logging::flush_stderr();
        // SAFETY: ends the process, as the quit under way was about to.
        unsafe { libc::_exit(0) }
    }
}

/// Inter's four weights, for the setup window.
#[cfg(windows)]
pub fn setup_fonts() -> Vec<std::borrow::Cow<'static, [u8]>> {
    assets::inter()
}

#[cfg(target_os = "linux")]
pub use backend::install::{install_as_root, INSTALL_FLAG};

#[cfg(not(target_family = "wasm"))]
pub fn run() {
    harden::apply();
    #[cfg(feature = "alloc-owners")]
    bigalloc::start();
    trim::cap_arenas();
    // Tiled photo decodes keep every pool thread busy at once: a core left free keeps frames on time.
    #[cfg(windows)]
    if std::env::var_os("RAYON_NUM_THREADS").is_none() {
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
        // Fails only if the pool already runs, which keeps its own size.
        let _ = rayon::ThreadPoolBuilder::new().num_threads((cores - 1).max(1)).build_global();
    }
    // Frames paced by CVDisplayLink and the layer's three surfaces, as smooth on glass as
    // CAMetalDisplayLink's five and 30 MB less at 1200×800; `VECTOR_FRAME_PACING=link` keeps the latter.
    #[cfg(target_os = "macos")]
    gpui_apple::display_link::MetalFrameSource::set_preferred(std::env::var("VECTOR_FRAME_PACING").as_deref() == Ok("link"));
    #[cfg(feature = "dhat-heap")]
    {
        // An app launched by Finder runs in `/`, where the report cannot land.
        let mut b = dhat::Profiler::builder().trim_backtraces(Some(12));
        if let Some(path) = std::env::var_os("VECTOR_DHAT_FILE") {
            b = b.file_name(path);
        }
        *DHAT.lock().unwrap_or_else(|e| e.into_inner()) = Some(b.build());
    }
    #[cfg(target_os = "linux")]
    vkselect::narrow();
    #[cfg(any(target_os = "linux", target_os = "android"))]
    gpui_wgpu::read_shaders_ahead();
    // The surface comes a while after the process: the GPU is ready for it by then.
    #[cfg(target_os = "android")]
    gpui_wgpu::prepare_android_gpu();
    let args = args();
    // A fixture run without its own data dir keeps out of the real account's log.
    applog::init(args.data_dir.clone().or_else(|| args.fixtures.is_none().then(backend::default_data_dir)));
    vector_core::log_net_info!(
        "[Boot] Vector {} ({}) on {}", // i18n-exempt: log line
        env!("CARGO_PKG_VERSION"),
        env!("VECTOR_COMMIT"),
        std::env::consts::OS
    );
    #[cfg(not(target_family = "wasm"))]
    {
        backend::keystore::register();
        backend::keystore::warm();
    }
    handoff::apply_at_launch();
    crate::jxldec::register();
    fitcache::install();
    #[cfg(feature = "devctl")]
    if let Some(dir) = &args.data_dir {
        capture::APART.set(dir.join("captures")).ok();
    }
    let fixtures = args.fixtures.as_ref().map(|f| {
        let mut store = data::Store::from_fixtures(f).unwrap_or_else(|e| {
            eprintln!("fixtures {}: {e}", f.display());
            std::process::exit(2)
        });
        presence::demo(&mut store);
        let open = args.open.clone().or_else(|| {
            std::env::var("VECTOR_OPEN_FIRST")
                .ok()
                .and(store.chats.first().map(|c| c.id.clone()))
        });
        (store, open)
    });
    let (links_tx, mut links) = futures::channel::mpsc::unbounded::<String>();
    for url in deeplink::from_args() {
        links_tx.unbounded_send(url).ok();
    }
    let data_dir = args
        .data_dir
        .clone()
        .unwrap_or_else(backend::default_data_dir);
    // A devctl build listens in fixture mode too, so its window can be driven.
    let listens = fixtures.is_none() || cfg!(feature = "devctl");
    if listens && !deeplink::claim(&data_dir, &deeplink::from_args(), links_tx.clone()) {
        return;
    }
    if fixtures.is_none() {
        backend::autoupdate::init(&data_dir);
        // A link this launch was given would be lost across a restart, so it waits for the quit.
        if args.data_dir.is_none() && deeplink::from_args().is_empty() && backend::autoupdate::apply_at_launch() {
            return;
        }
    }
    #[cfg(windows)]
    gpui_windows::prepare_gpu();
    if fixtures.is_none() {
        fileclip::purge();
    }
    let packs = fixtures.is_none().then(|| lang::packs_dir(&data_dir));
    let translation = fixtures.is_none().then(|| data_dir.join("translation"));
    let vision_dir = data_dir.clone();
    let events = fixtures.is_none().then(|| backend::start(data_dir));
    lang::init(packs);
    backend::translate::init(translation);
    // A devctl fixture window pointed at a local model server sets Vector Vision up too.
    let vision_fixture = cfg!(feature = "devctl") && std::env::var_os("VECTOR_VISION_BASE").is_some();
    backend::vision::init((fixtures.is_none() || vision_fixture).then(|| vision_dir));
    log::info!("core started");

    let os_links = links_tx.clone();
    let app = gpui_platform::application().with_assets(assets::Assets);
    // The Dock icon, or launching the app again, while the window waits in the tray.
    app.on_reopen(tray::reopen);
    app.on_quit_held(|_| drop(quitguard::holds()));
    app.on_open_urls(move |urls| {
        for url in urls {
            os_links.unbounded_send(url).ok();
        }
    });
    app.run(move |cx: &mut App| {
        vector_core::db::never_wait_on_this_thread();
        cx.text_system()
            .add_fonts(assets::fonts())
            .expect("bundled fonts");
        composer::bind_keys(cx);
        miniapp::attach(cx);
        log::info!("launched: opening the window");
        let min = size(px(385.), px(575.));
        let remember = fixtures.is_none() && !args.sized && !steam::game_mode();
        let (window_bounds, display_id) = if steam::game_mode() && !args.sized {
            (WindowBounds::Fullscreen(Bounds::centered(None, size(px(args.size.0), px(args.size.1)), cx)), None)
        } else if remember {
            winstate::restore(size(px(args.size.0), px(args.size.1)), min, cx)
        } else {
            (WindowBounds::Windowed(Bounds::centered(None, size(px(args.size.0), px(args.size.1)), cx)), None)
        };
        // A test copy that leaves the screen, and the menu bar, to whoever is using them.
        let behind = cfg!(feature = "devctl") && std::env::var_os("VECTOR_BEHIND").is_some(); // i18n-exempt: an environment name
        let window = cx
            .open_window(
                WindowOptions {
                    focus: !behind,
                    window_bounds: Some(window_bounds),
                    display_id,
                    titlebar: chrome::titlebar(),
                    window_decorations: Some(WindowDecorations::Client),
                    window_min_size: Some(min),
                    app_id: Some("io.vectorapp".into()),
                    // A bench window behind others is inactive: paced as the focused one it stands for.
                    #[cfg(feature = "devctl")]
                    inactive_frame_interval: std::env::var_os("VECTOR_BENCH_ACTIVE").is_none().then_some(std::time::Duration::from_micros(33_333)),
                    ..Default::default()
                },
                |window, cx| {
                    window.set_window_title("Vector"); // i18n-exempt: the app's name
                    chrome::hide_native_controls(window);
                    window.on_window_should_close(cx, tray::should_close);
                    cx.new(|cx| match (fixtures, events) {
                        (Some((store, open)), _) => {
                            ui::VectorApp::fixtures(store, open, window, cx)
                        }
                        (None, Some(events)) => ui::VectorApp::live(events, window, cx),
                        (None, None) => unreachable!(),
                    })
                },
            )
            .expect("main window");
        log::info!("window open");
        if !behind {
            cx.activate(true);
            tray::start(window, cx);
        }
        window.update(cx, |app, window, cx| app.start_pad(window, cx)).ok();
        // The menu bar's Quit, which quits even with the tray holding the window.
        #[cfg(target_os = "macos")]
        {
            menus::install(window, cx);
            cx.on_action(move |_: &QuitApp, cx| {
                if quitguard::holds() {
                    return;
                }
                window.update(cx, |_, window, cx| winstate::save(window, cx)).ok();
                cx.quit();
            });
        }
        // Closing the main window ends the app: nothing else can bring it back.
        let main = window.window_id();
        cx.on_window_closed(move |cx, id| {
            if id == main {
                cx.quit();
            }
        })
        .detach();
        // Most of Tauri's hovers carry `transition: background-color .15s` and its kin.
        motion::init(cx);
        scale::init(cx);
        cx.on_app_quit(|_| {
            // Here and not in the future below, which is given only a moment.
            backend::autoupdate::apply_at_quit();
            #[cfg(hy)]
            release_ggml_for_exit();
            // Others in a voice call see us leave now, not when our presence ages out.
            let left = backend::run(backend::voice::leave());
            // Contacts see this device go offline now, not when its slot lapses.
            let offline = backend::run(vector_core::presence::shutdown());
            async move {
                let _ = left.await;
                let _ = offline.await;
                #[cfg(not(target_family = "wasm"))]
                vector_core::logging::flush_stderr();
            }
        })
        .detach();
        if remember {
            winstate::enable();
            window
                .update(cx, |_, window, cx| {
                    let generation = std::rc::Rc::new(std::cell::Cell::new(0u64));
                    cx.observe_window_bounds(window, move |_, window, cx| {
                        let now = generation.get() + 1;
                        generation.set(now);
                        let generation = generation.clone();
                        cx.spawn_in(window, async move |_, cx| {
                            cx.background_executor().timer(std::time::Duration::from_millis(400)).await;
                            if generation.get() == now {
                                cx.update(|window, cx| winstate::save(window, cx)).ok();
                            }
                        })
                        .detach();
                    })
                    .detach();
                })
                .ok();
        }
        let _keep = links_tx;
        cx.spawn(async move |cx| {
            use futures::StreamExt;
            while let Some(url) = links.next().await {
                // Refused while the app is mid-update (a web view being made runs a nested loop);
                // closing the main window quits, so a refusal never means it is gone.
                let mut refused = 0;
                while window
                    .update(cx, |app, window, cx| {
                        if url.is_empty() {
                            tray::show(window, cx);
                        } else {
                            app.deep_link(&url, window, cx);
                        }
                    })
                    .is_err()
                {
                    refused += 1;
                    cx.background_executor().timer(kit::retry_after(refused)).await;
                }
            }
        })
        .detach();
    });
}

/// Vector Web's entry: the client on the fixture store `json`, in the page's one window.
#[cfg(target_family = "wasm")]
pub fn run_web(json: &'static [u8]) {
    applog::init_web();
    // A self-hosted copy's build is read from its copied logs.
    vector_core::log_net_info!("[Boot] Vector {} ({}) on web", env!("CARGO_PKG_VERSION"), env!("VECTOR_COMMIT")); // i18n-exempt: log line
    gpui_platform::web_init();
    lang::init(None);
    nativemenu::answer_for_selection();
    let query = web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default();
    if query.contains("fixtures") || query.contains("probe") {
        let store = data::Store::from_fixture_json(json, std::path::Path::new("fixtures")).expect("fixtures");
        let open = store.chats.first().map(|c| c.id.clone());
        launch_web(&query, move |window, cx| ui::VectorApp::fixtures(store, open, window, cx));
        return;
    }
    // spawn-detached: process-lifetime boot; the window opens onto a ready core.
    wasm_bindgen_futures::spawn_local(async move {
        let events = match backend::start_web(backend::default_data_dir()).await {
            Ok(events) => events,
            Err(e) => {
                log::error!("Vector Web failed to start: {e}");
                return;
            }
        };
        lang::init_web(&backend::default_data_dir()).await;
        backend::translate::init(None);
        backend::vision::init(Some(backend::default_data_dir()));
        launch_web(&query, move |window, cx| ui::VectorApp::live(events, window, cx));
    });
}

/// The page's one window, drawn with the GPU backend `?gpu=webgl|webgpu` pins (else WebGPU,
/// falling back to WebGL2).
#[cfg(target_family = "wasm")]
fn launch_web(query: &str, build: impl FnOnce(&mut gpui::Window, &mut gpui::Context<ui::VectorApp>) -> ui::VectorApp + 'static) {
    let backend = if query.contains("gpu=webgl") {
        gpui_web::WebBackendPreference::WebGl
    } else if query.contains("gpu=webgpu") {
        gpui_web::WebBackendPreference::WebGpu
    } else {
        gpui_web::WebBackendPreference::Auto
    };
    let probe = query.contains("probe");
    crate::jxldec::register();
    gpui_platform::application_with_web_backend(backend).with_assets(assets::Assets).run(move |cx: &mut App| {
        cx.text_system().add_fonts(assets::fonts()).expect("bundled fonts");
        composer::bind_keys(cx);
        gpui_web::set_a11y_enable_label(&t::a11y_web_enable());
        motion::init(cx);
        scale::init(cx);
        let bounds = WindowBounds::Windowed(Bounds::centered(None, size(px(1200.), px(800.)), cx));
        let options = WindowOptions { window_bounds: Some(bounds), app_id: Some("io.vectorapp.web".into()), ..Default::default() };
        if probe {
            cx.open_window(options, |_, cx| cx.new(|_| GpuProbe)).expect("main window");
            return;
        }
        // The place in the address bar, read before the window's first frame rewrites it.
        let (tx, mut links) = futures::channel::mpsc::unbounded::<String>();
        for url in deeplink::from_args() {
            tx.unbounded_send(url).ok();
        }
        let window = cx
            .open_window(options, |window, cx| {
                window.set_window_title("Vector"); // i18n-exempt: the app's name
                cx.new(|cx| build(window, cx))
            })
            .expect("main window");
        // And Back, Forward, and whenever one is typed or followed.
        let (landed_tx, mut landings) = futures::channel::mpsc::unbounded();
        webhistory::listen(move |landed| {
            landed_tx.unbounded_send(landed).ok();
        });
        cx.spawn(async move |cx| {
            use futures::StreamExt;
            while let Some(landed) = landings.next().await {
                // The window and not its root view: Back's layers update the app themselves.
                let Ok(app) = window.update(cx, |_, _, cx| cx.entity().downgrade()) else { break };
                if cx.update_window(*window, |_, window, cx| ui::web_landed(app, landed, window, cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        cx.spawn(async move |cx| {
            use futures::StreamExt;
            while let Some(url) = links.next().await {
                if window.update(cx, |app, window, cx| app.deep_link(&url, window, cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
    });
}

/// `?probe`: one rectangle and a line of text, to tell the browser's GPU apart from the client.
#[cfg(target_family = "wasm")]
struct GpuProbe;

#[cfg(target_family = "wasm")]
impl gpui::Render for GpuProbe {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        use gpui::{ParentElement, Styled};
        gpui::div().size_full().bg(gpui::rgb(0x161616)).text_color(gpui::rgb(0xffffff)).child("probe")
    }
}

/// Android's entry, which the activity starts on GPUI's own thread (vendor/gpui_android).
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn gpui_android_main() {
    // Unset, the temporary folder is one apps can't write to.
    if let Some(cache) = android::cache_dir() {
        // SAFETY: before the client starts a thread of its own.
        unsafe { std::env::set_var("TMPDIR", cache) };
        // Copies of what the picker chose: nothing reads them after the run that picked them.
        let _ = std::fs::remove_dir_all(cache.join("picked"));
        // Test builds time the GPU once per build: the log then says where frame time goes.
        #[cfg(feature = "test-build")]
        {
            let marker = cache.join(format!("gpu-self-test-{}", option_env!("GITHUB_SHA").unwrap_or("local")));
            if !marker.exists() && std::fs::write(&marker, b"").is_ok() {
                // SAFETY: as above.
                unsafe { std::env::set_var("VECTOR_GPU_SELF_TEST", "1") };
            }
        }
    }
    // An Amber account signs through the signer app from its first event.
    android::external_signer::register();
    run();
}
