//! Discord's JSON shapes in and out, so a payload copied from a Discord bot works as-is.

use super::model::*;
use serde_json::{json, Map, Value};

fn s(v: &Value, k: &str) -> Option<Box<str>> {
    v.get(k)?.as_str().map(Into::into)
}

fn req(v: &Value, k: &str) -> Result<Box<str>, String> {
    s(v, k).ok_or_else(|| format!("missing \"{k}\""))
}

fn b(v: &Value, k: &str, default: bool) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(default)
}

fn n(v: &Value, k: &str) -> Option<u64> {
    v.get(k)?.as_u64()
}

fn small(v: &Value, k: &str, default: u8) -> Result<u8, String> {
    match n(v, k) {
        Some(x) => u8::try_from(x).map_err(|_| format!("\"{k}\" out of range")),
        None => Ok(default),
    }
}

fn id(v: &Value) -> u32 {
    n(v, "id").and_then(|x| u32::try_from(x).ok()).unwrap_or(0)
}

/// An id Discord sends as a snowflake string or number; Vector's are npubs or hex.
fn any_id(v: &Value) -> Option<Box<str>> {
    match v {
        Value::String(s) => Some(s.as_str().into()),
        Value::Number(n) => Some(n.to_string().into()),
        _ => None,
    }
}

fn emoji_in(v: Option<&Value>) -> Option<Emoji> {
    let v = v?;
    let name = s(v, "name")?;
    // Discord custom emoji ids mean nothing here; Vector custom emoji carry their image URL.
    let url = s(v, "url");
    Some(Emoji { name, url, animated: b(v, "animated", false) })
}

fn media_url(v: &Value, k: &str) -> Option<Box<str>> {
    match v.get(k)? {
        Value::String(s) => Some(s.as_str().into()),
        m => s(m, "url"),
    }
}

fn list<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

fn choice_options_in(v: &Value) -> Result<Vec<ChoiceOption>, String> {
    list(v, "options")
        .iter()
        .map(|o| {
            Ok(ChoiceOption {
                value: req(o, "value")?,
                label: req(o, "label")?,
                description: s(o, "description"),
                default: b(o, "default", false),
            })
        })
        .collect()
}

