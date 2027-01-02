//! Builders in Discord's shape: `Embed::new().title("Hi").field("a", "b", true)`,
//! `Component::row([Button::primary("ok", "OK").into()])`, `Modal::new("f", "Feedback").input(...)`.

use super::*;

fn s(v: impl Into<String>) -> Box<str> {
    v.into().into_boxed_str()
}

impl Embed {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn title(mut self, v: impl Into<String>) -> Self {
        self.title = Some(s(v));
        self
    }
    pub fn description(mut self, v: impl Into<String>) -> Self {
        self.description = Some(s(v));
        self
    }
    pub fn url(mut self, v: impl Into<String>) -> Self {
        self.url = Some(s(v));
        self
    }
    /// `0xRRGGBB`.
    pub fn color(mut self, rgb: u32) -> Self {
        self.color = Some(rgb);
        self
    }
    /// Unix milliseconds, shown in each reader's time zone.
    pub fn timestamp(mut self, ms: u64) -> Self {
        self.timestamp = Some(ms);
        self
    }
    pub fn footer(mut self, text: impl Into<String>, icon_url: Option<&str>) -> Self {
        self.footer = Some(EmbedFooter { text: s(text), icon_url: icon_url.map(Into::into) });
        self
    }
    pub fn author(mut self, name: impl Into<String>, url: Option<&str>, icon_url: Option<&str>) -> Self {
        self.author = Some(EmbedAuthor { name: s(name), url: url.map(Into::into), icon_url: icon_url.map(Into::into) });
        self
    }
    pub fn image(mut self, url: impl Into<String>) -> Self {
        self.image = Some(s(url));
        self
    }
    pub fn thumbnail(mut self, url: impl Into<String>) -> Self {
        self.thumbnail = Some(s(url));
        self
    }
    pub fn field(mut self, name: impl Into<String>, value: impl Into<String>, inline: bool) -> Self {
        self.fields.push(EmbedField { name: s(name), value: s(value), inline });
        self
    }
}

impl Emoji {
    pub fn unicode(e: impl Into<String>) -> Self {
        Emoji { name: s(e), url: None, animated: false }
    }
    /// A custom emoji: its shortcode and image.
    pub fn custom(shortcode: impl Into<String>, url: impl Into<String>) -> Self {
        Emoji { name: s(shortcode), url: Some(s(url)), animated: false }
    }
}

impl Button {
    fn styled(style: ButtonStyle, custom_id: impl Into<String>, label: impl Into<String>) -> Self {
        Button { style, label: Some(s(label)), custom_id: Some(s(custom_id)), ..Default::default() }
    }
    pub fn primary(custom_id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::styled(ButtonStyle::Primary, custom_id, label)
    }
    pub fn secondary(custom_id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::styled(ButtonStyle::Secondary, custom_id, label)
    }
    pub fn success(custom_id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::styled(ButtonStyle::Success, custom_id, label)
    }
    pub fn danger(custom_id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::styled(ButtonStyle::Danger, custom_id, label)
    }
    /// Opens `url`; it sends the bot nothing.
    pub fn link(url: impl Into<String>, label: impl Into<String>) -> Self {
        Button { style: ButtonStyle::Link, label: Some(s(label)), url: Some(s(url)), ..Default::default() }
    }
    pub fn emoji(mut self, e: Emoji) -> Self {
        self.emoji = Some(e);
        self
    }
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
}

impl SelectOption {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        SelectOption { label: s(label), value: s(value), ..Default::default() }
    }
    pub fn description(mut self, v: impl Into<String>) -> Self {
        self.description = Some(s(v));
        self
    }
    pub fn emoji(mut self, e: Emoji) -> Self {
        self.emoji = Some(e);
        self
    }
    pub fn selected(mut self, on: bool) -> Self {
        self.default = on;
        self
    }
}

impl StringSelect {
    pub fn new(custom_id: impl Into<String>) -> Self {
        StringSelect { custom_id: s(custom_id), ..Default::default() }
    }
    pub fn placeholder(mut self, v: impl Into<String>) -> Self {
        self.placeholder = Some(s(v));
        self
    }
    pub fn option(mut self, label: impl Into<String>, value: impl Into<String>) -> Self {
        self.options.push(SelectOption::new(label, value));
        self
    }
    pub fn push(mut self, o: SelectOption) -> Self {
        self.options.push(o);
        self
    }
    /// How many may be chosen.
    pub fn range(mut self, min: u8, max: u8) -> Self {
        (self.min_values, self.max_values) = (min, max);
        self
    }
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// In a modal: may be left empty.
    pub fn optional(mut self) -> Self {
        self.required = false;
        self.min_values = 0;
        self
    }
}

