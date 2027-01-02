//! Discord's limits, checked when a bot builds a message and again when a client reads one.

use super::model::*;
use std::collections::HashSet;

pub const MAX_ACTION_ROWS: usize = 5;
pub const MAX_ROW_BUTTONS: usize = 5;
pub const MAX_SELECT_OPTIONS: usize = 25;
pub const MAX_SELECT_VALUES: u8 = 25;
pub const MAX_CUSTOM_ID: usize = 100;
pub const MAX_BUTTON_LABEL: usize = 80;
pub const MAX_URL: usize = 512;
pub const MAX_PLACEHOLDER: usize = 150;
pub const MAX_OPTION_TEXT: usize = 100;
pub const MAX_EMBEDS: usize = 10;
pub const MAX_EMBED_TOTAL: usize = 6000;
pub const MAX_EMBED_TITLE: usize = 256;
pub const MAX_EMBED_DESCRIPTION: usize = 4096;
pub const MAX_EMBED_FIELDS: usize = 25;
pub const MAX_FIELD_NAME: usize = 256;
pub const MAX_FIELD_VALUE: usize = 1024;
pub const MAX_FOOTER: usize = 2048;
pub const MAX_AUTHOR: usize = 256;
pub const MAX_V2_TOTAL: usize = 40;
/// Discord bounds a layout by its total alone.
pub const MAX_V2_TOP: usize = MAX_V2_TOTAL;
pub const MAX_TEXT_DISPLAY_TOTAL: usize = 4000;
pub const MAX_GALLERY: usize = 10;
pub const MAX_MEDIA_DESCRIPTION: usize = 1024;
pub const MAX_TEXT_INPUT: u16 = 4000;
pub const MAX_INPUT_PLACEHOLDER: usize = 100;
pub const MAX_MODAL_TITLE: usize = 45;
pub const MAX_MODAL_TOP: usize = 5;
pub const MAX_LABEL: usize = 45;
pub const MAX_LABEL_DESCRIPTION: usize = 100;
pub const MAX_UPLOAD_FILES: u8 = 10;
/// The largest file a form takes.
pub const MAX_FORM_FILE_BYTES: u64 = 25 * 1024 * 1024;
pub const MAX_CHOICES: usize = 10;
pub const MAX_COLLAPSIBLE_ITEMS: usize = 10;
pub const MAX_COLLAPSIBLE_TEXT: usize = 100;
/// Groups in an overflow menu, and items across all of them.
pub const MAX_MENU_ITEMS: usize = 8;

fn chars(s: &str) -> usize {
    s.chars().count()
}

fn max_len(what: &str, s: &str, max: usize) -> Result<(), String> {
    if chars(s) > max {
        return Err(format!("{what} is longer than {max} characters"));
    }
    Ok(())
}

fn opt_len(what: &str, s: Option<&str>, max: usize) -> Result<(), String> {
    s.map_or(Ok(()), |s| max_len(what, s, max))
}

/// A link a user may be sent to: web links and Vector's own.
pub fn link_ok(url: &str) -> bool {
    let lower = url.get(..8).unwrap_or(url).to_ascii_lowercase();
    lower.starts_with("https://") || lower.starts_with("http://") || lower.starts_with("vector:") || lower.starts_with("nostr:")
}

/// Media a message shows: an attachment of the same message, or a web image.
pub fn media_ok(url: &str) -> bool {
    let lower = url.get(..13).unwrap_or(url).to_ascii_lowercase();
    lower.starts_with("attachment://") || lower.starts_with("https://") || lower.starts_with("http://")
}

fn media(what: &str, url: &str) -> Result<(), String> {
    if !media_ok(url) || chars(url) > MAX_URL {
        return Err(format!("{what} must be an https:// or attachment:// URL of at most {MAX_URL} characters"));
    }
    Ok(())
}

struct Check {
    custom_ids: HashSet<Box<str>>,
    ids: HashSet<u32>,
    total: usize,
    text: usize,
    modal: bool,
}

impl Check {
    fn new(modal: bool) -> Self {
        Check { custom_ids: HashSet::new(), ids: HashSet::new(), total: 0, text: 0, modal }
    }

    fn custom_id(&mut self, id: &str) -> Result<(), String> {
        if id.is_empty() || chars(id) > MAX_CUSTOM_ID {
            return Err(format!("custom_id must be 1 to {MAX_CUSTOM_ID} characters"));
        }
        if !self.custom_ids.insert(id.into()) {
            return Err(format!("custom_id \"{id}\" is used twice"));
        }
        Ok(())
    }