/// One Discord component object.
pub fn component_from_json(v: &Value) -> Result<Component, String> {
    use kind::*;
    let k = n(v, "type").ok_or("component without \"type\"")?;
    let k = u8::try_from(k).map_err(|_| "unknown component type".to_string())?;
    let children = |key: &str| -> Result<Vec<Component>, String> { list(v, key).iter().map(component_from_json).collect() };
    Ok(match k {
        ACTION_ROW => Component::ActionRow { id: id(v), components: children("components")? },
        BUTTON => Component::Button(Button {
            id: id(v),
            style: ButtonStyle::from_u8(small(v, "style", 1)?).ok_or("unknown button style")?,
            label: s(v, "label"),
            emoji: emoji_in(v.get("emoji")),
            custom_id: s(v, "custom_id"),
            url: s(v, "url"),
            disabled: b(v, "disabled", false),
        }),
        STRING_SELECT => Component::StringSelect(StringSelect {
            id: id(v),
            custom_id: req(v, "custom_id")?,
            options: list(v, "options")
                .iter()
                .map(|o| {
                    Ok(SelectOption {
                        label: req(o, "label")?,
                        value: req(o, "value")?,
                        description: s(o, "description"),
                        emoji: emoji_in(o.get("emoji")),
                        default: b(o, "default", false),
                    })
                })
                .collect::<Result<_, String>>()?,
            placeholder: s(v, "placeholder"),
            min_values: small(v, "min_values", 1)?,
            max_values: small(v, "max_values", 1)?,
            disabled: b(v, "disabled", false),
            required: b(v, "required", true),
        }),
        TEXT_INPUT => Component::TextInput(TextInput {
            id: id(v),
            custom_id: req(v, "custom_id")?,
            style: if n(v, "style") == Some(2) { TextInputStyle::Paragraph } else { TextInputStyle::Short },
            label: s(v, "label"),
            min_length: n(v, "min_length").map(|x| x.min(u16::MAX as u64) as u16),
            max_length: n(v, "max_length").map(|x| x.min(u16::MAX as u64) as u16),
            required: b(v, "required", true),
            value: s(v, "value"),
            placeholder: s(v, "placeholder"),
        }),
        USER_SELECT..=CHANNEL_SELECT => Component::EntitySelect(EntitySelect {
            kind: match k {
                USER_SELECT => EntityKind::User,
                ROLE_SELECT => EntityKind::Role,
                MENTIONABLE_SELECT => EntityKind::Mentionable,
                _ => EntityKind::Channel,
            },
            id: id(v),
            custom_id: req(v, "custom_id")?,
            placeholder: s(v, "placeholder"),
            default_values: list(v, "default_values")
                .iter()
                .filter_map(|d| {
                    let kind = match d.get("type")?.as_str()? {
                        "user" => DefaultKind::User,
                        "role" => DefaultKind::Role,
                        "channel" => DefaultKind::Channel,
                        _ => return None,
                    };
                    Some(DefaultValue { id: any_id(d.get("id")?)?, kind })
                })
                .collect(),
            min_values: small(v, "min_values", 1)?,
            max_values: small(v, "max_values", 1)?,
            disabled: b(v, "disabled", false),
            required: b(v, "required", true),
            channel_types: list(v, "channel_types").iter().filter_map(|t| t.as_u64()).filter_map(|t| u8::try_from(t).ok()).collect(),
        }),
        SECTION => Component::Section {
            id: id(v),
            components: children("components")?,
            accessory: Box::new(component_from_json(v.get("accessory").ok_or("section without \"accessory\"")?)?),
        },
        TEXT_DISPLAY => Component::TextDisplay { id: id(v), content: req(v, "content")? },
        THUMBNAIL => Component::Thumbnail {
            id: id(v),
            url: media_url(v, "media").ok_or("thumbnail without \"media\"")?,
            description: s(v, "description"),
            spoiler: b(v, "spoiler", false),
            size: ThumbnailSize::from_u8(small(v, "size", 0)?).ok_or("unknown thumbnail size")?,
        },
        MEDIA_GALLERY => Component::MediaGallery {
            id: id(v),
            items: list(v, "items")
                .iter()
                .map(|it| {
                    Ok(GalleryItem {
                        url: media_url(it, "media").ok_or("gallery item without \"media\"")?,
                        description: s(it, "description"),
                        spoiler: b(it, "spoiler", false),
                    })
                })
                .collect::<Result<_, String>>()?,
        },
        FILE => Component::File { id: id(v), url: media_url(v, "file").ok_or("file without \"file\"")?, spoiler: b(v, "spoiler", false) },
        SEPARATOR => Component::Separator {
            id: id(v),
            divider: b(v, "divider", true),
            spacing: if n(v, "spacing") == Some(2) { Spacing::Large } else { Spacing::Small },
        },
        CONTAINER => Component::Container {
            id: id(v),
            components: children("components")?,
            accent_color: n(v, "accent_color").map(|c| (c & 0xFF_FFFF) as u32),
            spoiler: b(v, "spoiler", false),
        },
        LABEL => Component::Label {
            id: id(v),
            label: req(v, "label")?,
            description: s(v, "description"),
            component: Box::new(component_from_json(v.get("component").ok_or("label without \"component\"")?)?),
        },
        FILE_UPLOAD => Component::FileUpload {
            id: id(v),
            custom_id: req(v, "custom_id")?,
            min_values: small(v, "min_values", 1)?,
            max_values: small(v, "max_values", 1)?,
            required: b(v, "required", true),
            file_types: list(v, "file_types").iter().filter_map(|t| t.as_str()).map(Into::into).collect(),
        },
        RADIO_GROUP => Component::RadioGroup {
            id: id(v),
            custom_id: req(v, "custom_id")?,
            options: choice_options_in(v)?,
            required: b(v, "required", true),
        },
        CHECKBOX_GROUP => {
            let options = choice_options_in(v)?;
            let all = options.len().min(255) as u8;
            Component::CheckboxGroup {
                id: id(v),
                custom_id: req(v, "custom_id")?,
                min_values: small(v, "min_values", 1)?,
                max_values: small(v, "max_values", all)?,
                options,
                required: b(v, "required", true),
            }
        }
        CHECKBOX => Component::Checkbox { id: id(v), custom_id: req(v, "custom_id")?, default: b(v, "default", false) },
        COLLAPSIBLE => Component::Collapsible {
            id: id(v),
            items: list(v, "items")
                .iter()
                .map(|it| {
                    Ok(CollapsibleItem {
                        label: req(it, "label")?,
                        description: s(it, "description"),
                        expanded: b(it, "expanded", false),
                        components: list(it, "components").iter().map(component_from_json).collect::<Result<_, String>>()?,
                    })
                })
                .collect::<Result<_, String>>()?,
        },
        OVERFLOW_MENU => Component::OverflowMenu {
            id: id(v),
            groups: list(v, "groups")
                .iter()
                .map(|g| {
                    Ok(MenuGroup { label: s(g, "label"), items: list(g, "components").iter().map(component_from_json).collect::<Result<_, String>>()? })
                })
                .collect::<Result<_, String>>()?,
        },
        MENU_ACTION_ITEM => Component::MenuItem(MenuItem {
            id: id(v),
            style: MenuItemStyle::from_u8(small(v, "style", 1)?).ok_or("unknown menu item style")?,
            label: req(v, "label")?,
            description: s(v, "description"),
            emoji: emoji_in(v.get("emoji")),
            custom_id: s(v, "custom_id"),
            url: s(v, "url"),
            disabled: b(v, "disabled", false),
        }),
        COLOR_PICKER => Component::ColorPicker {
            id: id(v),
            custom_id: req(v, "custom_id")?,
            required: b(v, "required", true),
            default: n(v, "default").map(|c| (c & 0xFF_FFFF) as u32),
        },
        other => return Err(format!("unsupported component type {other}")),
    })
}

