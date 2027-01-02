//! Vector Web's Back and Forward: one history entry per place, addressed in the deep-link grammar.
//! The bottom entry is a guard, where Back closes what's open before it leaves the page.

/// What a change of place does to the browser's history.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Step {
    Stay,
    Replace,
    Push,
    /// Back onto the entry below, which already names the new place.
    Pop,
}

/// `at` is the current entry's place and `below` the one under it.
#[cfg_attr(not(target_family = "wasm"), allow(dead_code))]
pub(crate) fn step(at: &str, below: Option<&str>, new: &str) -> Step {
    if at == new {
        return Step::Stay;
    }
    // A Community lands on its channel, and Settings categories are tabs of one page.
    let landed = at.starts_with("go/c/") && new.strip_prefix(at).is_some_and(|rest| rest.starts_with('/'));
    if landed || (at.starts_with("settings/") && new.starts_with("settings/")) {
        return Step::Replace;
    }
    // Closing a page, or leaving a chat for the list, is the way back and not one more step.
    let page = ["settings", "profile/", "nexus", "hub"].iter().any(|p| at.starts_with(p));
    if below == Some(new) && (page || new.is_empty()) {
        return Step::Pop;
    }
    Step::Push
}

#[cfg(target_family = "wasm")]
pub(crate) use browser::*;

