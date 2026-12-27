//! How the app looks: the theme, Vector's light-to-black grounds, the composer colour, and
//! whether every device wears the same.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use vector_core::synced_prefs::{self, Pref, ThemePref};

use crate::backend::{self, prefs};

/// Vector's grounds, light to pitch black: the id, its swatch, and what colours are painted over.
pub const VARIANTS: [(&str, u32, Option<u32>); 6] = [
    ("light", 0xd9d9d9, Some(0xfbfbfb)),
    ("grey", 0x464646, Some(0x464646)),
    ("slate", 0x333333, Some(0x333333)),
    ("charcoal", 0x171717, Some(0x171717)),
    ("black", 0x0c0c0c, None),
    ("pitch", 0x000000, Some(0x000000)),
];

const THEME: &str = "theme";
const VARIANT: &str = "theme_variant";
const DARK: &str = "theme_dark";
const DEVICE: &str = "theme_device";
const COMPOSER: &str = "composer_colour";

static SYSTEM_DARK: AtomicBool = AtomicBool::new(true);

/// The look last worn, kept beside the accounts: the first frames come before any can be read.
static REMEMBERED: Mutex<String> = Mutex::new(String::new());

fn remembered_path() -> Option<std::path::PathBuf> {
    vector_core::db::get_app_data_dir().ok().map(|d| d.join("look"))
}

fn variant(id: &str) -> &'static str {
    VARIANTS.iter().find(|v| v.0 == id).map_or("black", |v| v.0)
}

fn composer(id: &str) -> &'static str {
    crate::theme::COMPOSERS.iter().find(|c| c.0 == id).map_or("green", |c| c.0)
}

/// The look's settings, without the sync switch: that travels in the synced document.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub theme: String,
    pub variant: &'static str,
    /// The ground a dark device wears.
    pub dark: &'static str,
    pub device: bool,
    pub composer: &'static str,
}

impl Default for Look {
    fn default() -> Self {
        Self { theme: "vector".into(), variant: "black", dark: "black", device: false, composer: "green" }
    }
}

impl Look {
    pub fn stored() -> Self {
        let Ok(theme) = vector_core::db::settings::get_sql_setting_strict(THEME) else {
            return Self::remembered();
        };
        let get = |k: &'static str| prefs::sql(k).unwrap_or_default();
        let theme = theme.unwrap_or_default();
        Self {
            theme: if theme.is_empty() { "vector".into() } else { theme },
            variant: variant(&get(VARIANT)),
            dark: variant(&get(DARK)),
            device: get(DEVICE) == "true",
            composer: composer(&get(COMPOSER)),
        }
    }

    pub fn store(&self) {
        prefs::set_sql(THEME, self.theme.clone());
        prefs::set_sql(VARIANT, self.variant.to_string());
        prefs::set_sql(DARK, self.dark.to_string());
        prefs::set_sql(DEVICE, self.device.to_string());
        prefs::set_sql(COMPOSER, self.composer.to_string());
    }

    fn line(&self) -> String {
        format!("{} {} {} {} {}", self.theme, self.variant, self.dark, self.device, self.composer)
    }

    fn parse(line: &str) -> Self {
        let mut at = line.split_whitespace();
        let mut next = || at.next().unwrap_or_default();
        let theme = next();
        Self {
            theme: if theme.is_empty() { "vector".into() } else { theme.into() },
            variant: variant(next()),
            dark: variant(next()),
            device: next() == "true",
            composer: composer(next()),
        }
    }

    fn remembered() -> Self {
        Self::parse(&remembered_path().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default())
    }

    fn remember(&self) {
        let line = self.line();
        let mut last = REMEMBERED.lock().unwrap_or_else(|e| e.into_inner());
        if *last != line
            && let Some(path) = remembered_path()
            && std::fs::write(path, &line).is_ok()
        {
            *last = line;
        }
    }

    /// Choose a ground by hand, which leaves the device's mode behind.
    pub fn pick_variant(&mut self, id: &str) {
        self.variant = variant(id);
        if self.variant != "light" {
            self.dark = self.variant;
        }
        self.device = false;
        self.theme = "vector".into();
    }

    pub fn pick_composer(&mut self, id: &str) {
        self.composer = composer(id);
    }