impl EntitySelect {
    fn of(kind: EntityKind, custom_id: impl Into<String>) -> Self {
        EntitySelect { kind, custom_id: s(custom_id), ..Default::default() }
    }
    pub fn users(custom_id: impl Into<String>) -> Self {
        Self::of(EntityKind::User, custom_id)
    }
    pub fn roles(custom_id: impl Into<String>) -> Self {
        Self::of(EntityKind::Role, custom_id)
    }
    pub fn mentionables(custom_id: impl Into<String>) -> Self {
        Self::of(EntityKind::Mentionable, custom_id)
    }
    pub fn channels(custom_id: impl Into<String>) -> Self {
        Self::of(EntityKind::Channel, custom_id)
    }
    pub fn placeholder(mut self, v: impl Into<String>) -> Self {
        self.placeholder = Some(s(v));
        self
    }
    pub fn range(mut self, min: u8, max: u8) -> Self {
        (self.min_values, self.max_values) = (min, max);
        self
    }
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
}

impl TextInput {
    pub fn short(custom_id: impl Into<String>) -> Self {
        TextInput { custom_id: s(custom_id), ..Default::default() }
    }
    pub fn paragraph(custom_id: impl Into<String>) -> Self {
        TextInput { custom_id: s(custom_id), style: TextInputStyle::Paragraph, ..Default::default() }
    }
    pub fn placeholder(mut self, v: impl Into<String>) -> Self {
        self.placeholder = Some(s(v));
        self
    }
    /// Prefilled text.
    pub fn value(mut self, v: impl Into<String>) -> Self {
        self.value = Some(s(v));
        self
    }
    pub fn length(mut self, min: u16, max: u16) -> Self {
        (self.min_length, self.max_length) = (Some(min), Some(max));
        self
    }
    pub fn optional(mut self) -> Self {
        self.required = false;
        self
    }
}

macro_rules! into_component {
    ($($t:ident),*) => {$(
        impl From<$t> for Component {
            fn from(v: $t) -> Self {
                Component::$t(v)
            }
        }
    )*};
}
into_component!(Button, StringSelect, TextInput, EntitySelect);

impl Component {
    /// Up to five buttons, or one select.
    pub fn row(components: impl IntoIterator<Item = Component>) -> Self {
        Component::ActionRow { id: 0, components: components.into_iter().collect() }
    }
    /// Markdown text (Components V2).
    pub fn text(content: impl Into<String>) -> Self {
        Component::TextDisplay { id: 0, content: s(content) }
    }
    pub fn separator(divider: bool, spacing: Spacing) -> Self {
        Component::Separator { id: 0, divider, spacing }
    }
    /// A box around its children with an optional accent bar, `0xRRGGBB`.
    pub fn container(components: impl IntoIterator<Item = Component>, accent_color: Option<u32>) -> Self {
        Component::Container { id: 0, components: components.into_iter().collect(), accent_color, spoiler: false }
    }
    /// One to three texts beside a button or thumbnail.
    pub fn section(texts: impl IntoIterator<Item = Component>, accessory: Component) -> Self {
        Component::Section { id: 0, components: texts.into_iter().collect(), accessory: Box::new(accessory) }
    }
    pub fn thumbnail(url: impl Into<String>) -> Self {
        Component::Thumbnail { id: 0, url: s(url), description: None, spoiler: false, size: ThumbnailSize::default() }
    }
    pub fn gallery(urls: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Component::MediaGallery { id: 0, items: urls.into_iter().map(|u| GalleryItem { url: s(u), description: None, spoiler: false }).collect() }
    }
    /// A modal's file upload: `min` to `max` files (at most 10), each of `types` (".pdf",
    /// "image/png", "image/*"), or any type when `types` is empty. Required when `min` is above 0.
    pub fn file_upload(custom_id: impl Into<String>, min: u8, max: u8, types: &[&str]) -> Self {
        Component::FileUpload { id: 0, custom_id: s(custom_id), min_values: min, max_values: max, required: min > 0, file_types: types.iter().map(|t| (*t).into()).collect() }
    }
    /// A modal's radio group: 2 to 10 options, one picked (or none, when not `required`).
    pub fn radio(custom_id: impl Into<String>, options: impl IntoIterator<Item = ChoiceOption>, required: bool) -> Self {
        Component::RadioGroup { id: 0, custom_id: s(custom_id), options: options.into_iter().collect(), required }
    }
    /// A modal's checkbox group: 1 to 10 options, `min` to `max` of them ticked. Required when
    /// `min` is above 0.
    pub fn checkboxes(custom_id: impl Into<String>, options: impl IntoIterator<Item = ChoiceOption>, min: u8, max: u8) -> Self {
        Component::CheckboxGroup { id: 0, custom_id: s(custom_id), options: options.into_iter().collect(), min_values: min, max_values: max, required: min > 0 }
    }
    /// A modal's single checkbox, ticked to start with when `default`.
    pub fn checkbox(custom_id: impl Into<String>, default: bool) -> Self {
        Component::Checkbox { id: 0, custom_id: s(custom_id), default }
    }
    pub fn thumbnail_sized(url: impl Into<String>, size: ThumbnailSize) -> Self {
        Component::Thumbnail { id: 0, url: s(url), description: None, spoiler: false, size }
    }
    /// Rows a member can open and close on their own screen (Components V2).
    pub fn collapsible(items: impl IntoIterator<Item = CollapsibleItem>) -> Self {
        Component::Collapsible { id: 0, items: items.into_iter().collect() }
    }
    /// A button that opens a menu of up to 8 actions in groups (Components V2).
    pub fn overflow(groups: impl IntoIterator<Item = MenuGroup>) -> Self {
        Component::OverflowMenu { id: 0, groups: groups.into_iter().collect() }
    }
    /// A modal's colour choice, `0xRRGGBB`, pre-picked with `default`.
    pub fn color_picker(custom_id: impl Into<String>, default: Option<u32>, required: bool) -> Self {
        Component::ColorPicker { id: 0, custom_id: s(custom_id), required, default }
    }
    /// A modal input with its label above it.
    pub fn label(label: impl Into<String>, description: Option<&str>, input: impl Into<Component>) -> Self {
        Component::Label { id: 0, label: s(label), description: description.map(Into::into), component: Box::new(input.into()) }
    }
}

