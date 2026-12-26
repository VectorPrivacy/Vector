//! The installer's window: the design agreed in the mock, drawn by the client's own GPUI.

mod kit;
mod screens;

use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    App, AppContext, AssetSource, Bounds, Context, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, TitlebarOptions, Window, WindowBounds, WindowControlArea, WindowDecorations, WindowOptions, canvas, div, fill, point, prelude::*, px,
    size,
};

use crate::engine::{self, Event, Failure, Job, Step};
use crate::payload::{self, Manifest};
use crate::plan::{self, Existing, Offer};
use crate::strings::{self, Strings};
use crate::sys::{self, Survey};
use kit::*;

/// Mirrors the layout and the arrows for a right-to-left language.
fn set_direction(lang: usize) {
    gpui::set_layout_rtl(strings::is_rtl(strings::ALL[lang].0));
    gpui::set_mirrored_icons(&["chevron-left.svg", "chevron-right.svg"]);
}

pub const W: f32 = 720.;
pub const H: f32 = 480.;

struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        macro_rules! files {
            ($($name:literal),* $(,)?) => {
                match path {
                    $($name => Some(include_bytes!(concat!("../../assets/", $name)).as_slice()),)*
                    _ => None,
                }
            };
        }
        let bytes = files!(
            "arrow-up.svg", "bin.svg", "call.svg", "check.svg", "chevron-left.svg", "chevron-right.svg", "chrome-close.svg", "chrome-min.svg",
            "folder.svg", "gamepad.svg", "globe.svg", "layers.svg", "lock.svg", "logo-mark.svg", "logo-mark-md.svg", "logo-mark-sm.svg", "palette.svg", "phone-off.svg", "refresh.svg",
            "shield-check.svg", "spin-arc.svg", "spin-ring.svg", "trash.svg", "user.svg", "users-multi.svg", "vector-check.svg", "warning.svg",
            "wrench.svg",
        );
        Ok(bytes.map(Cow::Borrowed))
    }

    fn list(&self, _: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

#[cfg(feature = "own-fonts")]
fn fonts() -> Vec<Cow<'static, [u8]>> {
    vec![
        Cow::Borrowed(include_bytes!("../../assets/Inter-Regular.otf").as_slice()),
        Cow::Borrowed(include_bytes!("../../assets/Inter-Medium.otf").as_slice()),
        Cow::Borrowed(include_bytes!("../../assets/Inter-SemiBold.otf").as_slice()),
        Cow::Borrowed(include_bytes!("../../assets/Inter-Bold.otf").as_slice()),
    ]
}

#[cfg(not(feature = "own-fonts"))]
fn fonts() -> Vec<Cow<'static, [u8]>> {
    Vec::new()
}

/// What the window starts on.
pub struct Start {
    /// Inter's four weights, when the program running setup already carries them.
    pub fonts: Option<Vec<Cow<'static, [u8]>>>,
    pub survey: Survey,
    /// Install into this folder instead of the usual one (`/D=`).
    pub dir: Option<PathBuf>,
    /// Apps & Features' Modify, or the uninstaller opened without it: lead with what is installed.
    pub modify: bool,
    /// Start Vector when done, whatever the toggle says (`/R`).
    pub relaunch: bool,
    /// Runs as the app quits.
    pub on_quit: Option<fn()>,
}

pub fn run(mut start: Start) {
    let on_quit = start.on_quit;
    let fonts = start.fonts.take().unwrap_or_else(fonts);
    gpui_platform::application().with_assets(Assets).run(move |cx: &mut App| {
        cx.text_system().add_fonts(fonts).expect("bundled fonts");
        let bounds = Bounds::centered(None, size(px(W), px(H)), cx);
        let opened = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions { title: Some("Vector Setup".into()), appears_transparent: true, traffic_light_position: None }),
                window_decorations: Some(WindowDecorations::Client),
                is_resizable: false,
                is_minimizable: true,
                app_id: Some("io.vectorapp.setup".into()),
                ..Default::default()
            },
            |window, cx| {
                window.set_window_title("Vector Setup"); // the product's name, in every language
                let view = cx.new(|cx| Setup::new(start, window, cx));
                window.on_window_should_close(cx, {
                    let view = view.clone();
                    // Quit here too: closing the last window doesn't always end the app on Windows.
                    move |_, cx| {
                        if view.read(cx).busy() {
                            return false;
                        }
                        cx.quit();
                        true
                    }
                });
                view
            },
        );
        if opened.is_err() {
            cx.quit();
            return;
        }
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        if let Some(f) = on_quit {
            cx.on_app_quit(move |_| {
                f();
                async {}
            })
            .detach();
        }
        cx.activate(true);
    });
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Install,
    Update,
    Repair,
    Uninstall,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Screen {
    Welcome,
    Existing,
    Repair,
    Uninstall,
    /// Vector is open; the job waits for a yes.
    Running(Kind),
    Working,
    Done,
    Failed(Failure),
}