    fn values(&self, what: &str, min: u8, max: u8, cap: u8) -> Result<(), String> {
        if min > max || max > cap || max == 0 {
            return Err(format!("{what}: min_values {min} / max_values {max} must satisfy 0 <= min <= max <= {cap}, max >= 1"));
        }
        Ok(())
    }

    fn select_common(&self, placeholder: Option<&str>) -> Result<(), String> {
        opt_len("select placeholder", placeholder, MAX_PLACEHOLDER)
    }

    fn choices(&self, options: &[ChoiceOption], min: usize) -> Result<(), String> {
        if options.len() < min || options.len() > MAX_CHOICES {
            return Err(format!("needs {min} to {MAX_CHOICES} options"));
        }
        let mut seen = HashSet::new();
        for o in options {
            max_len("option value", &o.value, MAX_OPTION_TEXT)?;
            max_len("option label", &o.label, MAX_OPTION_TEXT)?;
            opt_len("option description", o.description.as_deref(), MAX_OPTION_TEXT)?;
            if !seen.insert(&*o.value) {
                return Err(format!("option value \"{}\" is used twice", o.value));
            }
        }
        Ok(())
    }

    fn node(&mut self, c: &Component) -> Result<(), String> {
        self.total += 1;
        let id = c.id();
        if id != 0 && !self.ids.insert(id) {
            return Err(format!("component id {id} is used twice"));
        }
        let modal_only = matches!(
            c,
            Component::TextInput(_) | Component::Label { .. } | Component::FileUpload { .. } | Component::RadioGroup { .. } | Component::CheckboxGroup { .. } | Component::Checkbox { .. } | Component::ColorPicker { .. }
        );
        if modal_only && !self.modal {
            return Err(format!("component type {} only goes in a modal", c.kind()));
        }
        match c {
            Component::ActionRow { components, .. } => {
                let buttons = components.iter().filter(|c| matches!(c, Component::Button(_) | Component::OverflowMenu { .. })).count();
                let selects = components.iter().filter(|c| matches!(c, Component::StringSelect(_) | Component::EntitySelect(_))).count();
                let inputs = components.iter().filter(|c| matches!(c, Component::TextInput(_))).count();
                let ok = if self.modal {
                    (inputs == 1 || selects == 1) && components.len() == 1
                } else {
                    (buttons >= 1 && buttons == components.len() && buttons <= MAX_ROW_BUTTONS) || (selects == 1 && components.len() == 1)
                };
                for k in components {
                    self.node(k)?;
                }
                if !ok {
                    return Err(format!("an action row holds 1 to {MAX_ROW_BUTTONS} buttons or one select"));
                }
            }
            Component::Button(b) => {
                opt_len("button label", b.label.as_deref(), MAX_BUTTON_LABEL)?;
                if b.label.is_none() && b.emoji.is_none() {
                    return Err("a button needs a label or an emoji".into());
                }
                match b.style {
                    ButtonStyle::Link => {
                        let url = b.url.as_deref().ok_or("a link button needs a url")?;
                        if b.custom_id.is_some() {
                            return Err("a link button has no custom_id".into());
                        }
                        if !link_ok(url) || chars(url) > MAX_URL {
                            return Err("a link button's url must be http(s), vector: or nostr:".into());
                        }
                    }
                    ButtonStyle::Premium => return Err("premium buttons are not supported".into()),
                    _ => {
                        if b.url.is_some() {
                            return Err("only link buttons have a url".into());
                        }
                        self.custom_id(b.custom_id.as_deref().ok_or("a button needs a custom_id")?)?;
                    }
                }
            }
            Component::StringSelect(s) => {
                self.custom_id(&s.custom_id)?;
                self.select_common(s.placeholder.as_deref())?;
                if s.options.is_empty() || s.options.len() > MAX_SELECT_OPTIONS {
                    return Err(format!("a select needs 1 to {MAX_SELECT_OPTIONS} options"));
                }
                self.values("string select", s.min_values, s.max_values, (s.options.len() as u8).min(MAX_SELECT_VALUES))?;
                let mut seen = HashSet::new();
                for o in &s.options {
                    max_len("option label", &o.label, MAX_OPTION_TEXT)?;
                    max_len("option value", &o.value, MAX_OPTION_TEXT)?;
                    opt_len("option description", o.description.as_deref(), MAX_OPTION_TEXT)?;
                    if !seen.insert(&*o.value) {
                        return Err(format!("option value \"{}\" is used twice", o.value));
                    }
                }
            }
            Component::EntitySelect(s) => {
                self.custom_id(&s.custom_id)?;
                self.select_common(s.placeholder.as_deref())?;
                self.values("select", s.min_values, s.max_values, MAX_SELECT_VALUES)?;
                if s.default_values.len() > s.max_values as usize {
                    return Err("more default values than max_values".into());
                }
            }
            Component::TextInput(t) => {
                self.custom_id(&t.custom_id)?;
                opt_len("text input label", t.label.as_deref(), MAX_LABEL)?;
                opt_len("text input placeholder", t.placeholder.as_deref(), MAX_INPUT_PLACEHOLDER)?;
                opt_len("text input value", t.value.as_deref(), MAX_TEXT_INPUT as usize)?;
                let (min, max) = (t.min_length.unwrap_or(0), t.max_length.unwrap_or(MAX_TEXT_INPUT));
                if min > max || max > MAX_TEXT_INPUT || max == 0 {
                    return Err(format!("text input lengths must satisfy 0 <= min <= max <= {MAX_TEXT_INPUT}"));
                }
            }
            Component::Section { components, accessory, .. } => {
                if components.is_empty() || components.len() > 3 || !components.iter().all(|c| matches!(c, Component::TextDisplay { .. })) {
                    return Err("a section holds 1 to 3 text displays".into());
                }
                if !matches!(**accessory, Component::Button(_) | Component::Thumbnail { .. } | Component::OverflowMenu { .. }) {
                    return Err("a section's accessory is a button, a thumbnail or an overflow menu".into());
                }
                for k in components {
                    self.node(k)?;
                }
                self.node(accessory)?;
            }
            Component::TextDisplay { content, .. } => {
                self.text += chars(content);
            }
            Component::Thumbnail { url, description, .. } => {
                media("thumbnail", url)?;
                opt_len("thumbnail description", description.as_deref(), MAX_MEDIA_DESCRIPTION)?;
            }
            Component::MediaGallery { items, .. } => {
                if items.is_empty() || items.len() > MAX_GALLERY {
                    return Err(format!("a media gallery holds 1 to {MAX_GALLERY} items"));
                }
                for it in items {
                    media("gallery item", &it.url)?;
                    opt_len("gallery description", it.description.as_deref(), MAX_MEDIA_DESCRIPTION)?;
                }
            }
            Component::File { url, .. } => {
                if !url.starts_with("attachment://") {
                    return Err("a file component points at an attachment:// of the message".into());
                }
            }
            Component::Separator { .. } => {}
            Component::Container { components, .. } => {
                for k in components {
                    if !matches!(
                        k,
                        Component::ActionRow { .. } | Component::TextDisplay { .. } | Component::Section { .. } | Component::MediaGallery { .. } | Component::Separator { .. } | Component::File { .. } | Component::Collapsible { .. }
                    ) {
                        return Err(format!("component type {} can't go in a container", k.kind()));
                    }
                    self.node(k)?;
                }
            }
            Component::Label { label, description, component, .. } => {
                max_len("label", label, MAX_LABEL)?;
                opt_len("label description", description.as_deref(), MAX_LABEL_DESCRIPTION)?;
                if !matches!(
                    **component,
                    Component::TextInput(_)
                        | Component::StringSelect(_)
                        | Component::EntitySelect(_)
                        | Component::FileUpload { .. }
                        | Component::RadioGroup { .. }
                        | Component::CheckboxGroup { .. }
                        | Component::Checkbox { .. }
                        | Component::ColorPicker { .. }
                ) {
                    return Err("a label wraps one input".into());
                }
                self.node(component)?;
            }
            Component::FileUpload { custom_id, min_values, max_values, file_types, .. } => {
                self.custom_id(custom_id)?;
                self.values("file upload", *min_values, *max_values, MAX_UPLOAD_FILES)?;
                if file_types.len() > 10 {
                    return Err("a file upload names at most 10 file types".into());
                }
            }
            Component::RadioGroup { custom_id, options, .. } => {
                self.custom_id(custom_id)?;
                self.choices(options, 2)?;
                if options.iter().filter(|o| o.default).count() > 1 {
                    return Err("a radio group has at most one default".into());
                }
            }
            Component::CheckboxGroup { custom_id, options, min_values, max_values, .. } => {
                self.custom_id(custom_id)?;
                self.choices(options, 1)?;
                self.values("checkbox group", *min_values, *max_values, options.len() as u8)?;
            }
            Component::Checkbox { custom_id, .. } => self.custom_id(custom_id)?,
            Component::Collapsible { items, .. } => {
                if items.is_empty() || items.len() > MAX_COLLAPSIBLE_ITEMS {
                    return Err(format!("a collapsible holds 1 to {MAX_COLLAPSIBLE_ITEMS} items"));
                }
                for it in items {
                    if it.label.is_empty() || it.description.as_deref().is_some_and(str::is_empty) || it.components.is_empty() {
                        return Err("a collapsible item needs a label and a component, and no empty description".into());
                    }
                    max_len("collapsible label", &it.label, MAX_COLLAPSIBLE_TEXT)?;
                    opt_len("collapsible description", it.description.as_deref(), MAX_COLLAPSIBLE_TEXT)?;
                    for k in &it.components {
                        if !matches!(
                            k,
                            Component::ActionRow { .. } | Component::TextDisplay { .. } | Component::Section { .. } | Component::MediaGallery { .. } | Component::Separator { .. } | Component::File { .. }
                        ) {
                            return Err(format!("component type {} can't go in a collapsible", k.kind()));
                        }
                        self.node(k)?;
                    }
                }
            }
            Component::OverflowMenu { groups, .. } => {
                let count: usize = groups.iter().map(|g| g.items.len()).sum();
                if groups.is_empty() || groups.iter().any(|g| g.items.is_empty()) || count > MAX_MENU_ITEMS {
                    return Err(format!("an overflow menu holds 1 to {MAX_MENU_ITEMS} items, and no empty group"));
                }
                for g in groups {
                    if g.label.as_deref().is_some_and(str::is_empty) {
                        return Err("a menu group's label can't be empty".into());
                    }
                    opt_len("menu group label", g.label.as_deref(), MAX_BUTTON_LABEL)?;
                    for k in &g.items {
                        if !matches!(k, Component::MenuItem(_)) {
                            return Err("an overflow menu holds menu action items".into());
                        }
                        self.node(k)?;
                    }
                }
            }
            Component::MenuItem(i) => {
                if i.label.is_empty() {
                    return Err("a menu item needs a label".into());
                }
                max_len("menu item label", &i.label, MAX_BUTTON_LABEL)?;
                opt_len("menu item description", i.description.as_deref(), MAX_OPTION_TEXT)?;
                if i.style == MenuItemStyle::Link {
                    let url = i.url.as_deref().ok_or("a link item needs a url")?;
                    if i.custom_id.is_some() {
                        return Err("a link item has no custom_id".into());
                    }
                    if !link_ok(url) || chars(url) > MAX_URL {
                        return Err("a link item's url must be http(s), vector: or nostr:".into());
                    }
                } else {
                    if i.url.is_some() {
                        return Err("only link items have a url".into());
                    }
                    self.custom_id(i.custom_id.as_deref().ok_or("a menu item needs a custom_id")?)?;
                }
            }
            Component::ColorPicker { custom_id, default, .. } => {
                self.custom_id(custom_id)?;
                if default.is_some_and(|c| c > 0xFF_FFFF) {
                    return Err("a colour is 0x000000 to 0xFFFFFF".into());
                }
            }
            Component::Unknown { .. } => {}
        }
        Ok(())
    }
}