pub fn embed_from_json(v: &Value) -> Result<Embed, String> {
    let timestamp = match v.get("timestamp") {
        None | Some(Value::Null) => None,
        Some(Value::String(t)) => Some(parse_iso8601(t).ok_or("embed timestamp is not ISO 8601")?),
        Some(Value::Number(n)) => n.as_u64(),
        _ => return Err("embed timestamp is not ISO 8601".into()),
    };
    Ok(Embed {
        title: s(v, "title"),
        description: s(v, "description"),
        url: s(v, "url"),
        timestamp,
        color: n(v, "color").map(|c| (c & 0xFF_FFFF) as u32),
        footer: v.get("footer").and_then(|f| Some(EmbedFooter { text: s(f, "text")?, icon_url: s(f, "icon_url") })),
        image: v.get("image").and_then(|i| s(i, "url")),
        thumbnail: v.get("thumbnail").and_then(|i| s(i, "url")),
        author: v.get("author").and_then(|a| Some(EmbedAuthor { name: s(a, "name")?, url: s(a, "url"), icon_url: s(a, "icon_url") })),
        fields: list(v, "fields")
            .iter()
            .map(|f| Ok(EmbedField { name: req(f, "name")?, value: req(f, "value")?, inline: b(f, "inline", false) }))
            .collect::<Result<_, String>>()?,
    })
}

/// Discord's `IS_COMPONENTS_V2` message flag.
pub const FLAG_COMPONENTS_V2: u64 = 1 << 15;

impl Components {
    /// From a Discord message payload: `{ "flags", "embeds", "components" }` (any may be absent).
    pub fn from_discord_json(v: &Value) -> Result<Self, String> {
        let v2 = n(v, "flags").is_some_and(|f| f & FLAG_COMPONENTS_V2 != 0);
        Ok(Components {
            v2,
            embeds: list(v, "embeds").iter().map(embed_from_json).collect::<Result<_, _>>()?,
            components: list(v, "components").iter().map(component_from_json).collect::<Result<_, _>>()?,
        })
    }

    /// The Discord payload shape: `{ "flags"?, "embeds"?, "components"? }`.
    pub fn to_discord_json(&self) -> Value {
        let mut m = Map::new();
        if self.v2 {
            m.insert("flags".into(), json!(FLAG_COMPONENTS_V2));
        }
        if !self.embeds.is_empty() {
            m.insert("embeds".into(), Value::Array(self.embeds.iter().map(embed_to_json).collect()));
        }
        if !self.components.is_empty() {
            m.insert("components".into(), Value::Array(self.components.iter().map(component_to_json).collect()));
        }
        Value::Object(m)
    }
}

