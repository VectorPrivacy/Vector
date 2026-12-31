//! Vector Hub's side of the app: opening it, loading its list and icons, and its actions.

use gpui::{AnyElement, Context, FontWeight, Window, prelude::*, px};

use super::{VectorApp, backend};
use crate::composer::{InputChanged, TextInput};
use crate::hub::{Act, Hub};
use crate::t;
use crate::theme::*;

/// The listing the empty Messages pane offers: the official Community.
// i18n-exempt: a listing's name, matched as the Hub sends it
pub const VECTOR_COMMUNITY: &str = "Vector Community";

fn tr_key(id: u64) -> String {
    format!("listing:{id}")
}

impl VectorApp {
    pub(super) fn show_hub(&mut self, query: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        if self.hub.is_none() {
            self.leave_full_panes(cx);
            self.hub_leaving = None;
            let search = cx.new(|cx| TextInput::localised(t::hub_search_placeholder, cx).with_look(search_look(self.is_slim)));
            cx.subscribe_in(&search, window, |app, _, _: &InputChanged, _, cx| {
                if let Some(h) = app.hub.as_mut() {
                    h.details = None;
                    h.shown = 16;
                    h.turn += 1;
                    h.scroll.set_offset(gpui::Point::default());
                }
                cx.notify();
            })
            .detach();
            cx.subscribe_in(&search, window, |app, _, _: &crate::composer::CancelInput, window, cx| {
                app.on_hub(Act::ClearSearch, window, cx);
            })
            .detach();
            let mut h = Hub::new(search, vector_core::clock::now_secs());
            h.slim = self.is_slim;
            h.welcome = self.hub_dot();
            if self.live && h.welcome {
                backend::hub::set_welcomed();
            }
            self.hub_seen = true;
            self.hub = Some(h);
            self.hub_mine();
            self.hub_load(cx);
            crate::pane::notify(&self.panes.rail, cx);
        }
        if let Some(q) = query.filter(|q| !q.is_empty())
            && let Some(h) = self.hub.as_ref()
        {
            h.search.update(cx, |s, cx| s.set_text(&q, cx));
        }
        cx.notify();
    }

