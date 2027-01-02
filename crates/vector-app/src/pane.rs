//! Cached panes: a slice of `VectorApp` drawn as a view of its own, so a change local to one
//! pane (a hover, a caret, a wake it asked for) leaves the others' layout and paint in place.
//! Any notify of `VectorApp` itself still redraws every pane.

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{AnyElement, AnyView, Context, Entity, StyleRefinement, WeakEntity, Window, div};

use crate::ui::VectorApp;

type Build = Rc<dyn Fn(&mut VectorApp, &mut Window, &mut Context<VectorApp>) -> AnyElement>;

pub struct Pane {
    app: WeakEntity<VectorApp>,
    build: Option<Build>,
}

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(build) = self.build.clone() else {
            return div().into_any_element();
        };
        let el = self
            .app
            .update(cx, |app, cx| build(app, window, cx))
            .unwrap_or_else(|_| div().into_any_element());
        if crate::kit::easing() {
            window.request_slide_frame();
        }
        crate::presence::after_frame(window, false);
        el
    }
}

/// The panes the main screen splits into.
pub struct Panes {
    pub side: Entity<Pane>,
    pub rail: Entity<Pane>,
    pub chat: Entity<Pane>,
    pub members: Entity<Pane>,
    pub timeline: Entity<Pane>,
    /// What floats over the timeline and follows its scroll: the scrollbar, the way back, typing.
    pub overlay: Entity<Pane>,
    /// The open chat's entrance veil: its frames redraw it alone.
    pub veil: Entity<Pane>,
    /// Empty: notifying it redraws only what the root draws itself (the call panel, the rail).
    pub chrome: Entity<Pane>,
    /// Settings, wide or slim: its entrances and hovers redraw it alone.
    pub settings: Entity<Pane>,
    /// The start menu over everything.
    pub start: Entity<Pane>,
    /// The phone's drawer over a channel: its slides move its last drawing.
    pub drawer: Entity<Pane>,
    /// A Forum's feed.
    pub forum: Entity<Pane>,
    /// Vector Hub or the App Store: their scrolls and hovers redraw them alone.
    pub page: Entity<Pane>,
    /// The App Store's chat picker, over everything.
    pub picker: Entity<Pane>,
}

impl Panes {
    pub fn new(cx: &mut Context<VectorApp>) -> Self {
        let app = cx.entity().downgrade();
        // The hitch census names each by its role.
        let mut pane = |name: &'static str| {
            let p = cx.new(|_| Pane { app: app.clone(), build: None });
            gpui::hitch::name_view(p.entity_id().as_u64(), name);
            p
        };
        Self {
            side: pane("side"),
            rail: pane("rail"),
            chat: pane("chat"),
            members: pane("members"),
            timeline: pane("timeline"),
            overlay: pane("overlay"),
            veil: pane("veil"),
            chrome: pane("chrome"),
            settings: pane("settings"),
            start: pane("start"),
            drawer: pane("drawer"),
            forum: pane("forum"),
            page: pane("page"),
            picker: pane("picker"),
        }
    }
}

/// `pane` laid out at `style`, drawing `build` whenever it is redrawn.
pub fn cached(
    pane: &Entity<Pane>,
    style: StyleRefinement,
    build: impl Fn(&mut VectorApp, &mut Window, &mut Context<VectorApp>) -> AnyElement + 'static,
    cx: &mut Context<VectorApp>,
) -> AnyElement {
    pane.update(cx, |p, _| p.build = Some(Rc::new(build)));
    AnyView::from(pane.clone()).cached(style).into_any_element()
}

/// [`cached`] for a pane being left: `still`, it repeats its last drawing whatever changed.
pub fn leaving(
    pane: &Entity<Pane>,
    still: bool,
    style: StyleRefinement,
    build: impl Fn(&mut VectorApp, &mut Window, &mut Context<VectorApp>) -> AnyElement + 'static,
    cx: &mut Context<VectorApp>,
) -> AnyElement {
    pane.update(cx, |p, _| p.build = Some(Rc::new(build)));
    AnyView::from(pane.clone()).cached(style).still(still).into_any_element()
}

/// [`cached`] for a pane that moves: a frame that only moves it by whole device pixels replays
/// its last drawing there; `still`, it does so whatever changed.
pub fn sliding(
    pane: &Entity<Pane>,
    still: bool,
    style: StyleRefinement,
    build: impl Fn(&mut VectorApp, &mut Window, &mut Context<VectorApp>) -> AnyElement + 'static,
    cx: &mut Context<VectorApp>,
) -> AnyElement {
    pane.update(cx, |p, _| p.build = Some(Rc::new(build)));
    AnyView::from(pane.clone()).cached(style).slides().still(still).into_any_element()
}

/// Redraw `pane` alone; off screen, GPUI falls back to redrawing the window.
#[track_caller]
pub fn notify(pane: &Entity<Pane>, cx: &mut gpui::App) {
    cx.notify(pane.entity_id());
}

/// Redraw `pane` for a change of what it draws itself: the panes inside it stay as they are.
#[track_caller]
pub fn notify_alone(pane: &Entity<Pane>, cx: &mut gpui::App) {
    cx.notify_alone(pane.entity_id());
}

/// Redraw `pane` for a change its keyed rows carry in their keys: the rest replay.
#[track_caller]
pub fn notify_keyed(pane: &Entity<Pane>, cx: &mut gpui::App) {
    cx.notify_motion(pane.entity_id());
}

#[cfg(test)]
mod tests {
    use gpui::{IntoElement, Window, WindowControlArea, px};

    use super::*;

    struct Leaf;