impl MenuItem {
    pub fn new(custom_id: impl Into<String>, label: impl Into<String>) -> Self {
        MenuItem { custom_id: Some(s(custom_id)), label: s(label), ..Default::default() }
    }
    pub fn danger(custom_id: impl Into<String>, label: impl Into<String>) -> Self {
        MenuItem { style: MenuItemStyle::Danger, ..Self::new(custom_id, label) }
    }
    pub fn link(url: impl Into<String>, label: impl Into<String>) -> Self {
        MenuItem { style: MenuItemStyle::Link, url: Some(s(url)), label: s(label), ..Default::default() }
    }
    pub fn description(mut self, v: impl Into<String>) -> Self {
        self.description = Some(s(v));
        self
    }
    pub fn emoji(mut self, v: Emoji) -> Self {
        self.emoji = Some(v);
        self
    }
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
}

impl MenuGroup {
    pub fn new(items: impl IntoIterator<Item = MenuItem>) -> Self {
        MenuGroup { label: None, items: items.into_iter().map(Component::MenuItem).collect() }
    }
    /// The header above the group.
    pub fn label(mut self, v: impl Into<String>) -> Self {
        self.label = Some(s(v));
        self
    }
}

impl CollapsibleItem {
    pub fn new(label: impl Into<String>, components: impl IntoIterator<Item = Component>) -> Self {
        CollapsibleItem { label: s(label), components: components.into_iter().collect(), ..Default::default() }
    }
    pub fn description(mut self, v: impl Into<String>) -> Self {
        self.description = Some(s(v));
        self
    }
    /// Open when the message is first shown.
    pub fn expanded(mut self, on: bool) -> Self {
        self.expanded = on;
        self
    }
}

impl ChoiceOption {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        ChoiceOption { label: s(label), value: s(value), ..Default::default() }
    }
    pub fn description(mut self, v: impl Into<String>) -> Self {
        self.description = Some(s(v));
        self
    }
    /// Picked or ticked when the form opens.
    pub fn selected(mut self, on: bool) -> Self {
        self.default = on;
        self
    }
}

impl Components {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn embed(mut self, e: Embed) -> Self {
        self.embeds.push(e);
        self
    }
    pub fn row(mut self, components: impl IntoIterator<Item = Component>) -> Self {
        self.components.push(Component::row(components));
        self
    }
    /// A top-level component of a Components V2 layout, which takes no embeds.
    pub fn push(mut self, c: Component) -> Self {
        self.v2 = true;
        self.components.push(c);
        self
    }
}

impl Modal {
    pub fn new(custom_id: impl Into<String>, title: impl Into<String>) -> Self {
        Modal { custom_id: s(custom_id), title: s(title), components: Vec::new() }
    }
    /// A labelled input: a text box, select, radio or checkbox group, checkbox or file upload.
    pub fn input(mut self, label: impl Into<String>, input: impl Into<Component>) -> Self {
        self.components.push(Component::label(label, None, input));
        self
    }
    pub fn text(mut self, content: impl Into<String>) -> Self {
        self.components.push(Component::text(content));
        self
    }
}