    /// The ground worn now: a custom theme brings its own, and the device's mode beats the choice.
    pub fn worn(&self, system_dark: bool) -> &'static str {
        match (self.device, system_dark) {
            (true, false) => "light",
            (true, true) => self.dark,
            (false, _) => self.variant,
        }
    }

    /// Put it on. Returns whether anything changed: windows redraw whole if so.
    pub fn wear(&self) -> bool {
        let worn = self.worn(SYSTEM_DARK.load(Ordering::Relaxed));
        let ground = VARIANTS.iter().find(|v| v.0 == worn).and_then(|v| v.2);
        self.remember();
        crate::theme::set_look(&self.theme, self.composer, ground)
    }

    fn document(&self, sync: bool) -> ThemePref {
        let mut doc = synced_prefs::load_theme();
        doc.v = 1;
        doc.sync = sync;
        doc.theme = self.theme.clone();
        doc.variant = self.variant.into();
        doc.dark = self.dark.into();
        doc.device = self.device;
        doc.composer = self.composer.into();
        doc
    }

    fn of(doc: &ThemePref) -> Self {
        Self {
            theme: if doc.theme.is_empty() { "vector".into() } else { doc.theme.clone() },
            variant: variant(&doc.variant),
            dark: variant(&doc.dark),
            device: doc.device,
            composer: composer(&doc.composer),
        }
    }
}

pub fn is_dark(appearance: gpui::WindowAppearance) -> bool {
    matches!(appearance, gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark)
}

/// The device's light or dark mode. Returns whether what is worn changed.
pub fn set_system_dark(dark: bool) -> bool {
    SYSTEM_DARK.swap(dark, Ordering::Relaxed) != dark
}

pub fn syncing() -> bool {
    synced_prefs::load_theme().sync
}

/// Send a change to the other devices, when they are to wear the same.
pub fn changed(look: &Look) {
    if syncing() {
        publish(look.document(true));
    }
}

fn publish(doc: ThemePref) {
    let _ = backend::run(async move {
        if let Err(e) = synced_prefs::save_theme(&doc) {
            vector_core::log_warn!("[Theme] saving failed: {e}");
        }
    });
}

/// Turn syncing on or off for every device. Turning it on never writes over a look another
/// device is already sharing: that one is adopted instead.
pub async fn set_syncing(on: bool, look: Look) {
    if on {
        if let Some(client) = vector_core::state::nostr_client()
            && let Some(json) = synced_prefs::hydrate_one(&client, Pref::Theme).await
        {
            let theirs = ThemePref::from_json(&json);
            if theirs.sync {
                adopt(&theirs);
                vector_core::emit_event("theme_synced", &());
                return;
            }
        }
    }
    if let Err(e) = synced_prefs::save_theme(&look.document(on)) {
        vector_core::log_warn!("[Theme] saving failed: {e}");
    }
    vector_core::emit_event("theme_synced", &());
}

/// Another device's document arrived: wear it if it is shared.
pub fn adopt(doc: &ThemePref) {
    if doc.sync {
        Look::of(doc).store();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_device_mode_beats_the_chosen_ground_and_keeps_the_chosen_dark() {
        let mut look = Look::default();
        look.pick_variant("slate");
        look.pick_variant("light");
        assert_eq!((look.variant, look.dark), ("light", "slate"));
        look.device = true;
        assert_eq!((look.worn(true), look.worn(false)), ("slate", "light"));
        look.pick_variant("grey");
        assert!(!look.device && look.worn(false) == "grey");
    }

    #[test]
    fn the_remembered_line_reads_back() {
        let mut look = Look::default();
        look.pick_variant("light");
        look.pick_composer("grey");
        look.device = true;
        assert_eq!(Look::parse(&look.line()), look);
        assert_eq!(Look::parse(""), Look::default());
    }

    #[test]
    fn a_document_reads_back_and_unknown_choices_fall_back() {
        let mut look = Look::default();
        look.pick_variant("charcoal");
        look.pick_composer("grey");
        assert_eq!(Look::of(&look.document(true)), look);
        let odd = ThemePref { variant: "neon".into(), composer: "puce".into(), ..Default::default() };
        assert_eq!(Look::of(&odd), Look::default());
    }
}
