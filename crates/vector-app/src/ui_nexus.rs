//! The Nexus's side of the app (`js/marketplace.js`): opening it, its actions, and the
//! catalogue and download events.

use gpui::{AnyElement, Context, Focusable, FontWeight, SharedString, Window, div, prelude::*, px, uniform_list};
use serde_json::Value;

use super::{VectorApp, backend};
use crate::composer::{CancelInput, InputChanged, SendText, TextInput};
use crate::nexus::{Act, Action, ChatPicker, Kind, Nexus, PickChat, View};
use crate::t;
use crate::theme::*;

impl VectorApp {
    /// `showMiniApps` / `showMarketplacePanel`: the Library when anything is installed, else Discover.
    pub(super) fn show_nexus(&mut self, view: Option<View>, window: &mut Window, cx: &mut Context<Self>) {
        self.settings = None;
        self.profile = None;
        self.new_chat = None;
        self.create_community = None;
        self.switcher = None;
        self.hub = None;
        if self.nexus.is_none() {
            let search = cx.new(|cx| {
                TextInput::localised(t::store_search_placeholder, cx).with_look(nexus_search_look(false))
            });
            cx.subscribe_in(&search, window, |app, _, _: &InputChanged, _, cx| {
                if let Some(n) = app.nexus.as_mut() {
                    if n.details.is_some() {
                        n.details = None;
                    }
                    n.turned = web_time::Instant::now();
                    n.returning = false;
                    n.scroll.set_offset(gpui::Point::default());
                }
                cx.notify();
            })
            .detach();
            cx.subscribe_in(&search, window, |app, _, _: &crate::composer::CancelInput, window, cx| {
                app.on_nexus(Act::ClearSearch, window, cx);
            })
            .detach();
            let root = (!self.live).then(|| self.store.borrow().media_root.clone());
            let mut n = Nexus::new(search, root);
            n.me = self.store.borrow().my_npub.clone();
            if let Some(ms) = self.store.borrow().frozen_now_ms {
                n.now_ms = ms as i64;
            }
            self.nexus = Some(n);
            self.nexus_leaving = None;
            self.settings = None;
            self.attach = None;
            self.mini = None;
            self.nexus_load(view, cx);
        } else if let Some(v) = view {
            let n = self.nexus.as_mut().unwrap();
            n.show(v, cx);
        }
        cx.notify();
    }