fn embed(e: &Embed) -> Result<usize, String> {
    opt_len("embed title", e.title.as_deref(), MAX_EMBED_TITLE)?;
    opt_len("embed description", e.description.as_deref(), MAX_EMBED_DESCRIPTION)?;
    if e.fields.len() > MAX_EMBED_FIELDS {
        return Err(format!("an embed has at most {MAX_EMBED_FIELDS} fields"));
    }
    let mut total = e.title.as_deref().map_or(0, chars) + e.description.as_deref().map_or(0, chars);
    for f in &e.fields {
        max_len("field name", &f.name, MAX_FIELD_NAME)?;
        max_len("field value", &f.value, MAX_FIELD_VALUE)?;
        total += chars(&f.name) + chars(&f.value);
    }
    if let Some(f) = &e.footer {
        max_len("embed footer", &f.text, MAX_FOOTER)?;
        total += chars(&f.text);
        if let Some(u) = &f.icon_url {
            media("footer icon", u)?;
        }
    }
    if let Some(a) = &e.author {
        max_len("embed author", &a.name, MAX_AUTHOR)?;
        total += chars(&a.name);
        if let Some(u) = &a.icon_url {
            media("author icon", u)?;
        }
        if a.url.as_deref().is_some_and(|u| !link_ok(u)) {
            return Err("embed author url must be http(s)".into());
        }
    }
    if e.url.as_deref().is_some_and(|u| !link_ok(u)) {
        return Err("embed url must be http(s)".into());
    }
    for u in [&e.image, &e.thumbnail].into_iter().flatten() {
        media("embed image", u)?;
    }
    Ok(total)
}