impl Modal {
    pub fn from_discord_json(v: &Value) -> Result<Self, String> {
        Ok(Modal {
            custom_id: req(v, "custom_id")?,
            title: req(v, "title")?,
            components: list(v, "components").iter().map(component_from_json).collect::<Result<_, _>>()?,
        })
    }

    pub fn to_discord_json(&self) -> Value {
        json!({
            "custom_id": &*self.custom_id,
            "title": &*self.title,
            "components": self.components.iter().map(component_to_json).collect::<Vec<_>>(),
        })
    }
}

struct O(Map<String, Value>);

impl O {
    fn new(kind: u8, id: u32) -> Self {
        let mut m = Map::new();
        m.insert("type".into(), json!(kind));
        if id != 0 {
            m.insert("id".into(), json!(id));
        }
        O(m)
    }
    fn s(mut self, k: &str, v: Option<&str>) -> Self {
        if let Some(v) = v {
            self.0.insert(k.into(), json!(v));
        }
        self
    }
    fn v(mut self, k: &str, v: Value) -> Self {
        self.0.insert(k.into(), v);
        self
    }
    fn flag(self, k: &str, v: bool, default: bool) -> Self {
        if v != default { self.v(k, json!(v)) } else { self }
    }
    fn count(self, k: &str, v: u8, default: u8) -> Self {
        if v != default { self.v(k, json!(v)) } else { self }
    }
    fn done(self) -> Value {
        Value::Object(self.0)
    }
}

fn emoji_out(e: &Emoji) -> Value {
    let mut m = Map::new();
    m.insert("name".into(), json!(&*e.name));
    if let Some(u) = &e.url {
        m.insert("url".into(), json!(&**u));
    }
    if e.animated {
        m.insert("animated".into(), json!(true));
    }
    Value::Object(m)
}

fn choice_options_out(options: &[ChoiceOption]) -> Value {
    Value::Array(
        options
            .iter()
            .map(|o| {
                let mut m = Map::new();
                m.insert("value".into(), json!(&*o.value));
                m.insert("label".into(), json!(&*o.label));
                if let Some(d) = &o.description {
                    m.insert("description".into(), json!(&**d));
                }
                if o.default {
                    m.insert("default".into(), json!(true));
                }
                Value::Object(m)
            })
            .collect(),
    )
}

fn media(url: &str) -> Value {
    json!({ "url": url })
}