pub struct Work {
    kind: Kind,
    steps: Vec<Step>,
    at: usize,
    copied: (u64, u64),
    finished: bool,
}

pub struct Setup {
    survey: Arc<Survey>,
    manifest: Option<Manifest>,
    existing: Option<Existing>,
    offer: Offer,
    lang: usize,
    lang_open: bool,
    screen: Screen,
    /// The screen to go back to from Repair and Uninstall.
    home: Screen,
    custom: bool,
    dir: PathBuf,
    desktop: Tween,
    startup: Tween,
    launch: Tween,
    clear_images: Tween,
    wipe: bool,
    data_size: Option<u64>,
    relaunch: bool,
    work: Option<Work>,
    last_job: Option<Job>,
    progress: Tween,
    tip: usize,
    tip_x: Tween,
    tip_h: Tween,
    tip_held: bool,
    tip_epoch: u64,
    entered: std::time::Instant,
}

impl Setup {
    fn new(start: Start, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let Start { survey, dir, modify, relaunch, .. } = start;
        let manifest = survey.app.as_ref().map(|a| a.manifest.clone());
        let existing = survey.existing.clone();
        // The uninstaller carries no app: it offers what fits the installed copy as it stands.
        let bundled = manifest.as_ref().map(|m| m.version.as_str()).or(existing.as_ref().map(|e| e.version.as_str())).unwrap_or("");
        let offer = plan::offer(existing.as_ref(), bundled);
        let dir = dir.or_else(|| existing.as_ref().map(|e| PathBuf::from(&e.dir))).unwrap_or_else(|| survey.default_dir.clone());
        let screen = match (&existing, &manifest) {
            (None, _) => Screen::Welcome,
            // The uninstaller: no app of its own to put in place.
            (Some(_), None) if !modify => Screen::Uninstall,
            _ => Screen::Existing,
        };
        let home = if existing.is_some() { Screen::Existing } else { Screen::Welcome };
        let lang = strings::for_locale(&survey.locale);
        set_direction(lang);
        let mut this = Self {
            survey: Arc::new(survey),
            manifest,
            existing,
            offer,
            lang,
            lang_open: false,
            screen: Screen::Welcome,
            home,
            custom: false,
            dir,
            desktop: Tween::at(1.),
            startup: Tween::at(0.),
            launch: Tween::at(1.),
            clear_images: Tween::at(0.),
            wipe: false,
            data_size: None,
            relaunch,
            work: None,
            last_job: None,
            progress: Tween::at(0.),
            tip: 0,
            tip_x: Tween::at(0.),
            tip_h: Tween::at(0.),
            tip_held: false,
            tip_epoch: 0,
            entered: std::time::Instant::now(),
        };
        this.go(screen, window, cx);
        this
    }

    /// Digits in the language's own script.
    fn num(&self, text: String) -> String {
        strings::native_digits(strings::ALL[self.lang].0, text)
    }