    impl Render for Leaf {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size(px(10.))
        }
    }

    struct Strip;

    impl Render for Strip {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size(px(10.)).window_control_area(WindowControlArea::Close)
        }
    }

    struct Root {
        strip: Entity<Strip>,
        leaf: Entity<Leaf>,
    }

    impl Render for Root {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let sized = || StyleRefinement::default().w(px(10.)).h(px(10.));
            div()
                .size_full()
                .child(div().h(px(10.)).window_control_area(WindowControlArea::Drag))
                .child(AnyView::from(self.strip.clone()).cached(sized()))
                .child(AnyView::from(self.leaf.clone()).cached(sized()))
        }
    }

    // The OS asks for the title strip between frames: a replayed one must still answer.
    #[gpui::test]
    fn window_control_areas_outlive_a_replayed_frame(cx: &mut gpui::TestAppContext) {
        let window = cx.add_window(|_, cx| Root { strip: cx.new(|_| Strip), leaf: cx.new(|_| Leaf) });
        // As the app draws its root, so the root's own strip is replayed too.
        window.update(cx, |_, window, _| window.cache_root(true)).unwrap();
        cx.run_until_parked();
        let leaf = window.update(cx, |root, _, _| root.leaf.clone()).unwrap();
        // Twice: the root first records where its views sit, then draws only the dirty one.
        for _ in 0..2 {
            cx.update(|cx| cx.notify(leaf.entity_id()));
            cx.run_until_parked();
        }
        let mut areas = window.update(cx, |_, window, _| window.rendered_window_controls()).unwrap();
        areas.sort_by_key(|a| *a as u8);
        assert_eq!(areas, [WindowControlArea::Drag, WindowControlArea::Close]);
    }

    struct Draft(String);

    impl Render for Draft {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(self.0.clone())
        }
    }

    // Each keystroke retires a layout as long as the whole draft.
    /// Notes each layer as it paints: a popup of low priority, opened within a high one.
    struct Layers(std::rc::Rc<std::cell::RefCell<Vec<&'static str>>>);

    impl gpui::Render for Layers {
        fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
            let mark = |name: &'static str| {
                let seen = self.0.clone();
                gpui::canvas(|_, _, _| {}, move |_, _, _, _| seen.borrow_mut().push(name)).size_full()
            };
            let popups = gpui::div()
                .size_full()
                .child(gpui::deferred(mark("picker")).with_priority(3))
                .child(gpui::deferred(mark("menu")).with_priority(2));
            gpui::div()
                .size_full()
                .child(gpui::deferred(mark("toast")).with_priority(15))
                .child(gpui::deferred(gpui::div().size_full().child(mark("overlay")).child(popups)).with_priority(13))
        }
    }

    #[gpui::test]
    fn a_popup_paints_above_the_layer_it_opened_in(cx: &mut gpui::TestAppContext) {
        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let held = seen.clone();
        cx.add_window(|_, _| Layers(held));
        cx.run_until_parked();
        let seen = seen.borrow();
        assert_eq!(seen[seen.len() - 4..], ["overlay", "menu", "picker", "toast"]);
    }

    #[gpui::test]
    fn typing_a_long_draft_holds_a_bounded_amount_of_shaped_text(cx: &mut gpui::TestAppContext) {
        let window = cx.add_window(|_, _| Draft("a longish draft ".repeat(200)));
        for _ in 0..400 {
            window
                .update(cx, |draft, _, cx| {
                    draft.0.push('x');
                    cx.notify();
                })
                .unwrap();
            cx.run_until_parked();
        }
        let (lines, bytes) = window.update(cx, |_, window, _| window.text_system().layout_census()).unwrap();
        assert!(lines > 20, "recent layouts stay for reuse: {lines}");
        assert!(bytes < 9 << 20, "{lines} layouts hold {} KB", bytes >> 10);
    }

    struct Shown(Option<std::sync::Arc<gpui::RenderImage>>);

    impl Render for Shown {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().children(self.0.clone().map(|i| gpui::img(gpui::ImageSource::Render(i)).size(px(20.))))
        }
    }

    // Nothing draws after a viewer closes: its picture must not wait for the next frame.
    #[gpui::test]
    fn a_window_at_rest_gives_back_a_closed_pictures_tiles(cx: &mut gpui::TestAppContext) {
        let picture = |side| std::sync::Arc::new(gpui::RenderImage::new(vec![image::Frame::new(image::RgbaImage::new(side, side))]));
        let (dropped, stale) = (picture(4), picture(300));
        let window = cx.add_window(|_, _| Shown(Some(dropped.clone())));
        let show = |cx: &mut gpui::TestAppContext, image: Option<_>| {
            window.update(cx, |v, _, cx| { v.0 = image; cx.notify(); }).unwrap();
            cx.run_until_parked();
        };
        show(cx, Some(dropped.clone()));
        window.update(cx, |_, window, _| {
            window.drop_image(dropped.clone()).unwrap();
            window.release_unseen_tiles();
            assert!(window.has_image_atlas_entry(&dropped), "still on screen");
        }).unwrap();
        show(cx, Some(stale.clone()));
        show(cx, None);
        std::thread::sleep(std::time::Duration::from_millis(5100));
        window.update(cx, |_, window, _| {
            assert!(window.has_image_atlas_entry(&dropped) && window.has_image_atlas_entry(&stale));
            window.release_unseen_tiles();
            assert!(!window.has_image_atlas_entry(&dropped));
            assert!(!window.has_image_atlas_entry(&stale));
        }).unwrap();
    }

    #[gpui::test]
    fn a_picture_waits_from_when_it_left_the_screen_and_a_small_one_longer(cx: &mut gpui::TestAppContext) {
        let picture = |side| std::sync::Arc::new(gpui::RenderImage::new(vec![image::Frame::new(image::RgbaImage::new(side, side))]));
        let (small, big) = (picture(8), picture(300));
        let window = cx.add_window(|_, _| Shown(Some(small.clone())));
        let show = |cx: &mut gpui::TestAppContext, image: Option<_>| {
            window.update(cx, |v, _, cx| { v.0 = image; cx.notify(); }).unwrap();
            cx.run_until_parked();
        };
        show(cx, Some(small.clone()));
        show(cx, Some(big.clone()));
        std::thread::sleep(std::time::Duration::from_millis(3000));
        window.update(cx, |_, window, _| window.release_unseen_tiles()).unwrap();
        show(cx, None);
        std::thread::sleep(std::time::Duration::from_millis(2500));
        window.update(cx, |_, window, _| {
            window.release_unseen_tiles();
            assert!(window.has_image_atlas_entry(&big), "off screen for less than its wait");
            assert!(window.has_image_atlas_entry(&small), "a small picture waits longer");
        }).unwrap();
    }

    struct ScrolledPicture {
        live: gpui::LiveImage,
        top: f32,
        built: std::rc::Rc<std::cell::Cell<u32>>,
    }

    impl Render for ScrolledPicture {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (live, built) = (self.live.clone(), self.built.clone());
            let row = StyleRefinement::default().w(px(100.)).h(px(100.));
            let row = gpui::keyed("row", 0, row, move |_, _| {
                built.set(built.get() + 1);
                let picture = gpui::canvas(|_, _, _| {}, move |b, _, window, _| {
                    let _ = window.paint_live_image(b, Default::default(), live);
                });
                div().size_full().pt(px(60.)).child(picture.size(px(20.))).into_any_element()
            });
            // Clear of the pointer at the origin: a row under it is rebuilt rather than replayed.
            div().ml(px(20.)).size(px(100.)).overflow_hidden().child(div().relative().top(px(self.top)).child(row))
        }
    }

    // A replayed row paints nothing anew: what it drew while clipped must still be steppable.
    #[gpui::test]
    fn a_picture_first_painted_clipped_is_shown_once_replayed_into_view(cx: &mut gpui::TestAppContext) {
        let frame = gpui::RenderImage::new(vec![image::Frame::new(image::RgbaImage::new(4, 4))]);
        let live: gpui::LiveImage = std::rc::Rc::new(std::cell::RefCell::new(std::sync::Arc::new(frame)));
        let shown = live.clone();
        let built = std::rc::Rc::new(std::cell::Cell::new(0));
        let builds = built.clone();
        let (view, cx) = cx.add_window_view(|_, _| ScrolledPicture { live, top: 60., built });
        // As the app draws its root.
        cx.update(|window, _| window.cache_root(true));
        for _ in 0..2 {
            view.update(cx, |_, cx| {
                let id = cx.entity_id();
                cx.notify_motion(id);
            });
            cx.run_until_parked();
        }
        assert!(!cx.update(|window, _| window.live_shown(&shown)));
        let before = builds.get();
        // As a scroll asks: only the position changed, so the row replays where it now sits.
        view.update(cx, |view, cx| {
            view.top = 0.;
            let id = cx.entity_id();
            cx.notify_motion(id);
        });
        cx.run_until_parked();
        assert_eq!(builds.get(), before, "the row was rebuilt, not replayed");
        assert!(cx.update(|window, _| window.live_shown(&shown)));
    }

    struct HeldRow {
        picture: std::sync::Arc<gpui::RenderImage>,
        top: f32,
        covered: bool,
        built: std::rc::Rc<std::cell::Cell<u32>>,
    }

    impl Render for HeldRow {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (picture, built) = (self.picture.clone(), self.built.clone());
            let row = gpui::keyed("row", 0, StyleRefinement::default().w(px(100.)).h(px(100.)), move |_, _| {
                built.set(built.get() + 1);
                let picture = gpui::img(gpui::ImageSource::Render(picture)).size(px(20.));
                div().size_full().pt(px(60.)).child(picture).into_any_element()
            });
            let list = div().ml(px(20.)).size(px(100.)).overflow_hidden().child(div().relative().top(px(self.top)).child(row));
            let cover = self.covered.then(|| div().absolute().top_0().left_0().size(px(300.)).bg(gpui::black()));
            div().size_full().child(list).children(cover)
        }
    }

    /// Hides a row's picture for longer than an unseen one keeps its tiles, then brings it back.
    fn hide_then_replay(cx: &mut gpui::TestAppContext, top: f32, covered: bool) {
        let picture = std::sync::Arc::new(gpui::RenderImage::new(vec![image::Frame::new(image::RgbaImage::new(4, 4))]));
        let built = std::rc::Rc::new(std::cell::Cell::new(0));
        let row = HeldRow { picture: picture.clone(), top, covered, built: built.clone() };
        let (view, cx) = cx.add_window_view(|_, _| row);
        // As the app draws its root.
        cx.update(|window, _| window.cache_root(true));
        for _ in 0..2 {
            view.update(cx, |_, cx| {
                let id = cx.entity_id();
                cx.notify_motion(id);
            });
            cx.run_until_parked();
        }
        cx.update(|window, _| assert!(window.has_image_atlas_entry(&picture), "painted, though hidden"));
        std::thread::sleep(std::time::Duration::from_millis(5100));
        cx.update(|window, _| {
            window.release_unseen_tiles();
            assert!(window.has_image_atlas_entry(&picture), "swept, though the row may replay it");
            window.drop_image(picture.clone()).unwrap();
            assert!(window.has_image_atlas_entry(&picture), "dropped, though the row may replay it");
        });
        let before = built.get();
        view.update(cx, |view, cx| {
            (view.top, view.covered) = (0., false);
            let id = cx.entity_id();
            cx.notify_motion(id);
        });
        cx.run_until_parked();
        assert_eq!(built.get(), before, "the row was rebuilt, not replayed");
        cx.update(|window, _| assert!(window.has_image_atlas_entry(&picture)));
    }

    #[gpui::test]
    fn a_picture_past_the_edge_of_a_kept_row_keeps_its_tiles(cx: &mut gpui::TestAppContext) {
        hide_then_replay(cx, 60., false);
    }

    #[gpui::test]
    fn a_picture_under_an_opaque_cover_keeps_its_tiles(cx: &mut gpui::TestAppContext) {
        hide_then_replay(cx, 0., true);
    }

    /// A view that counts its renders and holds a row that counts its builds.
    struct Counted {
        color: gpui::Hsla,
        renders: u32,
        rows: std::rc::Rc<std::cell::Cell<u32>>,
        child: Option<Entity<Counted>>,
    }

    impl Counted {
        fn new(color: gpui::Hsla, child: Option<Entity<Counted>>) -> Self {
            Self { color, renders: 0, rows: Default::default(), child }
        }
    }

    impl Render for Counted {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.renders += 1;
            let (rows, color) = (self.rows.clone(), self.color);
            let row = gpui::keyed("row", 0, StyleRefinement::default().w(px(30.)).h(px(10.)), move |_, _| {
                rows.set(rows.get() + 1);
                div().id("row").size_full().bg(color).hover(|s| s.opacity(0.9)).into_any_element()
            });
            let sized = StyleRefinement::default().w(px(40.)).h(px(20.));
            div().size_full().child(row).children(self.child.clone().map(|c| AnyView::from(c).cached(sized)))
        }
    }

    /// Two rows: one shows whether `field` has the focus, the other reads nothing of the window.
    struct Fields {
        field: gpui::FocusHandle,
        builds: std::rc::Rc<std::cell::Cell<[u32; 2]>>,
        lit: std::rc::Rc<std::cell::Cell<bool>>,
        /// Reads the insets as it renders.
        inset: bool,
    }

    impl Render for Fields {
        fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let pad = if self.inset { window.insets().effective().bottom } else { px(0.) };
            let row = |i: usize| {
                let (field, builds, lit) = (self.field.clone(), self.builds.clone(), self.lit.clone());
                gpui::keyed(("row", i), 0, StyleRefinement::default().w(px(30.)).h(px(10.)), move |window, _| {
                    let mut built = builds.get();
                    built[i] += 1;
                    builds.set(built);
                    if i == 0 {
                        lit.set(field.is_focused(window));
                        return div().id("field").track_focus(&field).size_full().into_any_element();
                    }
                    div().size_full().into_any_element()
                })
            };
            div().size_full().ml(px(20.)).pt(pad).child(row(0)).child(row(1))
        }
    }

    struct FieldsAndCount(Entity<Fields>, Entity<Counted>);

    impl Render for FieldsAndCount {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let sized = StyleRefinement::default().w(px(80.)).h(px(40.));
            let pane = |view: AnyView| view.cached(sized.clone());
            div().size_full().ml(px(20.)).child(pane(self.0.clone().into())).child(pane(self.1.clone().into()))
        }
    }

    struct Holds(Entity<Counted>);

    impl Render for Holds {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let sized = StyleRefinement::default().w(px(80.)).h(px(40.));
            div().size_full().ml(px(20.)).child(AnyView::from(self.0.clone()).cached(sized))
        }
    }

    /// Two rows, the first with a tooltip.
    struct Tipped(std::rc::Rc<std::cell::Cell<[u32; 2]>>);

    struct Tip;

    impl Render for Tip {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size(px(7.)).bg(gpui::red())
        }
    }

    impl Render for Tipped {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let row = |i: usize| {
                let builds = self.0.clone();
                gpui::keyed(("row", i), 0, StyleRefinement::default().w(px(30.)).h(px(10.)), move |_, _| {
                    let mut built = builds.get();
                    built[i] += 1;
                    builds.set(built);
                    div().id("in").size_full().when(i == 0, |d| d.tooltip(|_, cx| cx.new(|_| Tip).into())).into_any_element()
                })
            };
            div().size_full().ml(px(20.)).child(row(0)).child(row(1))
        }
    }

    #[gpui::test]
    fn a_tooltip_comes_and_goes_without_the_rows_beside_it(cx: &mut gpui::TestAppContext) {
        let builds = std::rc::Rc::new(std::cell::Cell::new([0; 2]));
        let held = builds.clone();
        let (_, cx) = cx.add_window_view(|window, _| {
            window.cache_root(true);
            Tipped(held)
        });
        cx.run_until_parked();
        let none = gpui::Modifiers::default();
        let shown = |cx: &mut gpui::VisualTestContext| cx.update(|window, _| window.painted_quads().iter().any(|q| q.background == gpui::red().into()));
        builds.take();
        for _ in 0..2 {
            cx.simulate_mouse_move(gpui::point(px(25.), px(5.)), None, none);
            cx.executor().advance_clock(std::time::Duration::from_secs(2));
            cx.run_until_parked();
            assert!(shown(cx), "it shows once the pointer has rested there");
            cx.simulate_mouse_move(gpui::point(px(25.), px(60.)), None, none);
            cx.run_until_parked();
            assert!(!shown(cx), "and goes as the pointer leaves");
            assert_eq!(builds.take()[1], 0, "the row beside it was never built again");
        }
        cx.simulate_mouse_move(gpui::point(px(25.), px(5.)), None, none);
        cx.executor().advance_clock(std::time::Duration::from_secs(2));
        cx.run_until_parked();
        cx.simulate_mouse_down(gpui::point(px(25.), px(5.)), gpui::MouseButton::Left, none);
        cx.run_until_parked();
        assert!(!shown(cx), "a press takes it away");
    }

    /// An ease beside two rows, and one inside the first.
    struct Eased {
        to: std::rc::Rc<std::cell::Cell<f32>>,
        builds: std::rc::Rc<std::cell::Cell<[u32; 2]>>,
        inside: std::rc::Rc<std::cell::Cell<f32>>,
    }

    impl Render for Eased {
        fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let to = self.to.get();
            let beside = crate::kit::ease("pane-test-beside".into(), to, 0.2, |t| t);
            if crate::kit::easing() {
                window.request_slide_frame();
            }
            let row = |i: usize| {
                let (builds, inside) = (self.builds.clone(), self.inside.clone());
                let key = if i == 0 { to as u64 } else { 0 };
                gpui::keyed(("row", i), key, StyleRefinement::default().w(px(30.)).h(px(10.)), move |_, _| {
                    let mut built = builds.get();
                    built[i] += 1;
                    builds.set(built);
                    if i == 0 {
                        inside.set(crate::kit::ease("pane-test-inside".into(), to, 0.4, |t| t));
                    }
                    div().size_full().into_any_element()
                })
            };
            div().size_full().child(div().w(px(5. + beside)).h(px(5.))).child(row(0)).child(row(1))
        }
    }

    struct HoldsEased(Entity<Eased>);

    impl Render for HoldsEased {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            gpui::AnyView::from(self.0.clone()).cached(StyleRefinement::default().size(px(100.)))
        }
    }

    #[gpui::test]
    fn an_ease_moves_without_the_rows_beside_it(cx: &mut gpui::TestAppContext) {
        let to = std::rc::Rc::new(std::cell::Cell::new(0.));
        let (builds, inside) = (std::rc::Rc::new(std::cell::Cell::new([0; 2])), std::rc::Rc::new(std::cell::Cell::new(0.)));
        let held = (to.clone(), builds.clone(), inside.clone());
        let start = web_time::Instant::now();
        crate::kit::EASE_CLOCK.set(Some(start));
        let (view, cx) = cx.add_window_view(|_, cx| HoldsEased(cx.new(|_| Eased { to: held.0, builds: held.1, inside: held.2 })));
        cx.update(|window, _| {
            window.cache_root(true);
            window.after_each_prepaint(|window, _| crate::kit::easing_elsewhere(window));
            window.refresh();
        });
        cx.run_until_parked();
        builds.take();
        to.set(1.);
        let eased = view.read_with(cx, |v, _| v.0.entity_id());
        cx.update(|_, cx| cx.notify_motion(eased));
        cx.run_until_parked();
        for frame in 1..=200 {
            crate::kit::EASE_CLOCK.set(Some(start + std::time::Duration::from_millis(5 * frame)));
            if cx.update(|window, cx| window.simulate_next_frame(cx)) == 0 {
                break;
            }
            cx.run_until_parked();
        }
        crate::kit::EASE_CLOCK.set(None);
        assert_eq!(inside.get(), 1., "the row that eases gets all the way there");
        let built = builds.take();
        assert!(built[0] > 3, "drawing as it goes: {built:?}");
        assert_eq!(built[1], 0, "while the row beside it only moves");
    }

    #[gpui::test]
    fn a_pane_told_alone_leaves_the_panes_inside_it(cx: &mut gpui::TestAppContext) {
        let (view, cx) = cx.add_window_view(|_, cx| {
            let inner = cx.new(|_| Counted::new(gpui::red(), None));
            let outer = cx.new(|_| Counted::new(gpui::blue(), Some(inner)));
            Holds(outer)
        });
        cx.update(|window, _| {
            window.cache_root(true);
            window.refresh();
        });
        cx.run_until_parked();
        let outer = view.read_with(cx, |v, _| v.0.clone());
        let inner = outer.read_with(cx, |o, _| o.child.clone().unwrap());
        let count = |cx: &gpui::VisualTestContext, v: &Entity<Counted>| v.read_with(cx, |v, _| (v.renders, v.rows.get()));
        let (was, inside) = (count(cx, &outer), count(cx, &inner));
        cx.update(|_, cx| cx.notify_alone(outer.entity_id()));
        cx.run_until_parked();
        assert_eq!(count(cx, &outer), (was.0 + 1, was.1 + 1), "its own rows are built again too");
        assert_eq!(count(cx, &inner), inside);
        cx.update(|_, cx| {
            cx.notify_alone(outer.entity_id());
            cx.notify(outer.entity_id());
        });
        cx.run_until_parked();
        assert_eq!(count(cx, &inner), (inside.0 + 1, inside.1 + 1), "told both, the wider holds");
    }

    struct Off(gpui::ScrollHandle);

    impl Render for Off {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().absolute().left(px(-90.)).top(px(-90.)).size(px(40.)).child(
                div().id("off").size_full().overflow_scroll().track_scroll(&self.0).child(div().size(px(30.))),
            )
        }
    }

    // A list sliding in from the side is drawn there first, and that drawing is reused.
    #[gpui::test]
    fn a_scroller_off_the_window_has_no_room_it_lacks_on_it(cx: &mut gpui::TestAppContext) {
        let handle = gpui::ScrollHandle::new();
        let theirs = handle.clone();
        cx.add_window(|_, _| Off(theirs));
        cx.run_until_parked();
        assert_eq!(handle.max_offset(), gpui::Point::default());
    }

    #[gpui::test]
    fn focus_and_insets_draw_again_only_what_read_them(cx: &mut gpui::TestAppContext) {
        let (builds, lit) = (std::rc::Rc::new(std::cell::Cell::new([0; 2])), std::rc::Rc::new(std::cell::Cell::new(false)));
        let (view, cx) = cx.add_window_view(|_, cx| {
            let (field, builds, lit) = (cx.focus_handle(), builds.clone(), lit.clone());
            FieldsAndCount(cx.new(|_| Fields { field, builds, lit, inset: true }), cx.new(|_| Counted::new(gpui::red(), None)))
        });
        cx.update(|window, _| {
            window.cache_root(true);
            window.refresh();
        });
        cx.run_until_parked();
        let (fields, other) = view.read_with(cx, |v, _| (v.0.clone(), v.1.clone()));
        let field = fields.read_with(cx, |f, _| f.field.clone());
        let others = other.read_with(cx, |o, _| (o.renders, o.rows.get()));
        builds.take();

        cx.update(|window, cx| window.move_focus(Some(&field), cx));
        cx.run_until_parked();
        assert!(lit.get(), "the row that shows the focus says it has it");
        assert_eq!(builds.take(), [1, 0], "and is the one row built");
        for on in [false, true, false] {
            cx.update(|window, cx| window.move_focus(on.then_some(&field), cx));
            cx.run_until_parked();
            assert_eq!((lit.get(), builds.take()), (on, [1, 0]));
        }

        let ime = gpui::Edges { bottom: px(12.), ..Default::default() };
        cx.simulate_insets(gpui::WindowInsets { ime, ..Default::default() });
        assert_eq!(builds.take(), [0, 0], "rows the keyboard moved replay where they now are");
        assert_eq!(cx.update(|window, _| window.insets().effective().bottom), px(12.));
        cx.update(|window, cx| window.move_focus(Some(&field), cx));
        cx.run_until_parked();
        assert_eq!((lit.get(), builds.take()), (true, [1, 0]), "a row replayed since still reads the focus");
        assert_eq!(other.read_with(cx, |o, _| (o.renders, o.rows.get())), others, "the pane beside it sat it all out");
    }

    /// `slider` at `left`, as the phone's drawer is drawn, `still` or not, scaled, moved and faded
    /// by `look`.
    struct Slides {
        left: f32,
        still: bool,
        look: [f32; 3],
        muted: bool,
        slider: Entity<Counted>,
    }

    impl Render for Slides {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let sized = StyleRefinement::default().size_full();
            let slider = AnyView::from(self.slider.clone()).cached(sized).slides().still(self.still);
            let [scale, down, fade] = self.look;
            let slider = gpui::zoom(slider).scale(scale).shift(0., down).opacity(fade);
            let slider = gpui::pass_through(slider, self.muted);
            div().size_full().child(div().absolute().left(px(self.left)).top(px(50.)).w(px(60.)).h(px(60.)).child(slider))
        }
    }

    type Slid<'a> = (Entity<Slides>, Entity<Counted>, Entity<Counted>, &'a mut gpui::VisualTestContext);

    fn slides(cx: &mut gpui::TestAppContext) -> Slid<'_> {
        let child = cx.new(|_| Counted::new(gpui::red(), None));
        let slider = cx.new(|_| Counted::new(gpui::blue(), Some(child.clone())));
        let held = slider.clone();
        let (view, cx) = cx.add_window_view(move |_, _| Slides { left: 100., still: false, look: [1., 0., 1.], muted: false, slider: held });
        cx.update(|window, _| window.cache_root(true));
        rest(&view, cx, |_| {});
        (view, slider, child, cx)
    }

    /// Changes only what the root lays out, as a slide's frame does.
    fn rest(view: &Entity<Slides>, cx: &mut gpui::VisualTestContext, f: impl FnOnce(&mut Slides)) {
        view.update(cx, |v, _| f(v));
        let id = view.entity_id();
        cx.update(|window, _| window.rerender_soon(id));
        cx.run_until_parked();
    }

    fn quads(cx: &mut gpui::VisualTestContext) -> Vec<(f32, f32, gpui::Background)> {
        let mut quads: Vec<_> = cx.update(|window, _| {
            let scale = window.scale_factor();
            window.painted_quads().iter().map(|q| (q.bounds.origin.x.0 / scale, q.bounds.origin.y.0 / scale, q.background)).collect()
        });
        quads.sort_by(|a, b| (a.0, a.1).partial_cmp(&(b.0, b.1)).unwrap());
        quads
    }

    #[gpui::test]
    fn a_view_inside_one_that_slid_draws_alone_where_it_now_is(cx: &mut gpui::TestAppContext) {
        let (view, slider, child, cx) = slides(cx);
        let renders = |v: &Entity<Counted>, cx: &mut gpui::VisualTestContext| v.read_with(cx, |v, _| v.renders);
        let before = renders(&slider, cx);
        rest(&view, cx, |v| v.left = 70.);
        rest(&view, cx, |v| v.left = 20.);
        for color in [gpui::green(), gpui::yellow()] {
            child.update(cx, |c, cx| {
                c.color = color;
                cx.notify();
            });
            cx.run_until_parked();
            assert_eq!(quads(cx), [(20., 50., gpui::blue().into()), (20., 60., color.into())]);
        }
        assert_eq!(renders(&slider, cx), before, "what holds it was drawn again");
        // Its hit areas moved with it.
        let rows = child.read_with(cx, |c, _| c.rows.clone());
        let built = rows.get();
        cx.simulate_mouse_move(gpui::point(px(25.), px(65.)), None, gpui::Modifiers::default());
        cx.run_until_parked();
        assert!(rows.get() > built, "the row was not hovered where it is");
        // It slides on from there, then back to rest.
        cx.simulate_mouse_move(gpui::point(px(300.), px(300.)), None, gpui::Modifiers::default());
        cx.run_until_parked();
        rest(&view, cx, |v| v.left = 100.);
        assert_eq!(quads(cx), [(100., 50., gpui::blue().into()), (100., 60., gpui::yellow().into())]);
    }

    #[gpui::test]
    fn a_view_that_grows_and_fades_shows_one_drawing(cx: &mut gpui::TestAppContext) {
        let (view, slider, child, cx) = slides(cx);
        let count = |cx: &mut gpui::VisualTestContext| [&slider, &child].map(|v| v.read_with(cx, |v, _| (v.renders, v.rows.get())));
        let whole = |cx: &mut gpui::VisualTestContext| -> Vec<_> {
            cx.update(|window, _| window.painted_quads().iter().map(|q| (q.bounds, q.background, q.content_mask)).collect())
        };
        let (before, at_rest) = (count(cx), whole(cx));
        let looks = [[1., 40., 0.001], [1., 12.3, 0.4], [0.5, 0., 0.7], [0.92, 3.25, 1.], [1., 0., 1.]];
        let mut shown = Vec::new();
        for look in looks {
            rest(&view, cx, |v| v.look = look);
            shown.push(whole(cx));
        }
        assert_eq!(count(cx), before, "it was drawn again");
        assert_eq!(shown[4], at_rest);
        // Drawn afresh under each look, it is the same.
        for (look, shown) in looks.into_iter().zip(shown) {
            rest(&view, cx, |v| v.look = look);
            view.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            assert_eq!(whole(cx), shown, "{look:?}");
        }
        assert_ne!(count(cx), before);
        // Half size about its middle, half gone.
        rest(&view, cx, |v| v.look = [0.5, 10., 0.5]);
        let half = quads(cx);
        assert_eq!((half[0].0, half[0].1), (115., 75.));
        assert_eq!(half[0].2, gpui::Background::from(gpui::blue()).opacity(0.5));
        // What changed in it is drawn there, and still under its look.
        child.update(cx, |c, cx| {
            c.color = gpui::green();
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(quads(cx)[1].2, gpui::Background::from(gpui::green()).opacity(0.5));
    }

    /// A row of its own beside a cached view, drawn under `look` without a view that slides.
    struct Grows {
        look: [f32; 3],
        rows: std::rc::Rc<std::cell::Cell<u32>>,
    }

    impl Render for Grows {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let rows = self.rows.clone();
            let row = gpui::keyed("row", 0, StyleRefinement::default().w(px(30.)).h(px(10.)), move |_, _| {
                rows.set(rows.get() + 1);
                let lit = div().size(px(6.)).rounded(px(2.)).border_1().border_color(gpui::green()).bg(gpui::red()).opacity(0.5);
                div().id("row").size_full().bg(gpui::blue()).child(lit).into_any_element()
            });
            let [scale, down, fade] = self.look;
            div().size_full().pl(px(100.)).pt(px(50.)).child(gpui::zoom(div().w(px(60.)).h(px(60.)).overflow_hidden().child(row)).scale(scale).shift(0., down).opacity(fade))
        }
    }

    #[gpui::test]
    fn a_row_that_grows_and_fades_is_built_once(cx: &mut gpui::TestAppContext) {
        let rows = std::rc::Rc::new(std::cell::Cell::new(0));
        let theirs = rows.clone();
        let (view, cx) = cx.add_window_view(move |_, _| Grows { look: [1., 0., 1.], rows: theirs });
        cx.update(|window, _| window.cache_root(true));
        let id = view.entity_id();
        let whole = |cx: &mut gpui::VisualTestContext| -> Vec<_> {
            cx.update(|window, _| window.painted_quads().iter().map(|q| (q.bounds, q.background, q.border_color, q.corner_radii, q.content_mask)).collect())
        };
        let at = |look: [f32; 3], cx: &mut gpui::VisualTestContext| {
            view.update(cx, |v, _| v.look = look);
            cx.update(|window, _| window.rerender_soon(id));
            cx.run_until_parked();
        };
        at([1., 0., 1.], cx);
        let (built, at_rest) = (rows.get(), whole(cx));
        let looks = [[1., 40., 0.001], [0.5, 0., 0.7], [0.92, 3.25, 0.4], [1., 0., 1.]];
        let shown = looks.map(|look| {
            at(look, cx);
            whole(cx)
        });
        assert_eq!(rows.get(), built, "it was built again");
        assert_eq!(shown[3], at_rest);
        for (look, shown) in looks.into_iter().zip(shown) {
            at(look, cx);
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
            assert_eq!(whole(cx), shown, "{look:?}");
        }
        assert!(rows.get() > built);
    }

    #[gpui::test]
    fn a_view_on_its_way_out_takes_no_input(cx: &mut gpui::TestAppContext) {
        let (view, _, _, cx) = slides(cx);
        let hit = |cx: &mut gpui::VisualTestContext| {
            let away = quads(cx);
            cx.simulate_mouse_move(gpui::point(px(105.), px(65.)), None, gpui::Modifiers::default());
            cx.run_until_parked();
            let over = quads(cx);
            cx.simulate_mouse_move(gpui::point(px(300.), px(300.)), None, gpui::Modifiers::default());
            cx.run_until_parked();
            over != away
        };
        assert!(hit(cx));
        rest(&view, cx, |v| (v.muted, v.look) = (true, [1., 0., 0.9]));
        assert!(!hit(cx), "a row took the pointer from a drawing made before");
        rest(&view, cx, |v| (v.muted, v.look) = (false, [1., 0., 1.]));
        assert!(hit(cx));
    }

    #[gpui::test]
    fn a_still_view_repeats_its_drawing_then_catches_up(cx: &mut gpui::TestAppContext) {
        let (view, slider, child, cx) = slides(cx);
        let count = |cx: &mut gpui::VisualTestContext| {
            let of = |v: &Counted| (v.renders, v.rows.get());
            (slider.read_with(cx, |v, _| of(v)), child.read_with(cx, |v, _| of(v)))
        };
        let before = count(cx);
        // As the tap that starts a slide does: everything is told to redraw.
        view.update(cx, |v, cx| {
            v.still = true;
            cx.notify();
        });
        cx.run_until_parked();
        for changed in [&slider, &child] {
            changed.update(cx, |v, cx| {
                v.color = gpui::green();
                cx.notify();
            });
            cx.run_until_parked();
        }
        rest(&view, cx, |v| v.left = 40.);
        assert_eq!(count(cx), before);
        assert_eq!(quads(cx), [(40., 50., gpui::blue().into()), (40., 60., gpui::red().into())]);
        rest(&view, cx, |v| v.still = false);
        assert_eq!(quads(cx), [(40., 50., gpui::green().into()), (40., 60., gpui::green().into())]);
        let caught_up = count(cx);
        rest(&view, cx, |v| v.left = 50.);
        assert_eq!(count(cx), caught_up, "it caught up once");
    }

    struct Pair([Entity<Counted>; 2]);

    impl Render for Pair {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let sized = || StyleRefinement::default().w(px(60.)).h(px(60.));
            div().size_full().pl(px(20.)).children(self.0.iter().map(|v| AnyView::from(v.clone()).cached(sized())))
        }
    }

    // Reused along with its parent, a view is not told where the frame put it.
    #[gpui::test]
    fn a_view_carried_in_its_parents_reuse_replays_when_the_parent_next_draws(cx: &mut gpui::TestAppContext) {
        let inner = cx.new(|_| Counted::new(gpui::red(), None));
        let (first, second) = (cx.new(|_| Counted::new(gpui::blue(), Some(inner.clone()))), cx.new(|_| Counted::new(gpui::green(), None)));
        let held = [first.clone(), second.clone()];
        let (view, cx) = cx.add_window_view(move |_, _| Pair(held));
        cx.update(|window, _| window.cache_root(true));
        let id = view.entity_id();
        let root = |cx: &mut gpui::VisualTestContext| {
            cx.update(|window, _| window.rerender_soon(id));
            cx.run_until_parked();
        };
        root(cx);
        let renders = |cx: &mut gpui::VisualTestContext| [&first, &inner, &second].map(|v| v.read_with(cx, |v, _| v.renders));
        let before = renders(cx);
        for (i, color) in [gpui::yellow(), gpui::white(), gpui::black()].into_iter().enumerate() {
            second.update(cx, |v, cx| {
                v.color = color;
                cx.notify();
            });
            cx.run_until_parked();
            root(cx);
            assert_eq!(renders(cx), [before[0], before[1], before[2] + 1 + i as u32]);
            assert_eq!(
                quads(cx),
                [(20., 0., gpui::blue().into()), (20., 10., gpui::red().into()), (20., 60., color.into())]
            );
        }
        // One alone inside a view that was itself carried.
        let before = renders(cx);
        second.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        inner.update(cx, |v, cx| {
            v.color = gpui::green();
            cx.notify();
        });
        cx.run_until_parked();
        root(cx);
        assert_eq!(renders(cx), [before[0], before[1] + 1, before[2] + 1]);
        assert_eq!(
            quads(cx),
            [(20., 0., gpui::blue().into()), (20., 10., gpui::green().into()), (20., 60., gpui::black().into())]
        );
    }

    #[derive(Clone)]
    enum Late {}

    impl gpui::Asset for Late {
        type Source = u8;
        type Output = ();
        fn load(_: u8, cx: &mut gpui::App) -> impl std::future::Future<Output = ()> + Send + 'static {
            cx.background_executor().timer(std::time::Duration::from_secs(1))
        }
    }

    /// Two rows, the first waiting on something still loading.
    struct Rows(std::rc::Rc<std::cell::Cell<[u32; 2]>>);

    impl Render for Rows {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let row = |i: usize| {
                let built = self.0.clone();
                let size = StyleRefinement::default().w(px(50.)).h(px(20.));
                gpui::keyed(("row", i), 0, size, move |window, cx| {
                    let mut n = built.get();
                    n[i] += 1;
                    built.set(n);
                    let ready = i == 1 || window.use_asset::<Late>(&0, cx).is_some();
                    div().size_full().when(ready, |d| d.bg(gpui::red())).into_any_element()
                })
            };
            // Clear of the pointer at the origin: a row under it is rebuilt rather than replayed.
            div().size_full().pl(px(20.)).child(row(0)).child(row(1))
        }
    }

    /// A pane at a place its root moves it to.
    struct Holder {
        rows: Entity<Rows>,
        slides: bool,
        renders: u32,
    }

    impl Render for Holder {
        fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.renders += 1;
            if self.slides {
                window.request_slide_frame();
            }
            div().size_full().child(AnyView::from(self.rows.clone()).cached(StyleRefinement::default().size_full()))
        }
    }

    fn held(cx: &mut gpui::TestAppContext, slides: bool) -> (std::rc::Rc<std::cell::Cell<[u32; 2]>>, Entity<Holder>, &mut gpui::VisualTestContext) {
        let built = std::rc::Rc::new(std::cell::Cell::new([0; 2]));
        let rows = built.clone();
        let (holder, cx) = cx.add_window_view(|_, cx| Holder { rows: cx.new(|_| Rows(rows)), slides, renders: 0 });
        cx.update(|window, _| window.cache_root(true));
        cx.run_until_parked();
        (built, holder, cx)
    }

    #[gpui::test]
    fn only_the_row_waiting_on_a_load_is_built_again_when_it_lands(cx: &mut gpui::TestAppContext) {
        let (built, _, cx) = held(cx, false);
        let red = |cx: &mut gpui::VisualTestContext| cx.update(|window, _| window.painted_quads().len());
        let (before, shown) = (built.get(), red(cx));
        cx.executor().advance_clock(std::time::Duration::from_secs(2));
        cx.run_until_parked();
        assert_eq!(red(cx), shown + 1, "the row still shows without it");
        assert_eq!(built.get(), [before[0] + 1, before[1]]);
    }

    /// A root with a picture of its own beside a pane.
    struct Framed {
        rows: Entity<Rows>,
        rendering: bool,
    }

    impl Render for Framed {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            fn late(which: u8, window: &mut Window, cx: &mut gpui::App) -> bool {
                window.use_asset::<Late>(&which, cx).is_some()
            }
            // A load of this case's own.
            let which = 1 + self.rendering as u8;
            if self.rendering {
                late(which, window, cx);
            }
            let picture = gpui::img(move |window: &mut Window, cx: &mut gpui::App| {
                late(which, window, cx).then(|| {
                    let pixel = image::Frame::new(image::RgbaImage::from_pixel(1, 1, image::Rgba([255; 4])));
                    Ok(std::sync::Arc::new(gpui::RenderImage::new(vec![pixel])))
                })
            });
            div()
                .size_full()
                .child(picture.absolute().right_0().size(px(10.)))
                .child(AnyView::from(self.rows.clone()).cached(StyleRefinement::default().size_full()))
        }
    }

    #[gpui::test]
    fn a_picture_of_the_roots_own_leaves_the_panes_drawing_when_it_lands(cx: &mut gpui::TestAppContext) {
        for rendering in [false, true] {
            let built = std::rc::Rc::new(std::cell::Cell::new([0; 2]));
            let rows = built.clone();
            let (_, cx) = cx.add_window_view(|_, cx| Framed { rows: cx.new(|_| Rows(rows)), rendering });
            cx.update(|window, _| window.cache_root(true));
            cx.run_until_parked();
            let pictures = |cx: &mut gpui::VisualTestContext| cx.update(|window, _| window.painted_images());
            let (before, shown) = (built.get(), pictures(cx));
            cx.executor().advance_clock(std::time::Duration::from_secs(2));
            cx.run_until_parked();
            assert_eq!(pictures(cx), shown + 1);
            assert_eq!(built.get()[1] > before[1], rendering, "only a root that asked while rendering may have passed it on");
        }
    }

    #[gpui::test]
    fn a_root_that_slides_its_panes_leaves_their_drawing(cx: &mut gpui::TestAppContext) {
        let (built, holder, cx) = held(cx, true);
        cx.executor().advance_clock(std::time::Duration::from_secs(2));
        cx.run_until_parked();
        let (before, renders) = (built.get(), holder.read_with(cx, |h, _| h.renders));
        for _ in 0..3 {
            cx.update(|window, cx| window.run_next_frame_callbacks(cx));
            cx.run_until_parked();
        }
        assert!(holder.read_with(cx, |h, _| h.renders) >= renders + 3, "a slide asks for its next frame");
        assert_eq!(built.get(), before);
        holder.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        assert_ne!(built.get(), before, "a change of the root still reaches them");
    }

    #[gpui::test]
    fn rows_whose_pane_sat_out_frames_replay_when_it_next_draws(cx: &mut gpui::TestAppContext) {
        let (built, holder, cx) = held(cx, true);
        cx.executor().advance_clock(std::time::Duration::from_secs(2));
        cx.run_until_parked();
        cx.update(|window, cx| window.run_next_frame_callbacks(cx));
        cx.run_until_parked();
        let before = built.get();
        holder.update(cx, |h, cx| {
            h.slides = false;
            cx.notify_motion(h.rows.entity_id());
        });
        cx.run_until_parked();
        assert_eq!(built.get(), before);
        holder.update(cx, |h, cx| h.rows.update(cx, |_, cx| cx.notify()));
        cx.run_until_parked();
        assert_eq!(built.get(), [before[0] + 1, before[1] + 1], "a change of their data still reaches them");
    }

    /// A row whose time label holds for a minute, beside one with none.
    struct Aging([std::rc::Rc<std::cell::Cell<u32>>; 2]);

    impl Render for Aging {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let row = |i: usize| {
                let built = self.0[i].clone();
                gpui::keyed(("row", i), 0, StyleRefinement::default().w(px(50.)).h(px(20.)), move |_, _| {
                    built.set(built.get() + 1);
                    if i == 0 {
                        gpui::keyed_for(std::time::Duration::from_secs(60));
                    }
                    div().size_full().into_any_element()
                })
            };
            div().size_full().pl(px(20.)).child(row(0)).child(row(1))
        }
    }

    #[gpui::test]
    fn a_row_with_a_time_label_is_built_again_only_when_it_is_due(cx: &mut gpui::TestAppContext) {
        let built = [0; 2].map(|_| std::rc::Rc::new(std::cell::Cell::new(0)));
        let rows = built.clone();
        let (view, cx) = cx.add_window_view(|_, _| Aging(rows));
        cx.update(|window, _| window.cache_root(true));
        cx.run_until_parked();
        let counts = || [built[0].get(), built[1].get()];
        let start = counts();
        let scroll = |cx: &mut gpui::VisualTestContext| {
            view.update(cx, |_, cx| {
                let id = cx.entity_id();
                cx.notify_motion(id);
            });
            cx.run_until_parked();
        };
        for _ in 0..3 {
            cx.executor().advance_clock(std::time::Duration::from_secs(15));
            scroll(cx);
        }
        assert_eq!(counts(), start, "it still holds");
        // Nothing asks for a frame: the label is due.
        cx.executor().advance_clock(std::time::Duration::from_secs(16));
        cx.run_until_parked();
        assert_eq!(counts(), [start[0] + 1, start[1]]);
        cx.executor().advance_clock(std::time::Duration::from_secs(61));
        cx.run_until_parked();
        assert_eq!(counts(), [start[0] + 2, start[1]], "and again a minute on");
    }

    /// A row that tells where it is, in a pane that slides in from the right.
    struct Told {
        built: std::rc::Rc<std::cell::Cell<u32>>,
        at: std::rc::Rc<std::cell::Cell<f32>>,
        top: f32,
    }

    impl Render for Told {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (built, at) = (self.built.clone(), self.at.clone());
            let row = gpui::keyed("row", 0, StyleRefinement::default().w(px(50.)).h(px(20.)), move |_, _| {
                built.set(built.get() + 1);
                let at = at.clone();
                gpui::canvas(
                    move |bounds, window, _| {
                        let at = at.clone();
                        window.place(bounds, std::rc::Rc::new(move |b| at.set(f32::from(b.origin.x) + f32::from(b.origin.y))));
                    },
                    |_, _, _, _| {},
                )
                .size_full()
                .bg(gpui::red())
                .into_any_element()
            });
            div().size_full().child(div().absolute().left(px(20.)).top(px(self.top)).child(row))
        }
    }

    struct Arriving {
        told: Entity<Told>,
        left: f32,
    }

    impl Render for Arriving {
        fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            if self.left > 0. {
                self.left -= 100.;
                window.request_slide_frame();
            }
            let pane = AnyView::from(self.told.clone()).cached(StyleRefinement::default().w(px(100.)).h(px(100.))).slides();
            div().size_full().child(div().absolute().left(px(self.left)).child(pane))
        }
    }

    #[gpui::test]
    fn a_row_carried_in_by_a_sliding_pane_replays_from_where_it_landed(cx: &mut gpui::TestAppContext) {
        let (built, at) = (std::rc::Rc::new(std::cell::Cell::new(0)), std::rc::Rc::new(std::cell::Cell::new(0.)));
        let (rows, told) = (built.clone(), at.clone());
        let (view, cx) = cx.add_window_view(|_, cx| Arriving { told: cx.new(|_| Told { built: rows, at: told, top: 0. }), left: 0. });
        cx.update(|window, _| window.cache_root(true));
        view.update(cx, |v, cx| {
            v.left = 500.;
            cx.notify();
        });
        for _ in 0..7 {
            cx.run_until_parked();
            cx.update(|window, cx| window.run_next_frame_callbacks(cx));
        }
        cx.run_until_parked();
        let before = built.get();
        view.update(cx, |v, cx| {
            assert_eq!(v.left, 0.);
            v.told.update(cx, |t, cx| {
                t.top = 30.;
                let id = cx.entity_id();
                cx.notify_motion(id);
            });
        });
        cx.run_until_parked();
        assert_eq!(built.get(), before, "the row was rebuilt, not replayed");
        assert_eq!(at.get(), 50.);
        let red = cx.update(|window, _| window.painted_quads().iter().map(|q| (q.bounds.origin.x.0, q.bounds.origin.y.0)).collect::<Vec<_>>());
        let scale = cx.update(|window, _| window.scale_factor());
        assert_eq!(red, [(20. * scale, 30. * scale)]);
    }

    /// Twenty rows in a scroller: how often one was built, and how often one was hovered.
    struct Fingered(std::rc::Rc<std::cell::Cell<[u32; 2]>>);

    impl Render for Fingered {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().id("list").size(px(100.)).overflow_y_scroll().children((0..20usize).map(|i| {
                let seen = self.0.clone();
                let size = StyleRefinement::default().w(px(100.)).h(px(20.)).flex_shrink_0();
                gpui::keyed(("row", i), 0, size, move |_, _| {
                    let add = |k: usize| {
                        let mut n = seen.get();
                        n[k] += 1;
                        seen.set(n);
                    };
                    add(0);
                    let seen = seen.clone();
                    let row = div().id("in").size_full().on_hover(move |on, _, _| {
                        if *on {
                            let mut n = seen.get();
                            n[1] += 1;
                            seen.set(n);
                        }
                    });
                    row.into_any_element()
                })
            }))
        }
    }

    #[gpui::test]
    fn rows_that_glide_under_a_scrolling_finger_are_neither_hovered_nor_built(cx: &mut gpui::TestAppContext) {
        let seen = std::rc::Rc::new(std::cell::Cell::new([0u32; 2]));
        let (_, cx) = cx.add_window_view(|window, _| {
            window.cache_root(true);
            Fingered(seen.clone())
        });
        cx.run_until_parked();
        let mut finger = |phase, y: f32| {
            cx.simulate_event(gpui::TouchEvent {
                id: gpui::TouchId(1),
                phase,
                position: gpui::point(px(50.), px(y)),
                predicted_position: None,
                force: None,
                time: None,
            });
            cx.run_until_parked();
        };
        finger(gpui::TouchPhase::Started, 90.);
        finger(gpui::TouchPhase::Moved, 70.);
        seen.take();
        for y in 1..=10 {
            finger(gpui::TouchPhase::Moved, 70. - 4. * y as f32);
        }
        let [built, hovered] = seen.take();
        assert_eq!(hovered, 0, "rows were told a finger hovers them");
        assert!(built <= 3, "only the rows scrolled into view are built, not {built}");
    }

    struct Pressable(std::rc::Rc<std::cell::RefCell<Vec<(u8, bool)>>>);

    impl Render for Pressable {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (pressed, clicked) = (self.0.clone(), self.0.clone());
            div().size_full().child(
                div()
                    .id("row")
                    .size(px(40.))
                    .on_press(move |window, _| pressed.borrow_mut().push((b'p', window.touch_may_tap())))
                    .on_click(move |_, _, _| clicked.borrow_mut().push((b'c', false))),
            )
        }
    }

    #[gpui::test]
    fn a_press_is_heard_before_the_tap_or_click_it_may_become(cx: &mut gpui::TestAppContext) {
        let heard = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let (_, cx) = cx.add_window_view(|_, _| Pressable(heard.clone()));
        cx.run_until_parked();
        let finger = |cx: &mut gpui::VisualTestContext, phase, y: f32| {
            let position = gpui::point(px(20.), px(y));
            cx.simulate_event(gpui::TouchEvent { id: gpui::TouchId(1), phase, position, ..Default::default() });
        };
        finger(cx, gpui::TouchPhase::Started, 20.);
        assert_eq!(*heard.borrow(), [(b'p', true)], "heard as the finger lands");
        finger(cx, gpui::TouchPhase::Ended, 20.);
        assert_eq!(heard.borrow().last(), Some(&(b'c', false)));

        heard.borrow_mut().clear();
        finger(cx, gpui::TouchPhase::Started, 20.);
        finger(cx, gpui::TouchPhase::Moved, 90.);
        assert!(!cx.update(|window, _| window.touch_may_tap()), "it scrolls");
        finger(cx, gpui::TouchPhase::Ended, 90.);
        assert_eq!(*heard.borrow(), [(b'p', true)]);

        heard.borrow_mut().clear();
        cx.simulate_mouse_down(gpui::point(px(90.), px(90.)), gpui::MouseButton::Left, Default::default());
        cx.simulate_mouse_up(gpui::point(px(90.), px(90.)), gpui::MouseButton::Left, Default::default());
        assert!(heard.borrow().is_empty(), "a press elsewhere");
        cx.simulate_mouse_down(gpui::point(px(20.), px(20.)), gpui::MouseButton::Left, Default::default());
        assert_eq!(*heard.borrow(), [(b'p', false)]);
    }

    /// Two boxes side by side with bare window around them, and who heard which event.
    #[derive(Clone, Default)]
    struct Heard {
        /// Hover listeners called, move listeners called, presses heard.
        calls: std::rc::Rc<std::cell::Cell<[u32; 3]>>,
        /// Whether each box says the pointer is on it.
        on: std::rc::Rc<std::cell::Cell<[bool; 2]>>,
        /// Nothing in the window hears every move, wherever it is.
        no_reader: bool,
        /// The first box follows the pointer over it.
        followed: bool,
    }

    impl Heard {
        fn bump(&self, at: usize) {
            let mut calls = self.calls.get();
            calls[at] += 1;
            self.calls.set(calls);
        }
    }

    impl Render for Heard {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (a, b, c) = (self.clone(), self.clone(), self.clone());
            let (no_reader, d) = (self.no_reader, self.clone());
            let boxed = |i: usize| {
                let on = self.on.clone();
                let d = d.clone();
                div().when(i == 0 && self.followed, |b| b.on_mouse_move(move |_, _, _| d.bump(1))).id(i).absolute().left(px(20. + 40. * i as f32)).top(px(20.)).size(px(20.)).hover(|s| s.bg(gpui::red())).on_hover(move |over, _, _| {
                    let mut now = on.get();
                    now[i] = *over;
                    on.set(now);
                })
            };
            let ears = gpui::canvas(
                |_, _, _| {},
                move |_, _, window, _| {
                    window.on_hover_change(move |_, phase, _, _| if phase.bubble() { a.bump(0) });
                    if !no_reader {
                        window.on_mouse_event(move |_: &gpui::MouseMoveEvent, phase, _, _| if phase.bubble() { b.bump(1) });
                    }
                    window.on_mouse_event(move |_: &gpui::MouseDownEvent, phase, _, _| if phase.bubble() { c.bump(2) });
                },
            );
            div().size_full().child(ears).child(boxed(0)).child(boxed(1))
        }
    }

    #[gpui::test]
    fn a_move_over_nothing_new_passes_hover_listeners_by(cx: &mut gpui::TestAppContext) {
        let heard = Heard::default();
        let held = heard.clone();
        let (_, cx) = cx.add_window_view(|_, _| held);
        cx.run_until_parked();
        let mut to = |x: f32, y: f32| {
            cx.simulate_mouse_move(gpui::point(px(x), px(y)), None, gpui::Modifiers::default());
            heard.calls.take()
        };
        to(5., 5.);
        assert_eq!(to(6., 5.), [0, 1, 0], "the same bare window: only who reads the position");
        assert_eq!(to(7., 6.), [0, 1, 0]);
        assert_eq!(to(25., 25.), [1, 1, 0], "onto a box");
        assert!(heard.on.get()[0]);
        to(26., 25.);
        assert_eq!(to(27., 25.), [0, 1, 0], "within it");
        assert_eq!(to(5., 5.)[0], 1, "off it again");
        assert!(!heard.on.get()[0]);
        to(6., 5.);
        cx.simulate_mouse_down(gpui::point(px(6.), px(5.)), gpui::MouseButton::Left, gpui::Modifiers::default());
        cx.simulate_mouse_up(gpui::point(px(6.), px(5.)), gpui::MouseButton::Left, gpui::Modifiers::default());
        assert_eq!(heard.calls.take()[2], 1);
        cx.simulate_mouse_move(gpui::point(px(7.), px(5.)), None, gpui::Modifiers::default());
        assert_eq!(heard.calls.take()[0], 1, "a press may have changed what hover means");
    }

    #[gpui::test]
    fn hover_follows_the_pointer_through_presses_exits_and_redraws(cx: &mut gpui::TestAppContext) {
        hover_follows(Heard::default(), false, cx);
    }

    #[gpui::test]
    fn hover_follows_the_pointer_in_a_root_that_reuses_its_drawing(cx: &mut gpui::TestAppContext) {
        hover_follows(Heard::default(), true, cx);
    }

    #[gpui::test]
    fn hover_follows_a_pointer_that_is_quiet_where_it_dwells(cx: &mut gpui::TestAppContext) {
        let quiet = hover_follows(Heard { no_reader: true, ..Default::default() }, true, cx);
        assert!(quiet > 100, "it was quiet at the end of {quiet} dwells of 600");
    }

    /// Whether each box says what is so of a pointer that jumps about, and how often it went quiet.
    fn hover_follows(heard: Heard, cached: bool, cx: &mut gpui::TestAppContext) -> u32 {
        let mut quiet = 0;
        let held = heard.clone();
        let (view, cx) = cx.add_window_view(|window, _| {
            window.cache_root(cached);
            held
        });
        cx.run_until_parked();
        let none = gpui::Modifiers::default();
        let lit = |cx: &mut gpui::VisualTestContext| cx.update(|window, _| window.painted_quads().iter().filter(|q| q.background == gpui::red().into()).count());
        let mut seed = 7u32;
        let mut roll = |n: u32| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 16) % n
        };
        for step in 0..600 {
            let at = gpui::point(px(roll(100) as f32), px(10. + roll(40) as f32));
            match roll(8) {
                0 => {
                    cx.simulate_mouse_down(at, gpui::MouseButton::Left, none);
                    cx.simulate_mouse_up(at, gpui::MouseButton::Left, none);
                }
                1 => cx.simulate_event(gpui::MouseExitEvent { position: gpui::point(px(-3.), px(9.)), pressed_button: None, modifiers: none }),
                2 => view.update(cx, |_, cx| cx.notify()),
                3 => {
                    cx.simulate_keystrokes("a");
                    assert_eq!(lit(cx), 0, "step {step}: nothing is hovered while typing");
                }
                _ => {}
            }
            cx.simulate_mouse_move(at, None, none);
            let over = |i: f32| (20. + 40. * i..40. + 40. * i).contains(&f32::from(at.x)) && (20. ..40.).contains(&f32::from(at.y));
            assert_eq!(heard.on.get(), [over(0.), over(1.)], "step {step} at {at:?}");
            assert_eq!(lit(cx), usize::from(over(0.) || over(1.)), "drawn, step {step} at {at:?}");
            for i in 0..roll(20) {
                cx.simulate_mouse_move(at + gpui::point(px(0.1 * (i % 5) as f32), px(0.)), None, none);
            }
            assert_eq!(heard.on.get(), [over(0.), over(1.)], "dwelling after step {step} at {at:?}");
            quiet += cx.update(|window, _| window.quiet_pointer_area().is_some()) as u32;
        }
        quiet
    }

    #[gpui::test]
    fn a_pointer_over_a_dead_area_goes_quiet_until_it_leaves_or_something_changes(cx: &mut gpui::TestAppContext) {
        let none = gpui::Modifiers::default();
        let heard = Heard { no_reader: true, followed: true, ..Default::default() };
        let held = heard.clone();
        let (view, cx) = cx.add_window_view(|_, _| held);
        cx.run_until_parked();
        let circle = |cx: &mut gpui::VisualTestContext, x: f32, y: f32| {
            for i in 0..12 {
                cx.simulate_mouse_move(gpui::point(px(x + (i % 3) as f32), px(y)), None, none);
            }
            cx.update(|window, _| window.quiet_pointer_area())
        };
        let area = circle(cx, 100., 30.).expect("nothing here hears a move");
        assert_eq!(area.left(), px(80.), "it ends where the second box does");
        assert_eq!(area.top(), px(0.), "and else at the window's edge");

        cx.simulate_mouse_move(gpui::point(px(90.), px(30.)), None, none);
        cx.update(|window, _| assert_eq!(window.mouse_position().x, px(90.), "asked, it still knows where the pointer is"));
        cx.simulate_mouse_move(gpui::point(px(70.), px(30.)), None, none);
        assert!(heard.on.get()[1], "the first move onto a box is heard");
        cx.update(|window, _| assert!(window.quiet_pointer_area().is_none()));

        assert!(circle(cx, 100., 30.).is_some());
        view.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        cx.update(|window, _| assert!(window.quiet_pointer_area().is_none(), "a frame may move what lies there"));

        assert!(circle(cx, 100., 30.).is_some());
        cx.simulate_mouse_down(gpui::point(px(100.), px(30.)), gpui::MouseButton::Left, none);
        cx.update(|window, _| assert!(window.quiet_pointer_area().is_none(), "a drag may follow a press"));
        cx.simulate_mouse_up(gpui::point(px(100.), px(30.)), gpui::MouseButton::Left, none);

        let mut looked = |x: f32, cx: &mut gpui::VisualTestContext| {
            cx.move_pointer_unheard(gpui::point(px(x), px(30.)));
            cx.executor().advance_clock(std::time::Duration::from_millis(1001));
            cx.run_until_parked();
            cx.update(|window, _| window.quiet_pointer_area().is_some())
        };
        assert!(circle(cx, 100., 30.).is_some());
        assert!(looked(110., cx) && looked(120., cx), "it stays quiet while the pointer moves about in there");
        assert!(!looked(120., cx), "a pointer at rest needs no watching");
        assert!(circle(cx, 100., 30.).is_some());
        assert!(!looked(70., cx), "a platform that did not say it left is found out");
        assert!(heard.on.get()[1], "and what it left for hears of it");
        assert!(circle(cx, 100., 30.).is_some());
        assert_eq!((0..40).take_while(|i| looked(110. + (i % 2) as f32, cx)).count(), 29, "it counts as input again in time");

        heard.calls.take();
        assert!(circle(cx, 25., 30.).is_none(), "a box that follows the pointer hears all of it");
        assert_eq!(heard.calls.take()[1], 12);
    }

    /// A tall row, half of it cut off by a header's worth of clip, in a pane that slides in.
    struct Cut {
        row: Row,
        /// How much of the pane, from its foot, shows the row.
        open: f32,
    }

    #[derive(Clone, Default)]
    struct Row {
        built: std::rc::Rc<std::cell::Cell<u32>>,
        presses: std::rc::Rc<std::cell::Cell<u32>>,
    }

    impl Render for Cut {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let Row { built, presses } = self.row.clone();
            let row = gpui::keyed("row", 0, StyleRefinement::default().size(px(100.)), move |_, _| {
                built.set(built.get() + 1);
                let presses = presses.clone();
                div().id("in").size_full().bg(gpui::red()).on_mouse_down(gpui::MouseButton::Left, move |_, _, _| presses.set(presses.get() + 1)).into_any_element()
            });
            let list = div().absolute().bottom_0().w(px(100.)).h(px(self.open)).overflow_hidden();
            div().size_full().relative().child(list.child(div().absolute().bottom_0().child(row)))
        }
    }

    struct CutSlide {
        cut: Entity<Cut>,
        left: f32,
    }

    impl Render for CutSlide {
        fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            if self.left > 0. {
                self.left -= 100.;
                window.request_slide_frame();
            }
            let pane = AnyView::from(self.cut.clone()).cached(StyleRefinement::default().w(px(100.)).h(px(100.))).slides();
            div().size_full().child(div().absolute().left(px(self.left)).child(pane))
        }
    }

    fn cut(cx: &mut gpui::TestAppContext) -> (Row, Entity<CutSlide>, &mut gpui::VisualTestContext) {
        let row = Row::default();
        let held = row.clone();
        let (view, cx) = cx.add_window_view(|_, cx| CutSlide { cut: cx.new(|_| Cut { row: held, open: 50. }), left: 0. });
        cx.update(|window, _| window.cache_root(true));
        cx.simulate_mouse_move(gpui::point(px(300.), px(300.)), None, gpui::Modifiers::default());
        cx.run_until_parked();
        (row, view, cx)
    }

    #[gpui::test]
    fn what_a_clip_hides_of_a_row_takes_no_press_once_its_pane_has_slid(cx: &mut gpui::TestAppContext) {
        let (row, view, cx) = cut(cx);
        view.update(cx, |v, cx| {
            v.left = 300.;
            cx.notify();
        });
        for _ in 0..5 {
            cx.run_until_parked();
            cx.update(|window, cx| window.run_next_frame_callbacks(cx));
        }
        cx.run_until_parked();
        assert_eq!(view.read_with(cx, |v, _| v.left), 0.);
        cx.simulate_click(gpui::point(px(50.), px(20.)), gpui::Modifiers::default());
        assert_eq!(row.presses.get(), 0, "the hidden half was pressed");
        cx.simulate_click(gpui::point(px(50.), px(70.)), gpui::Modifiers::default());
        assert_eq!(row.presses.get(), 1);
    }

    #[gpui::test]
    fn a_row_replays_under_a_clip_that_opens(cx: &mut gpui::TestAppContext) {
        let (row, view, cx) = cut(cx);
        // Built once more for the pointer that left it.
        view.update(cx, |v, cx| cx.notify_motion(v.cut.entity_id()));
        cx.run_until_parked();
        let before = row.built.get();
        for open in [60., 75., 90.] {
            view.update(cx, |v, cx| {
                v.cut.update(cx, |cut, cx| {
                    cut.open = open;
                    let id = cx.entity_id();
                    cx.notify_motion(id);
                })
            });
            cx.run_until_parked();
            let (scale, shown) = cx.update(|window, _| {
                let quads = window.painted_quads();
                let red = quads.iter().map(|q| q.bounds.intersect(&q.content_mask.bounds).size.height.0).collect::<Vec<_>>();
                (window.scale_factor(), red)
            });
            assert_eq!(shown, [open * scale]);
        }
        assert_eq!(row.built.get(), before, "the row was rebuilt, not replayed");
        cx.simulate_click(gpui::point(px(50.), px(20.)), gpui::Modifiers::default());
        assert_eq!(row.presses.get(), 1, "what the clip opened takes presses");
        cx.simulate_click(gpui::point(px(50.), px(5.)), gpui::Modifiers::default());
        assert_eq!(row.presses.get(), 1);
    }

    /// A pane that notes the pointer over it.
    struct Lit(std::rc::Rc<std::cell::Cell<bool>>);

    impl Render for Lit {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let lit = self.0.clone();
            div().id("lit").size_full().on_hover(move |on, _, _| lit.set(*on))
        }
    }

    struct Slider {
        lit: Entity<Lit>,
        left: f32,
    }

    impl Render for Slider {
        fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            if self.left > 0. {
                self.left -= 100.;
                window.request_slide_frame();
            }
            let pane = AnyView::from(self.lit.clone()).cached(StyleRefinement::default().w(px(100.)).h(px(100.))).slides();
            div().size_full().child(div().absolute().left(px(self.left)).child(pane))
        }
    }

    #[gpui::test]
    fn a_pane_that_slides_under_a_still_pointer_is_lit_where_it_stops(cx: &mut gpui::TestAppContext) {
        let lit = std::rc::Rc::new(std::cell::Cell::new(false));
        let noted = lit.clone();
        let (view, cx) = cx.add_window_view(|_, cx| Slider { lit: cx.new(|_| Lit(noted)), left: 0. });
        cx.update(|window, _| window.cache_root(true));
        view.update(cx, |v, cx| {
            v.left = 500.;
            cx.notify();
        });
        cx.simulate_mouse_move(gpui::point(px(50.), px(50.)), None, gpui::Modifiers::default());
        cx.run_until_parked();
        assert!(!lit.get());
        for _ in 0..7 {
            cx.update(|window, cx| window.run_next_frame_callbacks(cx));
            cx.run_until_parked();
        }
        assert_eq!(view.read_with(cx, |v, _| v.left), 0.);
        assert!(lit.get());
    }

    /// A spinner on a window-wide background, in a row that moves.
    struct Turning {
        top: f32,
        built: std::rc::Rc<std::cell::Cell<u32>>,
    }

    impl Render for Turning {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let built = self.built.clone();
            let row = StyleRefinement::default().w(px(100.)).h(px(40.));
            let row = gpui::keyed("row", 0, row, move |_, _| {
                built.set(built.get() + 1);
                let ring = crate::attachments::spinner(20., 2., 1., 0.3, gpui::white(), gpui::black());
                div().size_full().child(ring).into_any_element()
            });
            div().size_full().bg(gpui::blue()).pl(px(20.)).child(div().relative().top(px(self.top)).child(row))
        }
    }

    // A turning spinner presents the frame again; it must not build, lay out or paint one.
    #[gpui::test]
    fn a_spinner_turns_without_a_redraw_and_follows_its_row(cx: &mut gpui::TestAppContext) {
        let built = std::rc::Rc::new(std::cell::Cell::new(0));
        let builds = built.clone();
        let (view, cx) = cx.add_window_view(|_, _| Turning { top: 0., built });
        cx.update(|window, _| {
            window.cache_root(true);
            window.activate_window();
        });
        let ring = |cx: &mut gpui::VisualTestContext| {
            cx.update(|window, _| {
                let path = &window.rendered_scene().paths[0];
                (path.bounds.origin.y.0, path.vertices.iter().map(|v| (v.xy_position.x.0, v.xy_position.y.0)).collect::<Vec<_>>())
            })
        };
        let turn = |cx: &mut gpui::VisualTestContext| {
            std::thread::sleep(std::time::Duration::from_millis(40));
            cx.update(|window, cx| window.run_next_frame_callbacks(cx));
        };
        let motion = |cx: &mut gpui::VisualTestContext, top: f32| {
            view.update(cx, |view, cx| {
                view.top = top;
                let id = cx.entity_id();
                cx.notify_motion(id);
            });
            cx.run_until_parked();
        };
        motion(cx, 0.);
        motion(cx, 0.);
        let (before, first) = (builds.get(), ring(cx));
        for _ in 0..2 {
            let still = ring(cx);
            turn(cx);
            assert_ne!(ring(cx).1, still.1, "the spinner stopped");
        }
        assert_eq!(builds.get(), before);
        let kept = gpui::redraw_census::kept_take(8);
        assert!(kept.contains("present: live path window.rs:"), "the log can't say a spinner kept the window drawing: {kept}");
        motion(cx, 50.);
        turn(cx);
        let (y, points) = ring(cx);
        assert_eq!(builds.get(), before, "the row was rebuilt, not replayed");
        assert!(y > first.0, "the spinner stayed behind its row");
        // Its triangles reach a little past the ring, for the edge to fade.
        assert!(points.iter().all(|p| p.1 >= y - 2.), "the turned ring was drawn where its row used to be");
    }

    // A window nobody is at presents nothing for a spinner, which picks its turn up on the way back.
    #[gpui::test]
    fn a_spinner_rests_while_the_window_is_in_the_background(cx: &mut gpui::TestAppContext) {
        let (_, cx) = cx.add_window_view(|_, _| Turning { top: 0., built: Default::default() });
        cx.update(|window, _| {
            window.cache_root(true);
            window.activate_window();
        });
        cx.run_until_parked();
        let turns = |cx: &mut gpui::VisualTestContext| {
            let ring = |cx: &mut gpui::VisualTestContext| {
                cx.update(|window, _| window.rendered_scene().paths[0].vertices.iter().map(|v| (v.xy_position.x.0, v.xy_position.y.0)).collect::<Vec<_>>())
            };
            let step = |cx: &mut gpui::VisualTestContext| cx.update(|window, cx| window.run_next_frame_callbacks(cx));
            step(cx);
            let still = ring(cx);
            std::thread::sleep(std::time::Duration::from_millis(40));
            step(cx);
            ring(cx) != still
        };
        assert!(turns(cx));
        cx.deactivate_window();
        cx.run_until_parked();
        assert!(!turns(cx), "the spinner kept a background window presenting");
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        assert!(turns(cx), "the spinner stayed stopped");
    }

    struct Fills(fn() -> gpui::Div);

    impl Render for Fills {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().bg(gpui::blue()).child((self.0)())
        }
    }

    #[gpui::test]
    fn a_window_wide_background_is_the_clear_not_a_quad(cx: &mut gpui::TestAppContext) {
        let shown = |cx: &mut gpui::TestAppContext, fills: fn() -> gpui::Div| {
            let window = cx.add_window(|_, _| Fills(fills));
            cx.run_until_parked();
            window.update(cx, |_, window, _| (window.rendered_scene().base, window.painted_quads().len())).unwrap()
        };
        assert_eq!(shown(cx, div), (Some(gpui::blue()), 0));
        assert_eq!(shown(cx, || div().size(px(50.)).bg(gpui::red())), (Some(gpui::blue()), 1));
    }

    #[gpui::test]
    fn only_quads_no_corner_or_fade_reaches_take_the_plain_shader(cx: &mut gpui::TestAppContext) {
        use gpui::Shading::*;
        let kinds = |cx: &mut gpui::TestAppContext, fills: fn() -> gpui::Div| {
            let window = cx.add_window(|_, _| Fills(fills));
            cx.run_until_parked();
            window
                .update(cx, |_, window, _| {
                    let scene = window.rendered_scene();
                    scene.quad_runs(0..scene.quads.len()).iter().map(|(shading, _)| *shading).collect::<Vec<_>>()
                })
                .unwrap()
        };
        fn fill(color: gpui::Hsla) -> gpui::Div {
            div().size(px(200.)).flex_shrink_0().bg(color)
        }
        fn clip(inset: f32) -> gpui::Div {
            div().size(px(300.)).flex_shrink_0().rounded(px(8.)).overflow_hidden().p(px(inset)).child(fill(gpui::red()))
        }
        assert_eq!(kinds(cx, || fill(gpui::red())), [Opaque]);
        assert_eq!(kinds(cx, || fill(gpui::red().opacity(0.5))), [Opaque], "one colour on another");
        fn glow() -> gpui::Div {
            let stop = gpui::linear_color_stop;
            div().bg(gpui::linear_gradient(0., stop(gpui::red(), 0.), stop(gpui::green(), 1.)))
        }
        assert_eq!(kinds(cx, || glow().child(fill(gpui::red().opacity(0.5)))), [OpaqueGradient, Plain]);
        assert_eq!(kinds(cx, || fill(gpui::red()).rounded(px(4.))), [Opaque, Full], "a flat middle in a rounded rim");
        assert_eq!(kinds(cx, || fill(gpui::red()).border_1().border_color(gpui::white())), [Opaque, Full], "the fill inside its border");
        assert_eq!(kinds(cx, || div().size(px(10.)).bg(gpui::red())), [Full], "too small to be worth a switch");
        assert_eq!(kinds(cx, || clip(0.)), [Opaque, Full], "the clip's corner cuts only its rim");
        assert_eq!(kinds(cx, || clip(20.)), [Opaque]);
    }

    struct Widths(gpui::ListState, std::rc::Rc<std::cell::RefCell<Vec<gpui::Pixels>>>);

    impl Render for Widths {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (rows, seen) = (self.0.clone(), self.1.clone());
            gpui::list(self.0.clone(), move |_, _, _| {
                seen.borrow_mut().push(rows.item_width());
                div().h(px(10.)).w_full().into_any_element()
            })
            .size_full()
            .px(px(5.))
        }
    }

    #[gpui::test]
    fn a_list_knows_its_width_as_it_builds_its_first_rows(cx: &mut gpui::TestAppContext) {
        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let cx = cx.add_empty_window();
        cx.draw(gpui::point(px(0.), px(0.)), gpui::size(px(100.), px(60.)), |_, cx| {
            let state = gpui::ListState::new(3, gpui::ListAlignment::Top, px(10.));
            cx.new(|_| Widths(state, seen.clone())).into_any_element()
        });
        let seen = seen.borrow();
        assert!(!seen.is_empty() && seen.iter().all(|w| *w == px(90.)), "{seen:?}");
    }
}