pub fn component_to_json(c: &Component) -> Value {
    let o = O::new(c.kind(), c.id());
    let kids = |l: &[Component]| Value::Array(l.iter().map(component_to_json).collect());
    match c {
        Component::ActionRow { components, .. } => o.v("components", kids(components)).done(),
        Component::Button(bt) => {
            let mut o = o.v("style", json!(bt.style as u8)).s("label", bt.label.as_deref()).s("custom_id", bt.custom_id.as_deref()).s("url", bt.url.as_deref());
            if let Some(e) = &bt.emoji {
                o = o.v("emoji", emoji_out(e));
            }
            o.flag("disabled", bt.disabled, false).done()
        }
        Component::StringSelect(sl) => o
            .s("custom_id", Some(&sl.custom_id))
            .v(
                "options",
                Value::Array(
                    sl.options
                        .iter()
                        .map(|op| {
                            let mut m = O(Map::new()).s("label", Some(&op.label)).s("value", Some(&op.value)).s("description", op.description.as_deref());
                            if let Some(e) = &op.emoji {
                                m = m.v("emoji", emoji_out(e));
                            }
                            m.flag("default", op.default, false).done()
                        })
                        .collect(),
                ),
            )
            .s("placeholder", sl.placeholder.as_deref())
            .count("min_values", sl.min_values, 1)
            .count("max_values", sl.max_values, 1)
            .flag("disabled", sl.disabled, false)
            .flag("required", sl.required, true)
            .done(),
        Component::TextInput(t) => {
            let mut o = o.s("custom_id", Some(&t.custom_id)).v("style", json!(t.style as u8)).s("label", t.label.as_deref());
            if let Some(x) = t.min_length {
                o = o.v("min_length", json!(x));
            }
            if let Some(x) = t.max_length {
                o = o.v("max_length", json!(x));
            }
            o.flag("required", t.required, true).s("value", t.value.as_deref()).s("placeholder", t.placeholder.as_deref()).done()
        }
        Component::EntitySelect(sl) => {
            let mut o = o.s("custom_id", Some(&sl.custom_id)).s("placeholder", sl.placeholder.as_deref());
            if !sl.default_values.is_empty() {
                o = o.v(
                    "default_values",
                    Value::Array(
                        sl.default_values
                            .iter()
                            .map(|d| {
                                let t = match d.kind {
                                    DefaultKind::User => "user",
                                    DefaultKind::Role => "role",
                                    DefaultKind::Channel => "channel",
                                };
                                json!({ "id": &*d.id, "type": t })
                            })
                            .collect(),
                    ),
                );
            }
            if !sl.channel_types.is_empty() {
                o = o.v("channel_types", json!(sl.channel_types));
            }
            o.count("min_values", sl.min_values, 1)
                .count("max_values", sl.max_values, 1)
                .flag("disabled", sl.disabled, false)
                .flag("required", sl.required, true)
                .done()
        }
        Component::Section { components, accessory, .. } => o.v("components", kids(components)).v("accessory", component_to_json(accessory)).done(),
        Component::TextDisplay { content, .. } => o.s("content", Some(content)).done(),
        Component::Thumbnail { url, description, spoiler, size, .. } => {
            let mut o = o.v("media", media(url)).s("description", description.as_deref()).flag("spoiler", *spoiler, false);
            if *size != ThumbnailSize::default() {
                o = o.v("size", json!(*size as u8));
            }
            o.done()
        }
        Component::MediaGallery { items, .. } => o
            .v(
                "items",
                Value::Array(
                    items
                        .iter()
                        .map(|it| O(Map::new()).v("media", media(&it.url)).s("description", it.description.as_deref()).flag("spoiler", it.spoiler, false).done())
                        .collect(),
                ),
            )
            .done(),
        Component::File { url, spoiler, .. } => o.v("file", media(url)).flag("spoiler", *spoiler, false).done(),
        Component::Separator { divider, spacing, .. } => o.flag("divider", *divider, true).v("spacing", json!(*spacing as u8)).done(),
        Component::Container { components, accent_color, spoiler, .. } => {
            let mut o = o.v("components", kids(components));
            if let Some(c) = accent_color {
                o = o.v("accent_color", json!(c));
            }
            o.flag("spoiler", *spoiler, false).done()
        }
        Component::Label { label, description, component, .. } => {
            o.s("label", Some(label)).s("description", description.as_deref()).v("component", component_to_json(component)).done()
        }
        Component::FileUpload { custom_id, min_values, max_values, required, file_types, .. } => {
            let mut o = o.s("custom_id", Some(custom_id)).count("min_values", *min_values, 1).count("max_values", *max_values, 1).flag("required", *required, true);
            if !file_types.is_empty() {
                o = o.v("file_types", Value::Array(file_types.iter().map(|t| json!(&**t)).collect()));
            }
            o.done()
        }
        Component::RadioGroup { custom_id, options, required, .. } => {
            o.s("custom_id", Some(custom_id)).v("options", choice_options_out(options)).flag("required", *required, true).done()
        }
        Component::CheckboxGroup { custom_id, options, min_values, max_values, required, .. } => o
            .s("custom_id", Some(custom_id))
            .v("options", choice_options_out(options))
            .count("min_values", *min_values, 1)
            .count("max_values", *max_values, options.len().min(255) as u8)
            .flag("required", *required, true)
            .done(),
        Component::Checkbox { custom_id, default, .. } => o.s("custom_id", Some(custom_id)).flag("default", *default, false).done(),
        Component::Collapsible { items, .. } => o
            .v(
                "items",
                Value::Array(
                    items
                        .iter()
                        .map(|it| {
                            O(Map::new())
                                .s("label", Some(&it.label))
                                .s("description", it.description.as_deref())
                                .flag("expanded", it.expanded, false)
                                .v("components", kids(&it.components))
                                .done()
                        })
                        .collect(),
                ),
            )
            .done(),
        Component::OverflowMenu { groups, .. } => o
            .v(
                "groups",
                Value::Array(groups.iter().map(|g| O(Map::new()).s("label", g.label.as_deref()).v("components", kids(&g.items)).done()).collect()),
            )
            .done(),
        Component::MenuItem(i) => {
            let mut o = o.s("label", Some(&i.label)).s("description", i.description.as_deref()).s("custom_id", i.custom_id.as_deref()).s("url", i.url.as_deref());
            if i.style != MenuItemStyle::Default {
                o = o.v("style", json!(i.style as u8));
            }
            if let Some(e) = &i.emoji {
                o = o.v("emoji", emoji_out(e));
            }
            o.flag("disabled", i.disabled, false).done()
        }
        Component::ColorPicker { custom_id, required, default, .. } => {
            let mut o = o.s("custom_id", Some(custom_id)).flag("required", *required, true);
            if let Some(c) = default {
                o = o.v("default", json!(c));
            }
            o.done()
        }
        Component::Unknown { .. } => o.done(),
    }
}