    fn s(&self) -> &'static Strings {
        strings::ALL[self.lang].1
    }

    fn busy(&self) -> bool {
        self.work.as_ref().is_some_and(|w| !w.finished) && self.screen == Screen::Working
    }

    fn go(&mut self, screen: Screen, _window: &mut Window, cx: &mut Context<Self>) {
        if screen == Screen::Uninstall && self.data_size.is_none() {
            cx.spawn(async move |this, cx| {
                let bytes = cx.background_executor().spawn(async { sys::data_size() }).await;
                this.update(cx, |this, cx| {
                    this.data_size = Some(bytes);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        self.screen = screen;
        self.lang_open = false;
        self.entered = std::time::Instant::now();
        cx.notify();
    }

    fn bundled_version(&self) -> &str {
        self.manifest.as_ref().map_or("", |m| m.version.as_str())
    }

    /// Starts `kind`, or asks first when Vector is open.
    fn begin(&mut self, kind: Kind, window: &mut Window, cx: &mut Context<Self>) {
        if kind != Kind::Install && self.survey.host.running(&self.dir) && !matches!(self.screen, Screen::Running(_)) {
            self.go(Screen::Running(kind), window, cx);
            return;
        }
        let dir = self.dir.clone();
        let job = match kind {
            Kind::Install => Job::Install { dir, desktop: self.desktop.target() > 0.5, startup: self.startup.target() > 0.5, fresh: true },
            Kind::Update => Job::Install { dir, desktop: false, startup: false, fresh: false },
            Kind::Repair => {
                let put_app = self.existing.as_ref().is_none_or(|e| !e.exe_intact || plan::compare(&e.version, self.bundled_version()).is_le());
                Job::Repair { dir, clear_images: self.clear_images.target() > 0.5, put_app }
            }
            Kind::Uninstall => Job::Uninstall { dir, wipe: self.wipe },
        };
        self.start(kind, job, window, cx);
    }

    fn start(&mut self, kind: Kind, job: Job, window: &mut Window, cx: &mut Context<Self>) {
        let host = self.survey.host.clone();
        let running = host.running(&self.dir);
        let has_app = self.manifest.is_some();
        self.work = Some(Work { kind, steps: engine::steps(&job, running, has_app), at: 0, copied: (0, 0), finished: false });
        self.last_job = Some(job.clone());
        self.progress = Tween::at(0.);
        self.tip = 0;
        self.tip_x = Tween::at(0.);
        self.tip_h = Tween::at(0.);
        self.go(Screen::Working, window, cx);
        self.tip_timer(cx);

        let (tx, rx) = std::sync::mpsc::channel::<Event>();
        let survey = self.survey.clone();
        let existing_version = self.existing.as_ref().map(|e| e.version.clone());
        let old_msi = self.existing.as_ref().and_then(|e| e.msi.clone());
        std::thread::spawn(move || {
            let ctx = engine::Ctx {
                app: survey.app.as_ref(),
                key: survey.key,
                existing_version: existing_version.as_deref(),
                patience: Duration::from_secs(4),
                old_msi: old_msi.as_deref(),
            };
            engine::run(&job, &*survey.host, &ctx, &mut |e| {
                let _ = tx.send(e);
            });
        });
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(16)).await;
                let mut ended = false;
                let mut events = Vec::new();
                loop {
                    match rx.try_recv() {
                        Ok(e) => events.push(e),
                        Err(std::sync::mpsc::TryRecvError::Empty) => break,
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                            ended = true;
                            break;
                        }
                    }
                }
                let alive = this
                    .update(cx, |this, cx| {
                        for e in events {
                            this.on_event(e, cx);
                        }
                    })
                    .is_ok();
                if ended || !alive {
                    break;
                }
            }
        })
        .detach();
    }

    fn on_event(&mut self, e: Event, cx: &mut Context<Self>) {
        let Some(work) = self.work.as_mut() else { return };
        match e {
            Event::Step(i) => work.at = i,
            Event::Copied(n, total) => work.copied = (n, total),
            Event::Finished => {
                work.finished = true;
                work.at = work.steps.len();
                self.progress.go(1., Duration::from_millis(350));
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(Duration::from_millis(700)).await;
                    this.update(cx, |this, cx| {
                        this.screen = Screen::Done;
                        this.entered = std::time::Instant::now();
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
            Event::Failed(f) => {
                work.finished = true;
                self.screen = Screen::Failed(f);
                self.entered = std::time::Instant::now();
            }
        }
        if let Some(work) = self.work.as_ref().filter(|w| !w.finished) {
            let n = work.steps.len().max(1) as f32;
            let part = if work.steps.get(work.at) == Some(&Step::Copy) && work.copied.1 > 0 { work.copied.0 as f32 / work.copied.1 as f32 } else { 0. };
            self.progress.go(((work.at as f32 + part) / n).min(0.99), Duration::from_millis(300));
        }
        cx.notify();
    }

    fn tip_timer(&mut self, cx: &mut Context<Self>) {
        self.tip_epoch += 1;
        let epoch = self.tip_epoch;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(6)).await;
                let go_on = this
                    .update(cx, |this, cx| {
                        if this.tip_epoch != epoch || this.screen != Screen::Working {
                            return false;
                        }
                        if !this.tip_held {
                            this.show_tip(this.tip + 1, cx);
                        }
                        true
                    })
                    .unwrap_or(false);
                if !go_on {
                    break;
                }
            }
        })
        .detach();
    }

    fn show_tip(&mut self, i: usize, cx: &mut Context<Self>) {
        let n = self.s().tips.len();
        self.tip = i % n;
        self.tip_x.go(self.tip as f32, Duration::from_millis(500));
        cx.notify();
    }

    fn pick_tip(&mut self, i: usize, cx: &mut Context<Self>) {
        self.show_tip(i, cx);
        self.tip_timer(cx);
    }

    fn flip(t: &mut Tween) {
        let to = if t.target() > 0.5 { 0. } else { 1. };
        t.go(to, Duration::from_millis(150));
    }

    fn finish(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let kind = self.work.as_ref().map(|w| w.kind);
        if kind != Some(Kind::Uninstall) && (self.launch.target() > 0.5 || self.relaunch) {
            let _ = self.survey.host.launch(&self.dir);
        }
        let _ = window;
        cx.quit();
    }

    fn pick_folder(&mut self, cx: &mut Context<Self>) {
        #[cfg(windows)]
        {
            let (tx, rx) = std::sync::mpsc::channel();
            let (title, start) = (self.s().choose_folder.to_string(), self.dir.clone());
            std::thread::spawn(move || {
                let _ = tx.send(crate::sys::pick_folder(&title, &start));
            });
            cx.spawn(async move |this, cx| loop {
                cx.background_executor().timer(Duration::from_millis(50)).await;
                match rx.try_recv() {
                    Err(std::sync::mpsc::TryRecvError::Empty) => continue,
                    Ok(Some(p)) => {
                        this.update(cx, |this, cx| this.chose_folder(p, cx)).ok();
                        break;
                    }
                    _ => break,
                }
            })
            .detach();
        }
        #[cfg(not(windows))]
        self.pick_folder_portable(cx);
    }

    fn chose_folder(&mut self, p: PathBuf, cx: &mut Context<Self>) {
        // A folder of its own, as the usual one is: never loose in Downloads.
        self.dir = if p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("vector")) { p } else { p.join("Vector") };
        cx.notify();
    }

    #[cfg(not(windows))]
    fn pick_folder_portable(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(self.s().choose_folder.into()),
            filters: None,
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if let Some(p) = paths.into_iter().next() {
                    this.update(cx, |this, cx| this.chose_folder(p, cx)).ok();
                }
            }
        })
        .detach();
    }

    fn moving(&self) -> bool {
        [&self.desktop, &self.startup, &self.launch, &self.clear_images, &self.progress, &self.tip_x, &self.tip_h].iter().any(|t| t.moving())
            || self.entered.elapsed() < Duration::from_millis(500)
            || self.screen == Screen::Working
    }

    fn chrome(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let s = self.s();
        let version = self.manifest.as_ref().map(|m| m.version.clone()).or_else(|| self.existing.as_ref().map(|e| e.version.clone())).unwrap_or_default();
        let ctl = |id: &'static str, icon_path: &'static str, area: WindowControlArea| {
            div()
                .id(id)
                .size(px(28.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .text_color(c(MUTED))
                .hover(|st| st.bg(c(HOVER)).text_color(c(TEXT)))
                .window_control_area(area)
                .when(!cfg!(windows), |d| {
                    d.on_click(move |_, window, cx| match area {
                        WindowControlArea::Min => window.minimize_window(),
                        _ => {
                            let _ = cx;
                            window.remove_window();
                        }
                    })
                })
                .child(icon(icon_path, 10., c(MUTED)))
        };
        div()
            .h(px(42.))
            .flex_none()
            .flex()
            .items_center()
            .pl(px(16.))
            .pr(px(10.))
            .gap(px(8.))
            .relative()
            .child(
                div()
                    .id("drag")
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .window_control_area(WindowControlArea::Drag)
                    .on_mouse_down(MouseButton::Left, |_, window, _| {
                        if !cfg!(windows) {
                            window.start_window_move();
                        }
                    })
                    .child(gpui::img("logo-mark-sm.svg").h(px(16.)).w(px(9.3)))
                    .child(div().text_size(px(12.)).font_weight(FontWeight::MEDIUM).text_color(c(MUTED)).child(s.setup))
                    .child(div().text_size(px(11.)).text_color(c(FAINT)).child(version))
                    // Never handed out: it trusts a key made for one CI run, not the release key.
                    .when(payload::is_test_build(), |d| {
                        d.child(div().px(px(6.)).py(px(1.)).rounded(px(4.)).bg(ca(DANGER, 0.15)).text_size(px(10.)).text_color(c(DANGER)).child("TEST BUILD"))
                    }),
            )
            .child(
                div()
                    .id("lang")
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(9.))
                    .py(px(6.))
                    .rounded(px(6.))
                    .text_size(px(12.))
                    .text_color(c(MUTED))
                    .cursor_pointer()
                    .hover(|st| st.bg(c(HOVER)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.lang_open = !this.lang_open;
                        cx.notify();
                    }))
                    .child(icon("globe.svg", 14., c(MUTED)))
                    .child(s.name),
            )
            .child(ctl("min", "chrome-min.svg", WindowControlArea::Min))
            .when(!self.busy(), |d| d.child(ctl("close", "chrome-close.svg", WindowControlArea::Close)))
    }

    fn lang_menu(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.lang;
        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .child(
                div().id("lang-away").absolute().size_full().on_click(cx.listener(|this, _, _, cx| {
                    this.lang_open = false;
                    cx.notify();
                })),
            )
            .child(
                div()
                    .absolute()
                    .top(px(46.))
                    .right(px(12.))
                    .id("lang-list")
                    .w(px(240.))
                    .max_h(px(380.))
                    .overflow_y_scroll()
                    .p(px(6.))
                    .rounded(px(12.))
                    .border_1()
                    .border_color(c(0x242424))
                    .bg(c(0x0d0d0d))
                    .shadow(vec![gpui::BoxShadow { color: ca(0, 0.6), offset: point(px(0.), px(16.)), blur_radius: px(40.), spread_radius: px(0.), inset: false }])
                    .children(strings::ALL.iter().enumerate().map(|(i, (_, l))| {
                        div()
                            .id(("lang", i))
                            .flex()
                            .justify_between()
                            .px(px(10.))
                            .py(px(9.))
                            .rounded(px(8.))
                            .text_size(px(13.))
                            .text_color(c(TEXT))
                            .cursor_pointer()
                            .hover(|st| st.bg(c(0x141414)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.lang = i;
                                set_direction(i);
                                this.lang_open = false;
                                cx.notify();
                            }))
                            .child(l.name)
                            .when(i == current, |d| d.child(icon("check.svg", 14., c(ACCENT))))
                    })),
            )
    }
}