    /// `initMarketplace`: the cache at once, then the network with install status.
    /// The Steam games installed here and which of them stay private, read off the UI thread.
    fn nexus_steam(&mut self, cx: &mut Context<Self>) {
        let rx = backend::run(async {
            let games = vector_core::rt::spawn_blocking(|| {
                crate::steam::installed()
                    .into_iter()
                    .map(|g| {
                        let art = crate::steam::tile_art(g.app);
                        crate::nexus::SteamApp { app: g.app, name: g.name, last_played: g.last_played, art }
                    })
                    .collect::<Vec<_>>()
            })
            .await
            .unwrap_or_default();
            let private: std::collections::HashSet<u32> = vector_core::presence::config::load()
                .map(|c| c.apps_off.iter().filter_map(|id| id.strip_prefix("steam:")?.parse().ok()).collect())
                .unwrap_or_default();
            (games, private)
        });
        cx.spawn(async move |this, cx| {
            let Ok((games, private)) = rx.await else { return };
            this.update(cx, |this, cx| {
                if let Some(n) = this.nexus.as_mut() {
                    n.steam = games;
                    n.steam_private = private;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Add Program, in the Library and Game Overlay settings: an executable picked here joins the programs the overlay goes over.
    pub(super) fn nexus_add_program(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rx = crate::pick::paths(cx, gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            filters: crate::pickers::program(),
            prompt: Some(t::store_add_program()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let Some(path) = rx.await.ok().and_then(Result::ok).flatten().and_then(|p| p.into_iter().next()) else { return };
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let had = crate::programs::list().len();
            let added = cx.background_executor().spawn(async move { crate::programs::add(&path) }).await;
            this.update_in(cx, |this, window, cx| {
                this.programs_changed(cx);
                match added {
                    // An executable's own name is often no name at all: offered for change as it arrives.
                    Ok(p) if crate::programs::list().len() > had => this.ask_program_name(&p.path, true, window, cx),
                    Ok(_) => {}
                    Err(why) => this.show_toast(&program_refusal(why, name), cx),
                }
            })
            .ok();
        })
        .detach();
    }

    /// The program list or a name in it changed: the Library and Settings read it again.
    pub(super) fn programs_changed(&mut self, cx: &mut Context<Self>) {
        if let Some(n) = self.nexus.as_mut() {
            n.programs = crate::programs::list();
        }
        crate::pane::notify(&self.panes.settings, cx);
        cx.notify();
    }

    /// Asks what to call the program at `path`, `added` when it was only just picked.
    pub(super) fn ask_program_name(&mut self, path: &str, added: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = crate::programs::list().into_iter().find(|p| p.path == path) else { return };
        let input = cx.new(|cx| {
            let mut t = TextInput::new(p.own_name().to_string(), cx).assisted().with_look(crate::kit::field_look()).submit_empty().max_chars(crate::programs::NAME_MAX);
            t.set_text(&p.name, cx);
            t.select_everything(cx);
            t
        });
        cx.subscribe_in(&input, window, |app, _, _: &SendText, window, cx| app.answer_popup(true, window, cx)).detach();
        cx.subscribe_in(&input, window, |app, _, _: &CancelInput, window, cx| app.answer_popup(false, window, cx)).detach();
        window.focus(&input.focus_handle(cx), cx);
        window.request_virtual_keyboard();
        let mut popup = crate::kit::Popup::notice(if added { t::store_program_name_title() } else { t::store_program_rename_title() });
        popup.icon = None;
        popup.text = Some(t::store_program_name_text());
        // Which file this is, once its name no longer says.
        popup.fine = std::path::Path::new(&p.path).file_name().map(|n| n.to_string_lossy().into_owned()).filter(|n| *n != p.name).map(Into::into);
        popup.confirm = t::dialog_save();
        popup.cancel = Some(if added { t::store_program_name_skip() } else { t::dialog_cancel() });
        popup.input = Some(input);
        self.popup = Some((popup, super::PopupAct::RenameProgram(p.path)));
        cx.notify();
    }

    pub(super) fn rename_program(&mut self, path: &str, name: &str, cx: &mut Context<Self>) {
        crate::programs::rename(path, name);
        self.programs_changed(cx);
    }

    /// Starts a program from the Library, saying why when it doesn't.
    fn nexus_play_program(&mut self, path: String, cx: &mut Context<Self>) {
        let name = crate::programs::list().into_iter().find(|p| p.path == path).map(|p| p.name).unwrap_or_default();
        let path = std::path::PathBuf::from(path);
        let failed = match crate::programs::launch(&path) {
            Ok(failed) => failed,
            Err(why) => return self.show_toast(&program_refusal(why, name), cx),
        };
        cx.spawn(async move |this, cx| {
            if failed.await.is_err() {
                return;
            }
            let appimage = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("appimage"));
            let text = if cfg!(target_os = "linux") && appimage { t::store_program_closed_appimage(name) } else { t::store_program_closed(name) };
            this.update(cx, |this, cx| this.show_toast(&text, cx)).ok();
        })
        .detach();
    }

    fn nexus_load(&mut self, view: Option<View>, cx: &mut Context<Self>) {
        self.nexus_steam(cx);
        let Some(n) = self.nexus.as_mut() else { return };
        if !self.live {
            let mut apps = self.store.borrow().fixture_market.clone();
            for a in &mut apps {
                a.categories = a.categories.iter().map(|c| c.trim().to_lowercase()).collect();
            }
            let now = n.now_ms;
            n.played = apps
                .iter()
                .filter(|a| a.installed)
                .enumerate()
                .map(|(i, a)| (a.id.clone(), now - 3_600_000 * (i as i64 * 30 + 2), 3))
                .collect();
            n.apps = apps;
            let installed = n.apps.iter().any(crate::nexus::is_installed);
            n.view = view.unwrap_or(if installed { View::Library } else { View::Discover });
            self.nexus_apps_changed(cx);
            return;
        }
        n.loading = true;
        n.error.clear();
        let explicit = view.clone();
        if let Some(v) = view {
            n.view = v;
        }
        let cached = backend::run(async {
            let apps = backend::market::cached().await;
            (apps, backend::market::plays())
        });
        cx.spawn(async move |this, cx| {
            let Ok((apps, played)) = cached.await else { return };
            this.update(cx, |this, cx| {
                if let Some(n) = this.nexus.as_mut() {
                    if explicit.is_none() {
                        n.view = if apps.iter().any(crate::nexus::is_installed) { View::Library } else { View::Discover };
                    }
                    if !apps.is_empty() {
                        n.apps = apps;
                    }
                    n.played = played;
                }
                this.nexus_apps_changed(cx);
                cx.notify();
            })
            .ok();
            let fresh = backend::run(backend::market::refresh());
            let res = fresh.await;
            this.update(cx, |this, cx| {
                let Some(n) = this.nexus.as_mut() else { return };
                n.loading = false;
                match res {
                    Ok(Ok(apps)) => n.apps = apps,
                    Ok(Err(e)) => {
                        n.error = e;
                        if !n.apps.is_empty() {
                            this.show_toast(&t::store_refresh_failed(), cx);
                        }
                    }
                    Err(_) => {}
                }
                this.nexus_apps_changed(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The catalogue changed: an awaited link's page opens once its app arrives.
    fn nexus_apps_changed(&mut self, cx: &mut Context<Self>) {
        // A list copied out before an icon landed takes it from the catalogue.
        if let Some(n) = self.nexus.as_mut() {
            for a in n.apps.iter_mut().filter(|a| a.icon_cached.is_none()) {
                a.icon_cached = backend::market::find(&a.id).and_then(|held| held.icon_cached);
            }
        }
        if let Some(n) = self.nexus.as_mut()
            && let Some(id) = n.awaited.take_if(|id| n.apps.iter().any(|a| a.id == *id))
        {
            n.open_details(id.clone(), cx);
            self.nexus_perms(&id);
        }
        self.nexus_washes(cx);
    }

    /// `showAppDetailsById`: one app's page, by id, never launching it.
    pub(super) fn nexus_show_app(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.show_nexus(None, window, cx);
        let Some(n) = self.nexus.as_mut() else { return };
        if n.app(&id).is_some() {
            n.awaited = None;
            self.on_nexus(Act::Details(id), window, cx);
        } else {
            n.awaited = Some(id);
        }
    }

    /// `openStartKey('app/…')`: an installed app launches, or offers its invite in a chat; else its page.
    pub(super) fn open_app_pin(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        let app = if self.live {
            backend::market::find(&id)
        } else {
            self.store.borrow().fixture_market.iter().find(|a| a.id == id).cloned()
        };
        let Some(app) = app.filter(crate::nexus::is_installed) else {
            return self.nexus_show_app(id, window, cx);
        };
        let can_invite = self.open.as_ref().is_some_and(|c| {
            let store = self.store.borrow();
            c.starts_with("npub1") && !store.profiles.get(c.as_ref()).is_some_and(|p| p.is_blocked)
        });
        match app.local_path.clone() {
            Some(src) if can_invite => {
                let icon = app.icon_cached.as_ref().map(std::path::PathBuf::from);
                self.launch = Some(super::miniapps_ops::Launch {
                    app: super::miniapps_ops::GridApp {
                        name: app.name.clone(),
                        src,
                        icon,
                        categories: app.categories.join(","),
                        last: 0,
                        market: Some(app.id.clone()),
                    },
                });
                cx.notify();
            }
            _ => self.perm_gate(
                backend::market::Ask::App(id.clone()),
                move |this, cx| {
                    if !this.live {
                        return;
                    }
                    let rx = backend::run(backend::market::open(id));
                    cx.spawn(async move |this, cx| {
                        if let Ok(Err(e)) = rx.await {
                            this.update(cx, |this, cx| this.show_toast(&e, cx)).ok();
                        }
                    })
                    .detach();
                },
                cx,
            ),
        }
    }

    /// Each icon's colour for the spotlight, read off the thread.
    fn nexus_washes(&mut self, cx: &mut Context<Self>) {
        let Some(n) = self.nexus.as_ref() else { return };
        let todo: Vec<(String, std::path::PathBuf)> = n
            .apps
            .iter()
            .filter(|a| !n.wash.contains_key(&a.id))
            .filter_map(|a| Some((a.id.clone(), n.icon_path(a)?)))
            .collect();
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
                if let Some(n) = this.nexus.as_mut() {
                    n.wash.extend(found);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn nexus_event(&mut self, name: &str, payload: &Value, cx: &mut Context<Self>) {
        let Some(n) = self.nexus.as_mut() else {
            self.scoped = true;
            return;
        };
        match name {
            "marketplace_install_progress" => {
                let id = payload.get("app_id").and_then(Value::as_str).unwrap_or_default();
                let pct = payload.get("progress").and_then(Value::as_f64).unwrap_or(0.) as f32;
                if let Some(a) = n.actions.get_mut(id) {
                    a.pct = pct;
                }
            }
            "marketplace_icon_cached" => {
                let field = |k| payload.get(k).and_then(Value::as_str);
                let (Some(id), Some(path)) = (field("id"), field("path")) else { return };
                let Some(a) = n.apps.iter_mut().find(|a| a.id == id) else { return };
                a.icon_cached = Some(path.to_string());
                self.nexus_apps_changed(cx);
            }
            "marketplace_apps_updated" => {
                if let Ok(apps) = serde_json::from_value::<Vec<crate::backend::market::MarketplaceApp>>(payload.clone()) {
                    let keep: Vec<_> = n.apps.drain(..).collect();
                    n.apps = apps
                        .into_iter()
                        .map(|mut a| {
                            a.categories = a.categories.iter().map(|c| c.trim().to_lowercase()).collect();
                            if let Some(old) = keep.iter().find(|o| o.id == a.id) {
                                a.installed |= old.installed;
                                if a.local_path.is_none() {
                                    a.local_path = old.local_path.clone();
                                }
                            }
                            a
                        })
                        .filter(|a| a.listed())
                        .collect();
                }
                self.nexus_apps_changed(cx);
            }
            _ => return,
        }
        cx.notify();
    }

    /// Escape leaves an app's page; on a phone, with none open, the App Store itself.
    pub(super) fn nexus_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(n) = self.nexus.as_ref() else { return false };
        if self.menu.is_some() || self.popup.is_some() || n.search.focus_handle(cx).is_focused(window) {
            return false;
        }
        if n.details.is_some() {
            self.on_nexus(Act::CloseDetails, window, cx);
        } else if self.is_slim && self.settings.is_none() {
            self.on_nexus(Act::Close, window, cx);
        } else {
            return false;
        }
        true
    }

    pub(super) fn close_nexus(&mut self, cx: &mut Context<Self>) {
        if let Some(n) = self.nexus.take() {
            let at = web_time::Instant::now();
            self.nexus_leaving = Some((Box::new(n), at));
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(std::time::Duration::from_millis(170)).await;
                this.update(cx, |app, cx| {
                    if app.nexus_leaving.as_ref().is_some_and(|(_, t)| *t == at) {
                        app.nexus_leaving = None;
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
        cx.notify();
    }

    /// `.nx.closing`: the closed Nexus over what it reveals, fading out and settling 6px.
    pub(super) fn nexus_ghost(&self, width: f32, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (n, at) = self.nexus_leaving.as_ref()?;
        let t = at.elapsed().as_secs_f32() / 0.16;
        if t >= 1. {
            return None;
        }
        window.request_slide_frame();
        let e = crate::kit::bezier(0., 0., 0.58, 1.)(t);
        let publisher = n.details.as_deref().and_then(|id| n.app(id)).and_then(|a| {
            let store = self.store.borrow();
            store.profiles.contains_key(&a.publisher).then(|| {
                (SharedString::from(store.name(&a.publisher)), store.avatar_path(&a.publisher))
            })
        });
        let on: crate::nexus::OnAct = std::rc::Rc::new(|_, _, _| {});
        let view = crate::nexus::view(n, publisher.as_ref(), width, &on, cx);
        Some(gpui::zoom(view).shift(0., 6. * e).opacity(1. - e).into_any_element())
    }

    pub(super) fn on_nexus(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        let Some(n) = self.nexus.as_mut() else { return };
        match act {
            Act::Show(v) => n.show(v, cx),
            Act::Details(id) => {
                n.open_details(id.clone(), cx);
                self.nexus_perms(&id);
                let Some(n) = self.nexus.as_mut() else { return };
                if self.live
                    && let Some(npub) = n.app(&id).map(|a| a.publisher.clone())
                    && !self.store.borrow().profiles.contains_key(&npub)
                {
                    let _ = backend::run(async move {
                        vector_core::profile::sync::load_profile(npub, &crate::backend::sync::ProfileHandler).await;
                    });
                }
            }
            Act::CloseDetails => n.close_details(cx),
            Act::Close => return self.close_nexus(cx),
            Act::Retry => {
                if self.live && !n.loading {
                    let v = n.view.clone();
                    self.nexus_load(Some(v), cx);
                }
            }
            Act::Card(id) => self.nexus_card(id, cx),
            Act::Uninstall(id) => self.nexus_uninstall(id, cx),
            Act::UpdateAll => {
                let ids: Vec<String> = n
                    .apps
                    .iter()
                    .filter(|a| a.update_available && !n.actions.contains_key(&a.id))
                    .map(|a| a.id.clone())
                    .collect();
                self.nexus_update_all(ids, cx);
            }
            Act::FitOnly(on) => {
                n.fit_only = on;
                backend::device::set("nexus_fit_only", on.to_string());
            }
            Act::More => n.more = !n.more,
            Act::Spot(i) => {
                n.swipe.rest();
                n.spot = i;
                n.spot_since = web_time::Instant::now();
            }
            Act::SpotHold(on) => {
                n.spot_held = on;
                n.spot_since = web_time::Instant::now();
            }
            Act::SpotSwipe(e) => {
                let count = n.spotlight().len();
                let Some(swiped) = n.swipe.feed(&e, count, crate::motion::reduced(), window) else { return };
                if let crate::carousel::Swiped::Released(Some(next)) = swiped {
                    let at = n.spot.min(count - 1);
                    n.spot = if next { (at + 1) % count } else { (at + count - 1) % count };
                }
                // Once a swipe: each new time arms a wake.
                if swiped != crate::carousel::Swiped::Held {
                    n.spot_since = web_time::Instant::now();
                }
                cx.stop_propagation();
            }
            Act::Shelf(key, dir) => {
                let h = n.shelf(key);
                let w = f32::from(h.bounds().size.width);
                let max = f32::from(h.max_offset().x);
                let at = crate::kit::scrolled(&h);
                let to = (at + dir * (w * 0.8).max(160.)).clamp(0., max);
                crate::kit::scroll_from_start(&h, to);
            }
            Act::PlayWith(id) => self.play_with(id, window, cx),
            Act::Publisher(npub) => {
                self.close_nexus(cx);
                self.open_profile(npub, cx);
            }
            Act::OpenUrl(url) => self.open_web(&url, cx),
            Act::CopyLink(id) => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(format!("https://vectorapp.io/go#nexus/{id}")));
                self.show_toast(&t::store_link_copied(), cx);
            }
            Act::ClearSearch => {
                n.search.update(cx, |s, cx| s.set_text("", cx));
                n.turned = web_time::Instant::now();
                n.returning = false;
            }
            Act::EditListing(id) => return self.open_edit_listing(id, window, cx),
            Act::Delist(id) => return self.nexus_delist(id, cx),
            Act::LibFilter(f) => n.set_lib_filter(f),
            Act::SteamPlay(app) => cx.open_url(&vector_core::presence::steam::run_uri(app)),
            Act::SteamShare(app, share) => {
                if share {
                    n.steam_private.remove(&app);
                } else {
                    n.steam_private.insert(app);
                }
                let id = vector_core::presence::steam::game_id(app);
                crate::presence::send("steam_share", move || {
                    let _ = vector_core::presence::edit(|c| {
                        if share {
                            c.apps_off.remove(&id);
                        } else {
                            c.apps_off.insert(id);
                        }
                    });
                });
            }
            Act::Overlay { key, hash, name, on } => crate::overlay::switch_game(&key, hash.as_deref(), &name, on),
            Act::AddProgram => return self.nexus_add_program(window, cx),
            Act::RenameProgram(path) => return self.ask_program_name(&path, false, window, cx),
            Act::RemoveProgram(path) => {
                crate::programs::remove(&path);
                n.programs = crate::programs::list();
            }
            Act::PlayProgram(path) => return self.nexus_play_program(path, cx),
            Act::Perm(perm, on) => self.nexus_set_perm(perm, on, cx),
            Act::ResetPerms => {
                if let Some(app) = n.details.as_ref().and_then(|id| n.app(id)).cloned() {
                    if self.live {
                        let _ = backend::market::revoke_permissions(&app.blossom_hash);
                        end_unpermitted_voice();
                    } else {
                        FIXTURE_GRANTS.with(|g| g.borrow_mut().insert(app.blossom_hash.clone(), String::new()));
                    }
                    self.nexus_perms(&app.id);
                }
            }
            Act::Menu(id, at) => {
                let key = format!("app/{id}");
                let mut items = vec![crate::kit::MenuItem::new(t::store_copy_link(), "share")];
                let mut acts = vec![super::MenuAct::NexusLink(id)];
                if let Some((item, act)) = self.start_pin_row(key) {
                    items.push(item);
                    acts.push(act);
                }
                self.menu = Some((at, items, acts));
            }
        }
        let _ = window;
        cx.notify();
    }

    /// `runAppAction`: the button shows the action, and "Failed" for 2s if it throws.
    fn nexus_run(
        &mut self,
        id: String,
        kind: Kind,
        label: &str,
        failed: SharedString,
        fut: impl std::future::Future<Output = Result<Option<String>, String>> + backend::MaybeSend + 'static,
        done: impl FnOnce(&mut VectorApp, Option<String>, &mut Context<VectorApp>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let Some(n) = self.nexus.as_mut() else { return };
        n.set_action(&id, Some(Action { kind, label: SharedString::from(label.to_string()), pct: 0. }));
        cx.notify();
        if !self.live {
            return;
        }
        let rx = backend::run(fut);
        cx.spawn(async move |this, cx| {
            let res = rx.await.unwrap_or_else(|_| Err("cancelled".into()));
            this.update(cx, |this, cx| {
                match res {
                    Ok(out) => {
                        if let Some(n) = this.nexus.as_mut() {
                            n.set_action(&id, None);
                        }
                        done(this, out, cx);
                    }
                    Err(e) => {
                        vector_core::log_warn!("[Nexus] {id}: {e}");
                        if let Some(n) = this.nexus.as_mut() {
                            n.set_action(&id, Some(Action { kind: Kind::Failed, label: failed.into(), pct: 0. }));
                        }
                        let id = id.clone();
                        cx.spawn(async move |this, cx| {
                            cx.background_executor().timer(std::time::Duration::from_secs(2)).await;
                            this.update(cx, |this, cx| {
                                if let Some(n) = this.nexus.as_mut()
                                    && n.actions.get(&id).is_some_and(|a| a.kind == Kind::Failed)
                                {
                                    n.set_action(&id, None);
                                    cx.notify();
                                }
                            })
                            .ok();
                        })
                        .detach();
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// `openMarketplaceApp`, once its permissions are settled.
    fn nexus_launch(&mut self, app: backend::market::MarketplaceApp, cx: &mut Context<Self>) {
        let open_id = app.id.clone();
        self.nexus_run(
            app.id.clone(),
            Kind::Launching,
            &crate::nexus::launching_text(&app),
            crate::nexus::action_text(&app),
            async move { backend::market::open(open_id).await.map(|_| None) },
            |this, _, _| {
                if let Some(n) = this.nexus.as_mut() {
                    n.played = backend::market::plays();
                }
            },
            cx,
        );
    }

    /// `handleAppInstallOrPlay`: update if one waits, play if installed, otherwise install.
    fn nexus_card(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(app) = self.nexus.as_ref().and_then(|n| n.app(&id)).cloned() else { return };
        if app.update_available {
            self.nexus_update(id, cx);
        } else if crate::nexus::is_installed(&app) {
            self.perm_gate(backend::market::Ask::App(id.clone()), move |this, cx| this.nexus_launch(app, cx), cx);
        } else {
            let version = app.version.clone();
            let install_id = id.clone();
            let patch_id = id.clone();
            self.nexus_run(
                id,
                Kind::Installing,
                &t::store_installing(),
                t::store_failed_action(),
                async move { backend::market::install(install_id).await.map(Some) },
                move |this, path, _| {
                    // The download reads the listing afresh, so it may be newer than the card's.
                    let version = backend::market::find(&patch_id).map_or(version, |a| a.version);
                    if let Some(n) = this.nexus.as_mut() {
                        n.patch(&patch_id, |a| {
                            a.version = version.clone();
                            a.installed = true;
                            a.installed_version = Some(version);
                            a.local_path = path;
                            a.update_available = false;
                        });
                    }
                    this.nexus_perms(&patch_id);
                },
                cx,
            );
        }
    }

    fn nexus_update(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(app) = self.nexus.as_ref().and_then(|n| n.app(&id)).cloned() else { return };
        let (run_id, patch_id, version) = (id.clone(), id.clone(), app.version.clone());
        self.nexus_run(
            id,
            Kind::Updating,
            &t::store_updating(),
            t::store_failed_action(),
            async move { backend::market::update(run_id).await.map(Some) },
            move |this, path, _| {
                let version = backend::market::find(&patch_id).map_or(version, |a| a.version);
                if let Some(n) = this.nexus.as_mut() {
                    n.patch(&patch_id, |a| {
                        a.version = version.clone();
                        a.installed_version = Some(version);
                        a.update_available = false;
                        if path.is_some() {
                            a.local_path = path;
                        }
                    });
                }
            },
            cx,
        );
    }

    /// `updateAllApps`: one at a time, as they share the connection and the disk.
    fn nexus_update_all(&mut self, mut ids: Vec<String>, cx: &mut Context<Self>) {
        if ids.is_empty() {
            return;
        }
        let first = ids.remove(0);
        self.nexus_update(first.clone(), cx);
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(std::time::Duration::from_millis(200)).await;
                let busy = this
                    .update(cx, |this, _| this.nexus.as_ref().is_some_and(|n| n.actions.get(&first).is_some_and(|a| a.kind == Kind::Updating)))
                    .unwrap_or(false);
                if !busy {
                    break;
                }
            }
            this.update(cx, |this, cx| this.nexus_update_all(ids, cx)).ok();
        })
        .detach();
    }

    fn nexus_delist(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(app) = self.nexus.as_ref().and_then(|n| n.app(&id)).cloned() else { return };
        let mut p = crate::kit::Popup::notice(t::store_delist_title(app.name.as_str()));
        p.text = Some(t::store_delist_text());
        p.confirm = t::store_delist_confirm();
        p.cancel = Some(t::dialog_cancel());
        self.popup = Some((p, super::PopupAct::NexusDelist(id)));
        cx.notify();
    }

    pub(super) fn nexus_delist_confirmed(&mut self, id: String, cx: &mut Context<Self>) {
        let (run_id, done_id) = (id.clone(), id.clone());
        let out = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let filled = out.clone();
        self.nexus_run(
            id,
            Kind::Delisting,
            &t::store_delisting(),
            t::store_failed_action(),
            async move {
                let list = backend::market::delist(run_id).await?;
                *filled.lock().unwrap_or_else(|e| e.into_inner()) = list;
                Ok(None)
            },
            move |this, _, cx| {
                if let Some(n) = this.nexus.as_mut() {
                    n.apps = std::mem::take(&mut *out.lock().unwrap_or_else(|e| e.into_inner()));
                    if n.details.as_deref() == Some(done_id.as_str()) && n.app(&done_id).is_none() {
                        n.close_details(cx);
                    }
                }
                this.nexus_apps_changed(cx);
                this.show_toast(&t::store_delisted(), cx);
            },
            cx,
        );
    }

    fn nexus_uninstall(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(app) = self.nexus.as_ref().and_then(|n| n.app(&id)).cloned() else { return };
        let mut p = crate::kit::Popup::notice(t::store_uninstall_title(app.name.as_str()));
        p.text = Some(t::store_uninstall_text());
        p.confirm = t::store_uninstall_confirm();
        p.cancel = Some(t::dialog_cancel());
        self.popup = Some((p, super::PopupAct::NexusUninstall(id)));
        cx.notify();
    }

    pub(super) fn nexus_uninstall_confirmed(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(app) = self.nexus.as_ref().and_then(|n| n.app(&id)).cloned() else { return };
        let (run_id, patch_id, name) = (id.clone(), id.clone(), app.name.clone());
        self.nexus_run(
            id,
            Kind::Uninstalling,
            &t::store_uninstalling(),
            t::store_failed_action(),
            async move { backend::market::uninstall(run_id, name).await.map(|_| None) },
            move |this, _, cx| {
                if let Some(n) = this.nexus.as_mut() {
                    n.patch(&patch_id, |a| {
                        a.installed = false;
                        a.local_path = None;
                        a.installed_version = None;
                        a.update_available = false;
                    });
                    n.played = backend::market::plays();
                    // A delisted app is here only while installed.
                    n.apps.retain(|a| a.listed());
                    if n.details.as_deref() == Some(patch_id.as_str()) && n.app(&patch_id).is_none() {
                        n.close_details(cx);
                    }
                }
                this.show_toast(&t::store_uninstalled(), cx);
            },
            cx,
        );
    }

    pub(super) fn nexus_view(&mut self, width: f32, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let device = crate::inputs::device(crate::pad::connected(cx));
        let n = self.nexus.as_mut()?;
        n.device = device;
        // The spotlight moves on by itself unless a pointer rests on it.
        let count = n.spotlight().len();
        n.swipe.animate(window);
        if count > 1 && !n.spot_held && n.spot_since.elapsed().as_secs_f32() >= 7. {
            // A finger on the card, or a card scrolled away, waits the turn out, and the clock starts over.
            if n.swipe.seen() && !n.swipe.held(window) {
                n.swipe.rest();
                n.spot = (n.spot + 1) % count;
            }
            n.spot_since = web_time::Instant::now();
        }
        if let Some(wait) = self.nexus_wake()
            && let Some(n) = self.nexus.as_mut()
            && n.spot_armed != Some(n.spot_since)
        {
            n.spot_armed = Some(n.spot_since);
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                this.update(cx, |this, cx| {
                    if this.nexus.as_ref().is_some_and(|n| n.swipe.seen()) {
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
        let slim = self.is_slim;
        if let Some(n) = self.nexus.as_mut() {
            n.narrow = (if slim { width } else { width - crate::ui::list_w() }) <= 600.;
            if n.slim != slim {
                n.slim = slim;
                n.search.update(cx, |t, cx| t.set_look(nexus_search_look(slim), cx));
            }
        }
        let n = self.nexus.as_ref()?;
        let publisher = n.details.as_deref().and_then(|id| n.app(id)).and_then(|a| {
            let store = self.store.borrow();
            store.profiles.contains_key(&a.publisher).then(|| {
                (SharedString::from(store.name(&a.publisher)), store.avatar_path(&a.publisher))
            })
        });
        let app = cx.entity().downgrade();
        let on: crate::nexus::OnAct = std::rc::Rc::new(move |act, window, cx| {
            app.update(cx, |app, cx| app.on_nexus(act, window, cx)).ok();
        });
        Some(crate::nexus::view(n, publisher.as_ref(), width, &on, cx))
    }

    /// `openPlayWith`: install it if needed, then choose who to play with.
    fn play_with(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(app) = self.nexus.as_ref().and_then(|n| n.app(&id)).cloned() else { return };
        if !crate::nexus::is_installed(&app) {
            self.nexus_card(id.clone(), cx);
            cx.spawn_in(window, async move |this, cx| {
                loop {
                    cx.background_executor().timer(std::time::Duration::from_millis(200)).await;
                    let state = this
                        .update(cx, |this, _| {
                            let n = this.nexus.as_ref()?;
                            Some((n.actions.contains_key(&id), n.app(&id).is_some_and(crate::nexus::is_installed)))
                        })
                        .ok()
                        .flatten();
                    match state {
                        Some((true, _)) => continue,
                        Some((false, true)) => {
                            this.update_in(cx, |this, window, cx| this.open_picker(id.clone(), window, cx)).ok();
                        }
                        _ => {}
                    }
                    return;
                }
            })
            .detach();
            return;
        }
        self.open_picker(id, window, cx);
    }

    fn open_picker(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        let search = cx.new(|cx| {
            TextInput::localised(t::store_friends_search, cx).with_look(crate::composer::Look {
                family: RUBIK,
                size: px(15.),
                line_height: px(18.),
                weight: FontWeight::NORMAL,
                color: c(0xffffff),
                placeholder: c(0x7a7a7a),
                ..Default::default()
            })
        });
        cx.subscribe(&search, |app, search, _: &InputChanged, cx| {
            if let Some(p) = app.nexus.as_mut().and_then(|n| n.picker.as_mut()) {
                p.filter(search.read(cx).text());
                p.scroll.scroll_to_item(0, gpui::ScrollStrategy::Top);
                crate::pane::notify(&app.panes.picker, cx);
            }
        })
        .detach();
        cx.subscribe(&search, |app, _, _: &crate::composer::CancelInput, cx| {
            if let Some(n) = app.nexus.as_mut() {
                n.picker = None;
            }
            cx.notify();
        })
        .detach();
        window.focus(&search.read(cx).focus_handle(cx), cx);
        let chats = self.pick_chats();
        let shown = (0..chats.len()).collect();
        if let Some(n) = self.nexus.as_mut() {
            n.picker = Some(ChatPicker { app: id, search, chats, shown, scroll: Default::default() });
        }
        cx.notify();
    }

    /// `nexusChatChoices`: the DMs you're talking in and the channels you can post in, newest first.
    fn pick_chats(&self) -> Vec<PickChat> {
        let store = self.store.borrow();
        let mut out: Vec<(u64, PickChat)> = Vec::new();
        for ch in &store.chats {
            if ch.id == store.my_npub {
                continue;
            }
            let (community, name, sub) = if let Some(com) = store.community_of(&ch.id) {
                let Some(channel) = com.channel(&ch.id) else { continue };
                if channel.is_voice() || store.send_lock(&ch.id).is_some() {
                    continue;
                }
                (Some(com.community_id.clone()), community_name(com), channel_line(channel))
            } else if ch.id.starts_with("npub1")
                && !ch.messages.is_empty()
                && !store.is_request(ch)
                && !store.profiles.get(&ch.id).is_some_and(|p| p.is_blocked)
            {
                (None, store.name(&ch.id), t::store_friends_dm().to_string())
            } else {
                continue;
            };
            let find = format!("{name}\n{sub}").to_lowercase();
            out.push((crate::data::last_activity(ch), PickChat { id: ch.id.clone(), community, find }));
        }
        out.sort_by_key(|c| std::cmp::Reverse(c.0));
        out.into_iter().map(|(_, c)| c).collect()
    }

    /// `sendAppToChat`: the invite goes out, the chat opens, and the game opens from it.
    fn send_app_to(&mut self, chat: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(n) = self.nexus.as_mut() else { return };
        let Some(ChatPicker { app: id, .. }) = n.picker.take() else { return };
        let Some(app) = n.app(&id).cloned() else { return };
        let icon = n.icon_path(&app);
        let Some(path) = app.local_path.clone() else {
            return self.show_toast(&t::store_install_first(), cx);
        };
        self.close_nexus(cx);
        self.open_chat(chat.clone().into(), window, cx);
        let grid = super::miniapps_ops::GridApp {
            name: app.name.clone(),
            src: path,
            icon,
            categories: app.categories.join(","),
            last: 0,
            market: Some(id),
        };
        self.gated_invite(grid, chat, cx);
    }

    /// The chat picker, a pane of its own: its scroll and hovers redraw nothing behind it.
    pub(super) fn nexus_picker_view(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.nexus.as_ref()?.picker.as_ref()?;
        let pane = crate::pane::cached(
            &self.panes.picker,
            gpui::StyleRefinement::default().absolute().inset_0(),
            |app, window, cx| app.nexus_picker(window, cx).unwrap_or_else(|| div().into_any_element()),
            cx,
        );
        Some(gpui::deferred(pane).with_priority(9).into_any_element())
    }

    fn nexus_picker(&mut self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let n = self.nexus.as_ref()?;
        let picker = n.picker.as_ref()?;
        let app = n.app(&picker.app)?;
        let search = &picker.search;
        let me = cx.entity().downgrade();
        let close = {
            let me = me.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
                me.update(cx, |a, cx| {
                    if let Some(n) = a.nexus.as_mut() {
                        n.picker = None;
                    }
                    cx.notify();
                })
                .ok();
            }
        };
        let head = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(crate::nexus::app_icon(n, app, 40.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(px(18.))
                            .line_height(px(22.))
                            .font_weight(FontWeight::BOLD)
                            .child(t::store_play_with_friends()),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(13.))
                            .line_height(px(19.5))
                            .text_color(white_a(0.55))
                            .child(t::store_friends_hint(app.name.as_str())),
                    ),
            )
            .child(
                div()
                    .id("nx-pick-x")
                    .group("nx-pick-x")
                    .self_start()
                    .w(px(23.7))
                    .h(px(22.))
                    .flex()
                    .justify_center()
                    .pt(px(6.))
                    .cursor_pointer()
                    .on_click(close)
                    .child(
                        gpui::svg()
                            .path("ui/x-mark.svg")
                            .size(px(9.))
                            .text_color(white_a(0.4))
                            .group_hover("nx-pick-x", |d| d.text_color(c(0xffffff))),
                    ),
            );
        let field = div()
            .relative()
            .flex_shrink_0()
            .h(px(40.))
            .rounded(px(10.))
            .bg(c(0x1b1b1b))
            .pl(px(38.))
            .pr(px(12.))
            .flex()
            .items_center()
            .child(div().flex_1().min_w_0().child(search.clone()))
            .child(gpui::svg().path("icons/search.svg").absolute().left(px(12.)).top(px(11.5)).size(px(17.)).text_color(c(0x8a8a8a)));
        let list = if picker.shown.is_empty() {
            div()
                .py(px(28.))
                .text_center()
                .text_size(px(14.))
                .text_color(c(0x6f6f6f))
                .child(if search.read(cx).text().trim().is_empty() {
                    t::store_friends_no_chats()
                } else {
                    t::store_friends_no_match()
                })
                .into_any_element()
        } else {
            uniform_list(
                "nx-pick-list",
                picker.shown.len(),
                cx.processor(|app, range: std::ops::Range<usize>, _, cx| app.pick_rows(range, cx)),
            )
            .with_sizing_behavior(gpui::ListSizingBehavior::Infer)
            .track_scroll(&picker.scroll)
            .min_h_0()
            .mx(px(-8.))
            .into_any_element()
        };
        let card = crate::security::card("nx-pick")
            .w(px(420.))
            .max_h(px(620f32.min(f32::from(window.viewport_size().height) - 32.)))
            .gap(px(12.))
            .pb(px(10.))
            .overflow_hidden()
            .font_family(RUBIK)
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(head)
            .child(field)
            .child(list);
        let backdrop = cx.listener(|a, _: &gpui::MouseDownEvent, _, cx| {
            if let Some(n) = a.nexus.as_mut() {
                n.picker = None;
            }
            cx.notify();
        });
        Some(
            div()
                .id("nx-pick-overlay")
                .size_full()
                .p(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .bg(ca(0, 0, 0, 0.88))
                .occlude()
                .on_mouse_down(gpui::MouseButton::Left, backdrop)
                .child(card)
                .into_any_element(),
        )
    }

    /// When the spotlight next turns, so the frame loop can rest until then.
    pub(super) fn nexus_wake(&self) -> Option<std::time::Duration> {
        let n = self.nexus.as_ref()?;
        if n.details.is_some() || n.spot_held || n.spotlight().len() < 2 {
            return None;
        }
        Some(std::time::Duration::from_secs(7).saturating_sub(n.spot_since.elapsed()))
    }

    fn pick_rows(&self, range: std::ops::Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(picker) = self.nexus.as_ref().and_then(|n| n.picker.as_ref()) else { return Vec::new() };
        let store = self.store.borrow();
        let me = cx.entity().downgrade();
        range
            .filter_map(|i| picker.chats.get(*picker.shown.get(i)?))
            .map(|chat| {
                let com = chat.community.as_deref().and_then(|id| store.community(id));
                let is_group = chat.community.is_some();
                let (name, sub, avatar) = match com {
                    Some(com) => (
                        community_name(com),
                        com.channel(&chat.id).map(channel_line).unwrap_or_default(),
                        store.icon(&com.community_id),
                    ),
                    None => (store.name(&chat.id), t::store_friends_dm().to_string(), store.avatar_path(&chat.id)),
                };
                let group = SharedString::from(format!("nx-pick-{}", chat.id));
                let me = me.clone();
                let target = chat.id.clone();
                div()
                    .id(group.clone())
                    .group(group.clone())
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .w_full()
                    .p(px(8.))
                    .rounded(px(12.))
                    .cursor_pointer()
                    .hover(|s| s.bg(c(0x1a1a1a)))
                    .on_click(move |_, window, cx| {
                        me.update(cx, |a, cx| a.send_app_to(target.clone(), window, cx)).ok();
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_shrink_0()
                            .size(px(40.))
                            .map(|d| if is_group { d.rounded(px(8.8)) } else { d.rounded_full() })
                            .overflow_hidden()
                            .bg(c(0x1b1b1b))
                            .child(match avatar {
                                Some(p) => crate::pic::img(p)
                                    .size_full()
                                    .map(|d| if is_group { d.rounded(px(8.8)) } else { d.rounded_full() })
                                    .object_fit(gpui::ObjectFit::Cover)
                                    .into_any_element(),
                                None => gpui::svg()
                                    .path(if is_group { "icons/users-multi.svg" } else { "icons/user-circle.svg" })
                                    .size(px(22.))
                                    .text_color(c(0x6f6f6f))
                                    .into_any_element(),
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(div().truncate().text_size(px(15.)).line_height(px(19.)).child(name))
                            .child(div().text_size(px(12.)).line_height(px(16.)).text_color(c(0x7a7a7a)).child(sub)),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(PRIMARY))
                            .opacity(0.)
                            .group_hover(group, |s| s.opacity(1.))
                            .child(t::store_friends_send()),
                    )
                    .into_any_element()
            })
            .collect()
    }
}

fn community_name(com: &crate::data::Community) -> String {
    if com.name.is_empty() { t::store_friends_community().to_string() } else { com.name.clone() }
}

fn channel_line(channel: &crate::data::Channel) -> String {
    let room = if channel.name.is_empty() { "general" } else { channel.name.as_str() };
    format!("#{room}")
}

thread_local! {
    /// Fixture runs keep grants in memory: bundle hash to its granted list, present once prompted.
    static FIXTURE_GRANTS: std::cell::RefCell<std::collections::HashMap<String, String>> = Default::default();
}

/// A game in a voice party loses it with the permission.
fn end_unpermitted_voice() {
    let _ = backend::run(vector_core::db::scoped(crate::miniapp::voice::recheck()));
}

/// A first launch's permission prompt and the launch it holds.
pub(super) struct PermPrompt {
    prompt: backend::market::Prompt,
    on: Vec<bool>,
    then: Box<dyn FnOnce(&mut VectorApp, &mut Context<VectorApp>)>,
}

impl VectorApp {
    /// `showPermissionPrompt` ahead of `then`, when the app asks for anything it hasn't been asked before.
    pub(super) fn perm_gate(
        &mut self,
        ask: backend::market::Ask,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        if !self.live {
            let prompt = match &ask {
                backend::market::Ask::App(id) => self.nexus.as_ref().and_then(|n| n.app(id)).and_then(|a| {
                    backend::market::prompt_of(a, |h| FIXTURE_GRANTS.with(|g| g.borrow().contains_key(h)))
                }),
                backend::market::Ask::File(_) => None,
            };
            return match prompt {
                Some(p) => self.show_perm_prompt(p, Box::new(then), cx),
                None => then(self, cx),
            };
        }
        let rx = backend::run(backend::market::prompt_for(ask));
        cx.spawn(async move |this, cx| {
            let prompt = rx.await.ok().flatten();
            this.update(cx, |this, cx| match prompt {
                Some(p) => this.show_perm_prompt(p, Box::new(then), cx),
                None => then(this, cx),
            })
            .ok();
        })
        .detach();
    }

    fn show_perm_prompt(
        &mut self,
        prompt: backend::market::Prompt,
        then: Box<dyn FnOnce(&mut VectorApp, &mut Context<VectorApp>)>,
        cx: &mut Context<Self>,
    ) {
        let on = vec![false; prompt.items.len()];
        self.perm_prompt = Some(PermPrompt { prompt, on, then });
        cx.notify();
    }

    /// Continue saves every choice, so the prompt never shows for this bundle again.
    fn perm_answer(&mut self, allow: bool, cx: &mut Context<Self>) {
        let Some(p) = self.perm_prompt.take() else { return };
        cx.notify();
        if !allow {
            return;
        }
        let perms: Vec<(String, bool)> = p.prompt.items.iter().map(|i| i.0.clone()).zip(p.on.iter().copied()).collect();
        if self.live {
            if let Err(e) = backend::market::set_permissions(&p.prompt.hash, &perms) {
                log::warn!("saving permissions: {e}");
            }
        } else {
            let granted: Vec<&str> = perms.iter().filter(|p| p.1).map(|p| p.0.as_str()).collect();
            FIXTURE_GRANTS.with(|g| g.borrow_mut().insert(p.prompt.hash.clone(), granted.join(",")));
        }
        if let Some(id) = self.nexus.as_ref().and_then(|n| n.details.clone()) {
            self.nexus_perms(&id);
        }
        (p.then)(self, cx);
    }

    /// `loadAppPermissions`: the open page's toggles, keyed by its bundle hash.
    pub(super) fn nexus_perms(&mut self, id: &str) {
        let live = self.live;
        let Some(n) = self.nexus.as_mut() else { return };
        let Some(app) = n.app(id) else { return };
        let requested = if live {
            backend::market::shown_permissions(&app.requested_permissions, &app.blossom_hash)
        } else {
            app.requested_permissions.clone()
        };
        if requested.trim().is_empty() {
            n.perms = None;
            return;
        }
        let rows = if app.blossom_hash.is_empty() {
            Err(t::store_permissions_none().to_string())
        } else if live {
            backend::market::granted(&app.blossom_hash)
                .map(|g| backend::market::permission_rows(&requested, &g))
                .map_err(|_| t::store_permissions_failed().to_string())
        } else {
            let g = FIXTURE_GRANTS.with(|g| g.borrow().get(&app.blossom_hash).cloned().unwrap_or_default());
            Ok(backend::market::permission_rows(&requested, &g))
        };
        n.perms = Some((id.to_string(), rows));
    }

    /// `setAppPermission`: flip it in place, or reload the truth when the write fails.
    fn nexus_set_perm(&mut self, perm: String, on: bool, cx: &mut Context<Self>) {
        let live = self.live;
        let Some(n) = self.nexus.as_mut() else { return };
        let Some(app) = n.details.as_ref().and_then(|id| n.app(id)).cloned() else { return };
        let saved = if live {
            backend::market::set_permission(&app.blossom_hash, &perm, on).is_ok()
        } else {
            FIXTURE_GRANTS.with(|g| {
                let mut g = g.borrow_mut();
                let list = g.entry(app.blossom_hash.clone()).or_default();
                let mut set: Vec<String> = list.split(',').filter(|s| !s.is_empty() && *s != perm).map(String::from).collect();
                if on {
                    set.push(perm.clone());
                }
                *list = set.join(",");
            });
            true
        };
        if !saved {
            return self.nexus_perms(&app.id);
        }
        if live && !on {
            end_unpermitted_voice();
        }
        if let Some((_, Ok(rows))) = n.perms.as_mut() {
            for r in rows.iter_mut().filter(|r| r.0 == perm) {
                r.3 = on;
            }
        }
        cx.notify();
    }

    pub(super) fn perm_prompt_view(&mut self, keys: &gpui::FocusHandle, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = self.perm_prompt.as_ref()?;
        let me = cx.entity().downgrade();
        let answer = |allow: bool| {
            let me = me.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
                me.update(cx, |a, cx| a.perm_answer(allow, cx)).ok();
            }
        };
        let mut list = div()
            .id("ma-perm-list")
            .flex()
            .flex_col()
            .max_h(px(0.46 * f32::from(window.viewport_size().height)))
            .overflow_y_scroll()
            .rounded(px(14.))
            .bg(c(0x0c0c0c))
            .border_1()
            .border_color(c(0x1f1f1f));
        for (i, ((id, label, sub), on)) in p.prompt.items.iter().zip(p.on.iter().copied()).enumerate() {
            let flip = {
                let me = me.clone();
                move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
                    me.update(cx, |a, cx| {
                        if let Some(v) = a.perm_prompt.as_mut().and_then(|p| p.on.get_mut(i)) {
                            *v = !*v;
                        }
                        cx.notify();
                    })
                    .ok();
                }
            };
            list = list.child(
                div()
                    .id(SharedString::from(format!("ma-perm-{id}")))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .px(px(14.))
                    .py(px(12.))
                    .cursor_pointer()
                    .when(i > 0, |d| d.border_t_1().border_color(c(0x1f1f1f)))
                    .on_click(flip.clone())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .flex_1()
                            .min_w_0()
                            .child(div().text_size(px(15.)).line_height(px(22.5)).font_weight(FontWeight::MEDIUM).child(label.clone()))
                            .child(div().text_size(px(12.5)).line_height(px(17.5)).text_color(white_a(0.55)).child(sub.clone())),
                    )
                    .child(crate::settings::toggle(SharedString::from(format!("ma-perm-t-{id}")), on, true, flip)),
            );
        }
        // A popup over this one holds the keys.
        let keys = self.popup.is_none().then(|| keys.clone());
        let card = crate::security::card("ma-perm")
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(crate::security::head("icons/shield-filled.svg", t::store_permissions_ask(p.prompt.name.as_str()), None))
            .child(crate::security::lead(t::store_permissions_ask_text(), false))
            .child(list)
            .child(
                crate::security::actions()
                    .child(crate::security::button("ma-perm-go", t::store_permissions_continue(), false, true, answer(true)))
                    .child(crate::security::button("ma-perm-cancel", t::dialog_cancel(), true, true, answer(false))),
            );
        let backdrop = cx.listener(|a, _: &gpui::MouseDownEvent, _, cx| a.perm_answer(false, cx));
        Some(
            gpui::deferred(
                div()
                    .id("ma-perm-overlay")
                    .absolute()
                    .inset_0()
                    .bg(ca(0, 0, 0, 0.88))
                    .occlude()
                    .on_mouse_down(gpui::MouseButton::Left, backdrop)
                    .when_some(keys, |d, keys| {
                        let held = keys.clone();
                        d.track_focus(&keys).on_key_down(cx.listener(move |a, e: &gpui::KeyDownEvent, window, cx| {
                            if held.is_focused(window) && crate::kit::confirms(e) {
                                cx.stop_propagation();
                                a.perm_answer(true, cx);
                            }
                        }))
                    })
                    .child(crate::kit::stage("ma-perm-stage", 16., card)),
            )
            .with_priority(10)
            .into_any_element(),
        )
    }
}

fn nexus_search_look(slim: bool) -> crate::composer::Look {
    crate::composer::Look {
        family: RUBIK,
        size: px(if slim { 16. } else { 14. }),
        line_height: px(if slim { 20. } else { 17. }),
        weight: FontWeight::NORMAL,
        placeholder: c(if slim { 0x6f6f6f } else { 0xb2b2b2 }),
        ..crate::kit::field_look()
    }
}

fn program_refusal(why: crate::programs::Refused, name: String) -> SharedString {
    use crate::programs::Refused;
    match why {
        Refused::NotProgram => t::store_program_not_exe(),
        Refused::Missing => t::store_program_missing(name),
        Refused::NotExecutable => t::store_program_not_executable(name),
        Refused::NeedsWine => t::store_program_needs_wine(),
        Refused::Failed => t::store_program_failed(),
    }
    .into()
}