    pub(super) fn close_hub(&mut self, cx: &mut Context<Self>) {
        let Some(mut h) = self.hub.take() else { return };
        h.opened = 0;
        h.details = None;
        h.menu = None;
        let at = web_time::Instant::now();
        self.hub_leaving = Some((Box::new(h), at));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(170)).await;
            this.update(cx, |app, cx| {
                if app.hub_leaving.as_ref().is_some_and(|(_, t)| *t == at) {
                    app.hub_leaving = None;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
        crate::pane::notify(&self.panes.rail, cx);
        cx.notify();
    }

    /// The closed Hub over what it reveals, fading out and settling 6px.
    pub(super) fn hub_ghost(&self, width: f32, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (h, at) = self.hub_leaving.as_ref()?;
        let t = at.elapsed().as_secs_f32() / 0.16;
        if t >= 1. || crate::motion::reduced() {
            return None;
        }
        window.request_slide_frame();
        let e = crate::kit::bezier(0., 0., 0.58, 1.)(t);
        let on: crate::hub::OnAct = std::rc::Rc::new(|_, _, _| {});
        let view = crate::hub::view(h, width, None, &|_| None, &on, cx);
        Some(gpui::zoom(view).shift(0., 6. * e).opacity(1. - e).into_any_element())
    }

    /// The rail's first-run dot on Explore, until this account first opens the Hub.
    pub(super) fn hub_dot(&self) -> bool {
        if self.live { !backend::hub::welcomed() } else { !self.hub_seen && std::env::var_os("VECTOR_HUB_WELCOME").is_some() }
    }

    /// Which Communities this account is in, to mark listings Joined.
    fn hub_mine(&mut self) {
        let store = self.store.borrow();
        let Some(h) = self.hub.as_mut() else { return };
        h.mine = store.communities.iter().map(|c| c.community_id.clone()).collect();
        h.mine_names = store.communities.iter().map(|c| c.name.to_lowercase()).collect();
    }

    /// The saved list at once, then the Hub's answer to whether it changed.
    fn hub_load(&mut self, cx: &mut Context<Self>) {
        let Some(h) = self.hub.as_mut() else { return };
        if !self.live {
            let root = self.store.borrow().media_root.join("hub");
            let mut list = self.store.borrow().fixture_hub.clone();
            for l in &mut list {
                l.icon = ["png", "webp"].iter().map(|ext| root.join(format!("{}.{ext}", l.id))).find(|p| p.exists());
            }
            h.listings = list;
            h.saved_at = h.now;
            self.hub_after_list(cx);
            return;
        }
        h.loading = true;
        h.error.clear();
        let cached = backend::run(backend::hub::cached());
        cx.spawn(async move |this, cx| {
            if let Ok((list, at)) = cached.await {
                this.update(cx, |this, cx| {
                    if let Some(h) = this.hub.as_mut()
                        && !list.is_empty()
                    {
                        h.listings = list;
                        h.saved_at = at;
                    }
                    this.hub_after_list(cx);
                })
                .ok();
            }
            let res = backend::run(backend::hub::refresh()).await;
            this.update(cx, |this, cx| {
                let Some(h) = this.hub.as_mut() else { return };
                h.loading = false;
                match res {
                    Ok(Ok(Some(list))) => {
                        h.listings = list;
                        h.saved_at = h.now;
                        h.error.clear();
                    }
                    Ok(Ok(None)) => {
                        h.saved_at = h.now;
                        h.error.clear();
                    }
                    Ok(Err(e)) => h.error = e,
                    Err(_) => {}
                }
                this.hub_after_list(cx);
            })
            .ok();
        })
        .detach();
    }

    /// A new list: fetch missing icons, read their colours, and check descriptions' languages.
    fn hub_after_list(&mut self, cx: &mut Context<Self>) {
        if let Some(h) = self.hub.as_mut() {
            h.similar.clear();
        }
        self.hub_icons(cx);
        self.hub_washes(cx);
        self.hub_text_watch(cx);
        cx.notify();
    }

    fn hub_icons(&mut self, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        let Some(h) = self.hub.as_ref() else { return };
        let todo: Vec<(u64, String)> = h.listings.iter().filter(|l| l.icon.is_none()).filter_map(|l| Some((l.id, l.icon_href()?))).collect();
        if todo.is_empty() {
            return;
        }
        let rx = backend::run(async move {
            let mut got = Vec::new();
            for (id, url) in todo {
                if let Some(p) = backend::hub::icon(url).await {
                    got.push((id, p));
                }
            }
            got
        });
        cx.spawn(async move |this, cx| {
            let Ok(got) = rx.await else { return };
            this.update(cx, |this, cx| {
                let Some(h) = this.hub.as_mut() else { return };
                for (id, p) in got {
                    if let Some(l) = h.listings.iter_mut().find(|l| l.id == id) {
                        l.icon = Some(p);
                    }
                }
                this.hub_washes(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn hub_washes(&mut self, cx: &mut Context<Self>) {
        let Some(h) = self.hub.as_ref() else { return };
        let todo: Vec<(u64, std::path::PathBuf)> =
            h.listings.iter().filter(|l| !h.wash.contains_key(&l.id)).filter_map(|l| Some((l.id, l.icon.clone()?))).collect();
        if todo.is_empty() {
            return;
        }
        let task = cx.background_executor().spawn(async move {
            let mut found = Vec::new();
            for (id, p) in todo {
                if let Some(wash) = crate::nexus::wash_of(&p).await {
                    found.push((id, wash));
                }
            }
            found
        });
        cx.spawn(async move |this, cx| {
            let found = task.await;
            this.update(cx, |this, cx| {
                if let Some(h) = this.hub.as_mut() {
                    h.wash.extend(found);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Each description read once by the detector, so only another language is offered.
    fn hub_text_watch(&mut self, cx: &mut Context<Self>) {
        use crate::translation::Field;
        if !backend::translate::has_lid() {
            return;
        }
        let Some(tr) = backend::translate::translator() else { return };
        let Some(h) = self.hub.as_ref() else { return };
        let to = backend::translate::target();
        for l in &h.listings {
            let key = tr_key(l.id);
            if self.translations.borrow().offer_read(Field::Hub, &key, &l.description, &to)
                || !vector_translate::has_words(&l.description)
            {
                continue;
            }
            self.translations.borrow_mut().offer_detect(Field::Hub, &key, &l.description, &l.description, &to);
            let (tx, rx) = futures::channel::oneshot::channel();
            tr.detect(l.description.clone(), Default::default(), Box::new(move |d| {
                let _ = tx.send(d);
            }));
            let (to, text) = (to.clone(), l.description.clone());
            cx.spawn(async move |this, cx| {
                let Ok(got) = rx.await else { return };
                this.update(cx, |this, cx| {
                    this.translations.borrow_mut().offer_detected(Field::Hub, &key, &text, &got, &to);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    pub(super) fn on_hub(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        let Some(h) = self.hub.as_mut() else { return };
        if !matches!(act, Act::CloseMenu | Act::Menu(_)) {
            h.menu = None;
        }
        if matches!(
            act,
            Act::ByCategory | Act::AllListed | Act::Sort(_) | Act::Size(_) | Act::Category(_) | Act::ClearCategories | Act::HideJoined | Act::ClearAll | Act::SeeAll(..) | Act::WelcomePick(_) | Act::WelcomeSkip
        ) {
            h.turn += 1;
        }
        match act {
            Act::Retry => self.hub_load(cx),
            Act::OpenWeb => self.open_web(&format!("{}/hub", backend::hub::SITE), cx),
            Act::ListYours => self.open_web(&format!("{}/hub#submit", backend::hub::SITE), cx),
            Act::ClearSearch => h.search.update(cx, |s, cx| s.set_text("", cx)),
            Act::Spot(i) => {
                h.swipe.rest();
                h.spot = i;
                h.spot_turned = web_time::Instant::now();
            }
            Act::SpotStep(fwd) => {
                let n = h.slides().len().max(1);
                h.swipe.rest();
                h.spot = if fwd { (h.spot + 1) % n } else { (h.spot + n - 1) % n };
                h.spot_turned = web_time::Instant::now();
            }
            Act::SpotHold(on) => {
                h.spot_hold = on;
                if !on {
                    h.spot_turned = web_time::Instant::now();
                }
            }
            Act::SpotSwipe(e) => {
                let n = h.slides().len();
                let Some(swiped) = h.swipe.feed(&e, n, crate::motion::reduced(), window) else { return };
                if let crate::carousel::Swiped::Released(Some(next)) = swiped {
                    let at = h.spot.min(n - 1);
                    h.spot = if next { (at + 1) % n } else { (at + n - 1) % n };
                }
                if swiped != crate::carousel::Swiped::Held {
                    h.spot_turned = web_time::Instant::now();
                }
                cx.stop_propagation();
            }
            Act::ByCategory => h.all = false,
            Act::AllListed => {
                h.all = true;
                h.shown = 16;
            }
            Act::Menu(m) => {
                let just_shut = h.menu_shut.is_some_and(|(s, at)| s == m && at.elapsed().as_millis() < 250);
                h.menu = if h.menu == Some(m) || just_shut { None } else { Some(m) };
                h.menu_shut = None;
            }
            Act::CloseMenu => {
                if let Some(m) = h.menu.take() {
                    h.menu_shut = Some((m, web_time::Instant::now()));
                }
            }
            Act::Sort(s) => h.sort = s,
            Act::Size(s) => h.size = s,
            Act::Category(c) => {
                if let Some(i) = h.cats.iter().position(|x| *x == c) {
                    h.cats.remove(i);
                } else {
                    h.cats.push(c);
                }
                h.menu = Some(crate::hub::Menu::Categories).filter(|_| !h.welcome && h.menu_shut.is_none());
            }
            Act::ClearCategories => h.cats.clear(),
            Act::HideJoined => h.hide_joined = !h.hide_joined,
            Act::ClearAll => {
                h.cats.clear();
                h.size = crate::hub::Size::Any;
                h.hide_joined = false;
                h.search.update(cx, |s, cx| s.set_text("", cx));
            }
            Act::Page(key, fwd) => {
                h.paged_fwd = fwd;
                let p = h.pages.entry(key).or_insert(0);
                *p = if fwd { *p + 1 } else { p.saturating_sub(1) };
            }
            Act::SeeAll(cat, sort) => {
                h.all = true;
                h.shown = 16;
                if let Some(c) = cat {
                    h.cats = vec![c];
                }
                if let Some(s) = sort {
                    h.sort = s;
                }
                h.scroll.set_offset(gpui::Point::default());
            }
            Act::More => h.shown += 16,
            Act::Details(id) => {
                h.details = Some(id);
                h.closing = None;
                h.sheet_scroll.set_offset(gpui::Point::default());
            }
            Act::CloseDetails => {
                if let Some(id) = h.details.take() {
                    let at = web_time::Instant::now();
                    h.closing = Some((id, at));
                    cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(std::time::Duration::from_millis(200)).await;
                        this.update(cx, |app, cx| {
                            if let Some(h) = app.hub.as_mut()
                                && h.closing.is_some_and(|(_, t)| t == at)
                            {
                                h.closing = None;
                                cx.notify();
                            }
                        })
                        .ok();
                    })
                    .detach();
                }
            }
            Act::Join(id) => return self.hub_join(id, cx),
            Act::OpenCommunity(cid) => {
                self.close_hub(cx);
                return self.open_community(cid, window, cx);
            }
            Act::Copy(id) => {
                if let Some(url) = h.listing(id).map(|l| l.page_url()) {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(url));
                    let at = web_time::Instant::now();
                    h.copied = Some((id, at));
                    self.show_toast(&t::hub_link_copied(), cx);
                    cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(std::time::Duration::from_millis(2010)).await;
                        this.update(cx, |app, cx| {
                            if let Some(h) = app.hub.as_mut()
                                && h.copied.is_some_and(|(_, t)| t == at)
                            {
                                h.copied = None;
                                cx.notify();
                            }
                        })
                        .ok();
                    })
                    .detach();
                }
            }
            Act::Share(id) => {
                let Some(url) = h.listing(id).map(|l| l.page_url()) else { return };
                #[cfg(target_os = "android")]
                if crate::android::share_text(&url) {
                    return;
                }
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(url));
                self.show_toast(&t::hub_link_copied(), cx);
            }
            Act::Translate(act) => {
                let Some(id) = h.details else { return };
                return self.hub_translate(id, act, cx);
            }
            Act::WelcomePick(c) => {
                if let Some(i) = h.cats.iter().position(|x| *x == c) {
                    h.cats.remove(i);
                } else {
                    h.cats.push(c);
                }
            }
            Act::WelcomeDone => h.welcome = false,
            Act::WelcomeSkip => {
                h.welcome = false;
                h.cats.clear();
            }
        }
        cx.notify();
    }

    fn hub_translate(&mut self, id: u64, act: crate::translation::Act, cx: &mut Context<Self>) {
        use crate::translation::{Act as T, Field};
        let Some(text) = self.hub.as_ref().and_then(|h| h.listing(id)).map(|l| l.description.clone()) else { return };
        let key = Field::Hub.key(&tr_key(id));
        let job = match act {
            T::Toggle => self.translations.borrow_mut().toggle(&key, &text, &Default::default(), backend::translate::target()),
            T::Flip => {
                self.translations.borrow_mut().flip(&key);
                None
            }
            T::Download => self.translations.borrow_mut().download(&key),
            T::Retry => self.translations.borrow_mut().retry(&key),
        };
        if let Some(job) = job {
            self.translate_job(job, cx);
        }
        self.translate_tick(cx);
        cx.notify();
    }

    /// Joins by the listing's invite and stays in the Hub: the Community joins the rail.
    fn hub_join(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(h) = self.hub.as_mut() else { return };
        let Some(l) = h.listing(id).cloned() else { return };
        if !self.live {
            h.joined_here.insert(id);
            self.show_toast(&t::hub_joined_toast(l.name.as_str()), cx);
            return cx.notify();
        }
        h.joining = Some(id);
        cx.notify();
        let rx = backend::run(backend::community::join_by_link(l.invite_url.clone()));
        cx.spawn(async move |this, cx| {
            let res = rx.await;
            let list = match &res {
                Ok(Ok(_)) => backend::run(async { backend::community::list() }).await.ok(),
                _ => None,
            };
            this.update(cx, |this, cx| {
                if let Some(list) = list {
                    let list: Vec<crate::data::Community> = list.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect();
                    *this.store.borrow_mut().communities.edit() = list;
                }
                if let Some(h) = this.hub.as_mut() {
                    h.joining = None;
                    if let Ok(Ok(cid)) = &res {
                        h.joined_here.insert(id);
                        if let Some(l) = h.listings.iter_mut().find(|l| l.id == id) {
                            l.community_id = Some(cid.clone());
                        }
                    }
                }
                this.hub_mine();
                match res {
                    Ok(Ok(_)) => this.show_toast(&t::hub_joined_toast(l.name.as_str()), cx),
                    Ok(Err(e)) => this.notice(&t::community_join_failed(), e, cx),
                    Err(_) => {}
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The empty Messages pane's Join Vector Community: the official listing's invite.
    pub(super) fn join_vector_community(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_hub(None, window, cx);
        let Some(h) = self.hub.as_mut() else { return };
        if let Some(id) = h.listings.iter().find(|l| l.official && l.name == VECTOR_COMMUNITY).or_else(|| h.listings.iter().find(|l| l.official)).map(|l| l.id) {
            h.details = Some(id);
        }
        cx.notify();
    }

    pub(super) fn hub_view(&mut self, width: f32, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let slim = self.is_slim;
        let h = self.hub.as_mut()?;
        if h.slim != slim {
            h.slim = slim;
            h.search.update(cx, |s, cx| s.set_look(search_look(slim), cx));
        }
        if let Some((id, path)) = h.details.and_then(|id| h.listing(id)).and_then(|l| Some((l.id, l.icon.clone()?)))
            && !h.banners.contains_key(&id)
            && h.banner_pending.insert(id)
        {
            let task = cx.background_executor().spawn(async move { banner_blur(&path).await });
            cx.spawn(async move |this, cx| {
                let got = task.await;
                this.update(cx, |app, cx| {
                    if let (Some(h), Some(img)) = (app.hub.as_mut(), got) {
                        h.banners.insert(id, std::sync::Arc::new(img));
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
        let h = self.hub.as_mut()?;
        if let Some(id) = h.details.filter(|id| !h.similar.contains_key(id)) {
            let ids = crate::hub::similar_to(&h.listings, id);
            h.similar.insert(id, ids);
        }
        let slides = h.slides().len();
        h.swipe.animate(window);
        if slides > 1 && h.spot_due() && !h.welcome && !crate::motion::reduced() {
            // A finger on the card, or a card scrolled away, waits the turn out, and the clock starts over.
            if h.swipe.seen() && !h.swipe.held(window) {
                h.swipe.rest();
                h.spot = (h.spot + 1) % slides;
            }
            h.spot_turned = web_time::Instant::now();
        }
        if slides > 1 && !h.spot_hold && !crate::motion::reduced() && h.spot_armed != Some(h.spot_turned) {
            h.spot_armed = Some(h.spot_turned);
            let left = std::time::Duration::from_secs(crate::hub::SPOT_SECS).saturating_sub(h.spot_turned.elapsed());
            let at = h.spot_turned;
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(left + std::time::Duration::from_millis(20)).await;
                this.update(cx, |this, cx| {
                    if this.hub.as_ref().is_some_and(|h| h.spot_turned == at && h.swipe.seen()) {
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
        let tr_ref = self.translations.borrow();
        let tr = Some(&*tr_ref);
        let h = self.hub.as_ref()?;
        let shown = |l: &crate::backend::hub::Listing| -> Option<String> {
            let (s, _) = crate::translation::offered(tr, crate::translation::Field::Hub, &tr_key(l.id), &l.description, false);
            s.map(str::to_string)
        };
        let desc = h.details.and_then(|id| h.listing(id)).map(|l| {
            let (s, tag) = crate::translation::offered(tr, crate::translation::Field::Hub, &tr_key(l.id), &l.description, false);
            let look = crate::inline::Look::new(INTER, 15., 23., c(0xcfcfcf));
            let store = self.store.borrow();
            let app = cx.entity().downgrade();
            crate::profile::bio(&store, None, &tr_key(l.id), &l.description, (s, tag), look)
                .id("hub-page-desc")
                .on_click(std::rc::Rc::new(move |t, w, cx| {
                    if let crate::inline::Target::Action(a) = t
                        && let Some(act) = crate::translation::parse(&a)
                    {
                        app.update(cx, |app, cx| app.on_hub(Act::Translate(act), w, cx)).ok();
                    }
                }))
                .into_any_element()
        });
        let app = cx.entity().downgrade();
        let on: crate::hub::OnAct = std::rc::Rc::new(move |act, window, cx| {
            app.update(cx, |app, cx| app.on_hub(act, window, cx)).ok();
        });
        Some(crate::hub::view(h, width, desc, &shown, &on, cx))
    }
}

fn search_look(slim: bool) -> crate::composer::Look {
    crate::composer::Look {
        family: INTER,
        size: px(if slim { 15. } else { 13.5 }),
        line_height: px(18.),
        weight: FontWeight::NORMAL,
        placeholder: c(0x6f6f6f),
        ..crate::kit::field_look()
    }
}

/// An icon as a banner's blur: its ThumbHash, the low frequencies alone, evaluated at 64 px and
/// lifted in saturation, so the GPU's stretch reads as a smooth wash.
async fn banner_blur(path: &std::path::Path) -> Option<gpui::RenderImage> {
    let img = crate::media::decode_bounded(&crate::pic::load(path).await.ok()?)?;
    let small = img.thumbnail(100, 100).into_rgba8();
    let hash = fast_thumbhash::rgba_to_thumb_hash(small.width() as usize, small.height() as usize, small.as_raw());
    let (w, h, mut px) = crate::thumbhash::decode_bgra(&hash, 64)?;
    for p in px.chunks_exact_mut(4) {
        let (a, b, c) = (p[0] as f32, p[1] as f32, p[2] as f32);
        let grey = 0.114 * a + 0.587 * b + 0.299 * c;
        for v in &mut p[..3] {
            *v = (grey + (*v as f32 - grey) * 1.4).clamp(0., 255.) as u8;
        }
    }
    let buf = image::RgbaImage::from_raw(w as u32, h as u32, px)?;
    Some(gpui::RenderImage::new(vec![image::Frame::new(buf)]))
}