impl Render for Setup {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        keep_moving(window, self.moving());
        let body = match self.screen.clone() {
            Screen::Welcome => screens::welcome(self, cx).into_any_element(),
            Screen::Existing => screens::existing(self, cx).into_any_element(),
            Screen::Repair => screens::repair(self, cx).into_any_element(),
            Screen::Uninstall => screens::uninstall(self, cx).into_any_element(),
            Screen::Running(kind) => screens::running(self, kind, cx).into_any_element(),
            Screen::Working => screens::working(self, window, cx).into_any_element(),
            Screen::Done => screens::done(self, cx).into_any_element(),
            Screen::Failed(f) => screens::failed(self, &f, cx).into_any_element(),
        };
        // Each screen rises into place, as the mock's fade does.
        let t = ease((self.entered.elapsed().as_secs_f32() / 0.4).min(1.));
        div()
            .size_full()
            .bg(c(BG))
            .font_family("Inter")
            .text_color(c(TEXT))
            .relative()
            .overflow_hidden()
            .child(backdrop())
            .child(
                div()
                    .absolute()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(self.chrome(cx))
                    .child(div().flex_1().min_h_0().flex().flex_col().opacity(t).mt(px(6. * (1. - t))).child(body)),
            )
            .when(self.lang_open, |d| d.child(self.lang_menu(cx)))
    }
}

/// The dotted ground and two accent lights.
fn backdrop() -> impl IntoElement {
    div()
        .absolute()
        .size_full()
        .child(canvas(
            |_, _, _| {},
            |bounds, _, window, _| {
                let dot = ca(0xffffff, 0.055);
                let step = 16.;
                let mut y = 8.;
                while y < f32::from(bounds.size.height) {
                    let mut x = 8.;
                    while x < f32::from(bounds.size.width) {
                        let at = bounds.origin + point(px(x), px(y));
                        window.paint_quad(fill(Bounds::new(at, size(px(1.5), px(1.5))), dot).corner_radii(px(0.75)));
                        x += step;
                    }
                    y += step;
                }
            },
        ).absolute().size_full())
        .child(div().absolute().left(px(80.)).top(px(0.)).child(glow(520., 0.16)))
        .child(div().absolute().left(px(670.)).top(px(510.)).child(glow(420., 0.10)))
}