/// Whether a message's tree keeps Discord's rules.
pub fn validate(c: &Components) -> Result<(), String> {
    let mut check = Check::new(false);
    if c.v2 {
        if !c.embeds.is_empty() {
            return Err("a Components V2 message has no embeds".into());
        }
        if c.components.is_empty() || c.components.len() > MAX_V2_TOP {
            return Err(format!("a Components V2 message has 1 to {MAX_V2_TOP} top-level components"));
        }
        for k in &c.components {
            if !matches!(
                k,
                Component::ActionRow { .. }
                    | Component::Section { .. }
                    | Component::TextDisplay { .. }
                    | Component::MediaGallery { .. }
                    | Component::File { .. }
                    | Component::Separator { .. }
                    | Component::Container { .. }
                    | Component::Collapsible { .. }
            ) {
                return Err(format!("component type {} can't be top-level", k.kind()));
            }
            check.node(k)?;
        }
        if check.total > MAX_V2_TOTAL {
            return Err(format!("a Components V2 message has at most {MAX_V2_TOTAL} components"));
        }
        if check.text > MAX_TEXT_DISPLAY_TOTAL {
            return Err(format!("text displays hold at most {MAX_TEXT_DISPLAY_TOTAL} characters together"));
        }
        return Ok(());
    }
    if c.embeds.len() > MAX_EMBEDS {
        return Err(format!("a message has at most {MAX_EMBEDS} embeds"));
    }
    let mut total = 0;
    for e in &c.embeds {
        total += embed(e)?;
    }
    if total > MAX_EMBED_TOTAL {
        return Err(format!("embeds hold at most {MAX_EMBED_TOTAL} characters together"));
    }
    if c.components.len() > MAX_ACTION_ROWS {
        return Err(format!("a message has at most {MAX_ACTION_ROWS} action rows"));
    }
    for k in &c.components {
        if !matches!(k, Component::ActionRow { .. }) {
            return Err("without the Components V2 flag, only action rows go at the top".into());
        }
        check.node(k)?;
        let mut menus = false;
        k.walk(&mut |c| menus |= matches!(c, Component::OverflowMenu { .. }));
        if menus {
            return Err("an overflow menu needs the Components V2 flag".into());
        }
    }
    Ok(())
}

/// Whether a modal keeps Discord's rules.
pub fn validate_modal(m: &Modal) -> Result<(), String> {
    if m.custom_id.is_empty() || chars(&m.custom_id) > MAX_CUSTOM_ID {
        return Err(format!("modal custom_id must be 1 to {MAX_CUSTOM_ID} characters"));
    }
    if m.title.is_empty() {
        return Err("a modal needs a title".into());
    }
    max_len("modal title", &m.title, MAX_MODAL_TITLE)?;
    if m.components.is_empty() || m.components.len() > MAX_MODAL_TOP {
        return Err(format!("a modal has 1 to {MAX_MODAL_TOP} top-level components"));
    }
    let mut check = Check::new(true);
    for k in &m.components {
        if !matches!(k, Component::Label { .. } | Component::TextDisplay { .. } | Component::ActionRow { .. }) {
            return Err(format!("component type {} can't be top-level in a modal", k.kind()));
        }
        check.node(k)?;
    }
    if check.text > MAX_TEXT_DISPLAY_TOTAL {
        return Err(format!("text displays hold at most {MAX_TEXT_DISPLAY_TOTAL} characters together"));
    }
    Ok(())
}