pub fn embed_to_json(e: &Embed) -> Value {
    let mut o = O(Map::new()).s("title", e.title.as_deref()).s("description", e.description.as_deref()).s("url", e.url.as_deref());
    if let Some(t) = e.timestamp {
        o = o.v("timestamp", json!(format_iso8601(t)));
    }
    if let Some(c) = e.color {
        o = o.v("color", json!(c));
    }
    if let Some(f) = &e.footer {
        o = o.v("footer", O(Map::new()).s("text", Some(&f.text)).s("icon_url", f.icon_url.as_deref()).done());
    }
    if let Some(u) = &e.image {
        o = o.v("image", media(u));
    }
    if let Some(u) = &e.thumbnail {
        o = o.v("thumbnail", media(u));
    }
    if let Some(a) = &e.author {
        o = o.v("author", O(Map::new()).s("name", Some(&a.name)).s("url", a.url.as_deref()).s("icon_url", a.icon_url.as_deref()).done());
    }
    if !e.fields.is_empty() {
        o = o.v(
            "fields",
            Value::Array(e.fields.iter().map(|f| O(Map::new()).s("name", Some(&f.name)).s("value", Some(&f.value)).flag("inline", f.inline, false).done()).collect()),
        );
    }
    o.done()
}

// ── ISO 8601 ─────────────────────────────────────────────────────────────────

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + (m <= 2) as i64, m, d)
}

/// `YYYY-MM-DDTHH:MM:SS[.fff][Z|±HH:MM]` to unix milliseconds.
pub fn parse_iso8601(t: &str) -> Option<u64> {
    let b = t.as_bytes();
    let num = |r: std::ops::Range<usize>| -> Option<u32> { std::str::from_utf8(b.get(r)?).ok()?.parse().ok() };
    if b.len() < 19 || b[4] != b'-' || b[7] != b'-' || !matches!(b[10], b'T' | b't' | b' ') || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let (y, mo, d, h, mi, s) = (num(0..4)? as i64, num(5..7)?, num(8..10)?, num(11..13)?, num(14..16)?, num(17..19)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || s > 60 {
        return None;
    }
    let mut i = 19;
    let mut ms = 0u64;
    if b.get(i) == Some(&b'.') {
        i += 1;
        let start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        let frac = &t[start..i];
        let digits: String = frac.chars().chain("000".chars()).take(3).collect();
        ms = digits.parse().ok()?;
    }
    let offset_s: i64 = match b.get(i) {
        None | Some(b'Z') | Some(b'z') => 0,
        Some(&sign @ (b'+' | b'-')) => {
            let oh = num(i + 1..i + 3)? as i64;
            let om = if b.get(i + 3) == Some(&b':') { num(i + 4..i + 6)? } else { num(i + 3..i + 5)? } as i64;
            let off = oh * 3600 + om * 60;
            if sign == b'+' { off } else { -off }
        }
        _ => return None,
    };
    let secs = days_from_civil(y, mo, d) * 86_400 + h as i64 * 3600 + mi as i64 * 60 + s as i64 - offset_s;
    u64::try_from(secs).ok().map(|s| s * 1000 + ms)
}

/// Unix milliseconds as `YYYY-MM-DDTHH:MM:SS.fffZ`.
pub fn format_iso8601(ms: u64) -> String {
    let secs = (ms / 1000) as i64;
    let (y, m, d) = civil_from_days(secs.div_euclid(86_400));
    let rem = secs.rem_euclid(86_400);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z", rem / 3600, rem % 3600 / 60, rem % 60, ms % 1000)
}