#[cfg(target_family = "wasm")]
mod browser {
    use super::{Step, step};
    use std::cell::RefCell;
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};

    const KEY: &str = "vectorNav"; // i18n-exempt: a storage key

    #[derive(Default)]
    struct Nav {
        /// Marks this login's entries: an older login's are never reopened.
        token: String,
        at: usize,
        places: Vec<Option<String>>,
        /// A traversal of our own is on its way.
        expect: bool,
        /// Stepping over an entry that can't be shown: nothing is written until the next lands.
        passing: bool,
        /// The next place written takes over the current entry.
        replace: bool,
        account: String,
    }

    thread_local!(static NAV: RefCell<Nav> = RefCell::default());

    /// What a popstate landed on.
    pub(crate) enum Landed {
        /// Our own traversal arriving on the entry for this place.
        Ours(String),
        /// A typed or followed address.
        Link(String),
        /// The guard under every place, and any entry from before a logout or account switch.
        Root,
        /// Another place, `forward` of or behind the one showing, `back` entries from it.
        /// `passed` when an entry was stepped over to reach it.
        Place { place: String, forward: bool, back: i32, passed: bool },
    }

    fn history() -> Option<web_sys::History> {
        web_sys::window()?.history().ok()
    }

    fn address(place: &str) -> Option<String> {
        let location = web_sys::window()?.location();
        let (path, search) = (location.pathname().ok()?, location.search().ok()?);
        Some(if place.is_empty() { format!("{path}{search}") } else { format!("{path}{search}#{place}") })
    }

    fn hash() -> String {
        let hash = web_sys::window().and_then(|w| w.location().hash().ok()).unwrap_or_default();
        hash.strip_prefix('#').unwrap_or(&hash).to_string()
    }

    fn get(target: &JsValue, key: &str) -> JsValue {
        js_sys::Reflect::get(target, &key.into()).unwrap_or(JsValue::UNDEFINED)
    }

    fn entry(token: &str, at: usize) -> JsValue {
        let state = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&state, &KEY.into(), &token.into());
        let _ = js_sys::Reflect::set(&state, &"at".into(), &(at as f64).into());
        state.into()
    }

    fn read(state: &JsValue) -> Option<(String, usize)> {
        if !state.is_object() {
            return None;
        }
        Some((get(state, KEY).as_string()?, get(state, "at").as_f64()? as usize))
    }

    /// Kept for the tab, so a reload's entries still count as this login's.
    fn token(fresh: bool) -> String {
        let storage = web_sys::window().map(|w| get(&w, "sessionStorage")).unwrap_or(JsValue::UNDEFINED);
        let call = |name: &str| get(&storage, name).dyn_into::<js_sys::Function>().ok();
        if !fresh && let Some(kept) = call("getItem").and_then(|f| f.call1(&storage, &KEY.into()).ok()?.as_string()) {
            return kept;
        }
        let token = format!("{:x}", (js_sys::Math::random() * 2f64.powi(52)) as u64);
        if let Some(set) = call("setItem") {
            let _ = set.call2(&storage, &KEY.into(), &token.as_str().into());
        }
        token
    }

    impl Nav {
        fn token(&mut self) -> String {
            if self.token.is_empty() {
                self.token = token(false);
            }
            self.token.clone()
        }

        fn put(&mut self, at: usize, place: &str) {
            if self.places.len() <= at {
                self.places.resize(at + 1, None);
            }
            self.places[at] = Some(place.to_string());
            self.at = at;
        }
    }

    /// An iOS Home Screen app's edge swipe is Back, and would fight the app's own swipe.
    fn ios_standalone() -> bool {
        web_sys::window().is_some_and(|w| get(&w.navigator(), "standalone").as_bool() == Some(true))
    }

    /// Calls `landed` for every traversal, and lays the guard on the first touch or key.
    pub(crate) fn listen(landed: impl Fn(Landed) + 'static) {
        let Some(window) = web_sys::window() else { return };
        let popstate = Closure::<dyn FnMut(JsValue)>::new(move |event: JsValue| landed(land(&get(&event, "state"))));
        let _ = window.add_event_listener_with_callback("popstate", popstate.as_ref().unchecked_ref());
        popstate.forget();
        // A browser skips entries pushed with no touch or key behind them.
        let arm = Closure::<dyn FnMut()>::new(guard);
        for kind in ["pointerdown", "keydown"] {
            let _ = window.add_event_listener_with_callback_and_bool(kind, arm.as_ref().unchecked_ref(), true);
        }
        arm.forget();
    }

    fn guard() {
        if ios_standalone() {
            return;
        }
        NAV.with_borrow_mut(|nav| {
            let Some(history) = history() else { return };
            let token = nav.token();
            let ours = history.state().ok().and_then(|s| read(&s)).is_some_and(|(t, at)| t == token && at > 0);
            if nav.expect || ours {
                return;
            }
            let place = hash();
            let Some(url) = address(&place) else { return };
            let _ = history.replace_state_with_url(&entry(&token, 0), "", Some(&url));
            if history.push_state_with_url(&entry(&token, 1), "", Some(&url)).is_ok() {
                nav.put(0, &place);
                nav.put(1, &place);
            }
        })
    }

    fn land(state: &JsValue) -> Landed {
        NAV.with_borrow_mut(|nav| {
            let token = nav.token();
            let place = hash();
            let expected = std::mem::take(&mut nav.expect);
            let passed = std::mem::take(&mut nav.passing);
            match read(state) {
                None => {
                    let at = nav.at + 1;
                    nav.places.truncate(at);
                    nav.put(at, &place);
                    nav.replace = true;
                    if let (Some(history), Some(url)) = (history(), address(&place)) {
                        let _ = history.replace_state_with_url(&entry(&token, at), "", Some(&url));
                    }
                    Landed::Link(place)
                }
                Some((theirs, _)) if theirs != token => {
                    nav.places.clear();
                    nav.put(0, "");
                    if let (Some(history), Some(url)) = (history(), address("")) {
                        let _ = history.replace_state_with_url(&entry(&token, 0), "", Some(&url));
                    }
                    Landed::Root
                }
                Some((_, at)) if expected => {
                    nav.at = at;
                    nav.replace = true;
                    Landed::Ours(place)
                }
                Some((_, 0)) => {
                    nav.at = 0;
                    Landed::Root
                }
                Some((_, at)) => {
                    let (forward, back) = (at > nav.at, nav.at as i32 - at as i32);
                    nav.put(at, &place);
                    Landed::Place { place, forward, back, passed }
                }
            }
        })
    }

    /// Writes where the app now is.
    pub(crate) fn show(place: &str, account: &str) {
        let switched = NAV.with_borrow_mut(|nav| {
            let switched = !nav.account.is_empty() && nav.account != account;
            nav.account = account.to_string();
            switched
        });
        if switched {
            forget();
        }
        NAV.with_borrow_mut(|nav| {
            if nav.expect || nav.passing {
                return;
            }
            let Some(history) = history() else { return };
            let token = nav.token();
            let kept = history.state().ok().and_then(|s| read(&s)).filter(|(t, _)| *t == token);
            let replace = std::mem::take(&mut nav.replace);
            let at = kept.as_ref().map_or(0, |(_, at)| *at);
            let known = nav.places.get(at).cloned().flatten();
            let what = match known {
                _ if kept.is_none() || replace || ios_standalone() => Step::Replace,
                Some(known) => {
                    let below = at.checked_sub(1).and_then(|b| nav.places.get(b)).and_then(|p| p.as_deref());
                    step(&known, below.filter(|_| at > 1), place)
                }
                // A reload: the entry is taken over by wherever the app opened.
                None => Step::Replace,
            };
            let Some(url) = address(place) else { return };
            match what {
                Step::Stay => nav.put(at, place),
                Step::Replace => {
                    if hash() != place || kept.is_none() {
                        let _ = history.replace_state_with_url(&entry(&token, at), "", Some(&url));
                    }
                    nav.put(at, place);
                }
                Step::Push => {
                    if history.push_state_with_url(&entry(&token, at + 1), "", Some(&url)).is_ok() {
                        nav.places.truncate(at + 1);
                        nav.put(at + 1, place);
                    }
                }
                Step::Pop => {
                    nav.expect = history.back().is_ok();
                }
            }
        })
    }

    pub(crate) fn replace_next() {
        NAV.with_borrow_mut(|nav| nav.replace = true);
    }

    /// Moves `entries` through history as the app's own doing.
    pub(crate) fn go(entries: i32) {
        NAV.with_borrow_mut(|nav| {
            nav.expect = history().is_some_and(|h| h.go_with_delta(entries).is_ok());
        })
    }

    /// Out of the page, from the guard.
    pub(crate) fn leave() {
        if let Some(history) = history() {
            let _ = history.back();
        }
    }

    /// Steps over an entry the way it was reached. With nothing further that way, the entry is
    /// taken over by the place showing.
    pub(crate) fn pass(forward: bool) {
        NAV.with_borrow_mut(|nav| {
            let Some(history) = history() else { return };
            if forward && nav.at + 1 >= nav.places.len() {
                nav.replace = true;
            } else {
                nav.passing = if forward { history.forward() } else { history.back() }.is_ok();
            }
        })
    }

    /// After the guard took the press: a fresh entry to come Back from.
    pub(crate) fn rearm() {
        guard();
        NAV.with_borrow_mut(|nav| nav.replace = true);
    }

    /// A logout or account switch: nothing from before is reopened, and the address is bare.
    pub(crate) fn forget() {
        NAV.with_borrow_mut(|nav| {
            let account = std::mem::take(&mut nav.account);
            *nav = Nav { token: token(true), account, ..Nav::default() };
            if let (Some(history), Some(url)) = (history(), address("")) {
                let _ = history.replace_state_with_url(&entry(&nav.token, 0), "", Some(&url));
            }
            nav.put(0, "");
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_place_is_one_step() {
        assert_eq!(step("", None, "dm/a"), Step::Push);
        assert_eq!(step("dm/a", Some(""), "dm/a"), Step::Stay);
        assert_eq!(step("dm/a", Some(""), "go/c/x"), Step::Push);
        assert_eq!(step("go/c/x", Some("dm/a"), "go/c/x/y"), Step::Replace);
        assert_eq!(step("go/c/x/y", Some("dm/a"), "go/c/x/z"), Step::Push);
        assert_eq!(step("settings/appearance", Some("dm/a"), "settings/privacy"), Step::Replace);
        assert_eq!(step("settings", Some("dm/a"), "settings/privacy"), Step::Push);
    }

    #[test]
    fn closing_a_page_or_leaving_for_the_list_goes_back() {
        assert_eq!(step("settings/appearance", Some("dm/a"), "dm/a"), Step::Pop);
        assert_eq!(step("profile/a", Some("go/c/x/y"), "go/c/x/y"), Step::Pop);
        assert_eq!(step("dm/a", Some(""), ""), Step::Pop);
        // Chats picked in turn are each a step, as they were visited.
        assert_eq!(step("dm/b", Some("dm/a"), "dm/a"), Step::Push);
    }
}
