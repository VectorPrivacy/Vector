//! The component tree, shaped like Discord's so bots port field for field.

/// A message's embeds and components. `v2` is Discord's `IS_COMPONENTS_V2` flag: the tree is the
/// whole message body and embeds are refused.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Components {
    pub v2: bool,
    pub embeds: Vec<Embed>,
    pub components: Vec<Component>,
}

impl Components {
    pub fn is_empty(&self) -> bool {
        self.embeds.is_empty() && self.components.is_empty()
    }

    /// Every interactive component, depth first.
    pub fn interactive(&self) -> Vec<&Component> {
        let mut out = Vec::new();
        for c in &self.components {
            c.walk(&mut |c| {
                if c.custom_id().is_some() {
                    out.push(c);
                }
            });
        }
        out
    }

    pub fn find(&self, custom_id: &str) -> Option<&Component> {
        let mut hit = None;
        for c in &self.components {
            c.walk(&mut |c| {
                if hit.is_none() && c.custom_id() == Some(custom_id) {
                    hit = Some(c);
                }
            });
        }
        hit
    }
}

/// Unicode emoji (`name` only) or a custom emoji: `name` is its shortcode, `url` its image.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Emoji {
    pub name: Box<str>,
    pub url: Option<Box<str>>,
    pub animated: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Embed {
    pub title: Option<Box<str>>,
    pub description: Option<Box<str>>,
    pub url: Option<Box<str>>,
    /// Unix milliseconds.
    pub timestamp: Option<u64>,
    pub color: Option<u32>,
    pub footer: Option<EmbedFooter>,
    pub image: Option<Box<str>>,
    pub thumbnail: Option<Box<str>>,
    pub author: Option<EmbedAuthor>,
    pub fields: Vec<EmbedField>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmbedFooter {
    pub text: Box<str>,
    pub icon_url: Option<Box<str>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmbedAuthor {
    pub name: Box<str>,
    pub url: Option<Box<str>>,
    pub icon_url: Option<Box<str>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmbedField {
    pub name: Box<str>,
    pub value: Box<str>,
    pub inline: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ButtonStyle {
    #[default]
    Primary = 1,
    Secondary = 2,
    Success = 3,
    Danger = 4,
    Link = 5,
    Premium = 6,
}

impl ButtonStyle {
    pub fn from_u8(v: u8) -> Option<Self> {
        Some(match v {
            1 => Self::Primary,
            2 => Self::Secondary,
            3 => Self::Success,
            4 => Self::Danger,
            5 => Self::Link,
            6 => Self::Premium,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Button {
    pub id: u32,
    pub style: ButtonStyle,
    pub label: Option<Box<str>>,
    pub emoji: Option<Emoji>,
    pub custom_id: Option<Box<str>>,
    pub url: Option<Box<str>>,
    pub disabled: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SelectOption {
    pub label: Box<str>,
    pub value: Box<str>,
    pub description: Option<Box<str>>,
    pub emoji: Option<Emoji>,
    pub default: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StringSelect {
    pub id: u32,
    pub custom_id: Box<str>,
    pub options: Vec<SelectOption>,
    pub placeholder: Option<Box<str>>,
    pub min_values: u8,
    pub max_values: u8,
    pub disabled: bool,
    pub required: bool,
}

impl Default for StringSelect {
    fn default() -> Self {
        Self { id: 0, custom_id: "".into(), options: Vec::new(), placeholder: None, min_values: 1, max_values: 1, disabled: false, required: true }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum TextInputStyle {
    #[default]
    Short = 1,
    Paragraph = 2,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextInput {
    pub id: u32,
    pub custom_id: Box<str>,
    pub style: TextInputStyle,
    /// Deprecated by Discord in favour of [`Component::Label`]; still rendered.
    pub label: Option<Box<str>>,
    pub min_length: Option<u16>,
    pub max_length: Option<u16>,
    pub required: bool,
    pub value: Option<Box<str>>,
    pub placeholder: Option<Box<str>>,
}

impl Default for TextInput {
    fn default() -> Self {
        Self { id: 0, custom_id: "".into(), style: TextInputStyle::Short, label: None, min_length: None, max_length: None, required: true, value: None, placeholder: None }
    }
}

/// What an auto-populated select offers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum EntityKind {
    #[default]
    User = 5,
    Role = 6,
    Mentionable = 7,
    Channel = 8,
}

/// One pre-selected entity: an npub, a Role id or a Channel id (hex).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum DefaultKind {
    #[default]
    User = 0,
    Role = 1,
    Channel = 2,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DefaultValue {
    pub id: Box<str>,
    pub kind: DefaultKind,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EntitySelect {
    pub kind: EntityKind,
    pub id: u32,
    pub custom_id: Box<str>,
    pub placeholder: Option<Box<str>>,
    pub default_values: Vec<DefaultValue>,
    pub min_values: u8,
    pub max_values: u8,
    pub disabled: bool,
    pub required: bool,
    /// Channel selects only: which channel types to offer (Discord's numbers; Vector has text 0 and voice 2).
    pub channel_types: Vec<u8>,
}

impl Default for EntitySelect {
    fn default() -> Self {
        Self {
            kind: EntityKind::User, id: 0, custom_id: "".into(), placeholder: None, default_values: Vec::new(),
            min_values: 1, max_values: 1, disabled: false, required: true, channel_types: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GalleryItem {
    pub url: Box<str>,
    pub description: Option<Box<str>>,
    pub spoiler: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChoiceOption {
    pub value: Box<str>,
    pub label: Box<str>,
    pub description: Option<Box<str>>,
    pub default: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum MenuItemStyle {
    #[default]
    Default = 1,
    Danger = 2,
    Link = 3,
}

impl MenuItemStyle {
    pub fn from_u8(v: u8) -> Option<Self> {
        Some(match v {
            1 => Self::Default,
            2 => Self::Danger,
            3 => Self::Link,
            _ => return None,
        })
    }
}

/// One action in an overflow menu: a click like a button's, or a link.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MenuItem {
    pub id: u32,
    pub style: MenuItemStyle,
    pub label: Box<str>,
    pub description: Option<Box<str>>,
    pub emoji: Option<Emoji>,
    pub custom_id: Option<Box<str>>,
    pub url: Option<Box<str>>,
    pub disabled: bool,
}

/// Items under one optional header. Each of `items` is a [`Component::MenuItem`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MenuGroup {
    pub label: Option<Box<str>>,
    pub items: Vec<Component>,
}

/// One row of a collapsible: a label that shows or hides its components on the member's screen.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CollapsibleItem {
    pub label: Box<str>,
    pub description: Option<Box<str>>,
    /// Open when the message is first shown.
    pub expanded: bool,
    pub components: Vec<Component>,
}

/// How large a thumbnail draws. Responsive sizes shrink where the message is narrow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ThumbnailSize {
    #[default]
    LargeResponsive = 0,
    Large = 1,
    MediumResponsive = 2,
    Medium = 3,
    Small = 4,
}

impl ThumbnailSize {
    pub fn from_u8(v: u8) -> Option<Self> {
        Some(match v {
            0 => Self::LargeResponsive,
            1 => Self::Large,
            2 => Self::MediumResponsive,
            3 => Self::Medium,
            4 => Self::Small,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Spacing {
    #[default]
    Small = 1,
    Large = 2,
}

/// Discord component types 1-28, by their numbers.
#[derive(Clone, Debug, PartialEq)]
pub enum Component {
    ActionRow { id: u32, components: Vec<Component> },
    Button(Button),
    StringSelect(StringSelect),
    TextInput(TextInput),
    EntitySelect(EntitySelect),
    Section { id: u32, components: Vec<Component>, accessory: Box<Component> },
    TextDisplay { id: u32, content: Box<str> },
    Thumbnail { id: u32, url: Box<str>, description: Option<Box<str>>, spoiler: bool, size: ThumbnailSize },
    MediaGallery { id: u32, items: Vec<GalleryItem> },
    File { id: u32, url: Box<str>, spoiler: bool },
    Separator { id: u32, divider: bool, spacing: Spacing },
    Container { id: u32, components: Vec<Component>, accent_color: Option<u32>, spoiler: bool },
    Label { id: u32, label: Box<str>, description: Option<Box<str>>, component: Box<Component> },
    FileUpload { id: u32, custom_id: Box<str>, min_values: u8, max_values: u8, required: bool, file_types: Vec<Box<str>> },
    RadioGroup { id: u32, custom_id: Box<str>, options: Vec<ChoiceOption>, required: bool },
    CheckboxGroup { id: u32, custom_id: Box<str>, options: Vec<ChoiceOption>, min_values: u8, max_values: u8, required: bool },
    Checkbox { id: u32, custom_id: Box<str>, default: bool },
    Collapsible { id: u32, items: Vec<CollapsibleItem> },
    OverflowMenu { id: u32, groups: Vec<MenuGroup> },
    MenuItem(MenuItem),
    /// A modal's colour choice, `0xRRGGBB`.
    ColorPicker { id: u32, custom_id: Box<str>, required: bool, default: Option<u32> },
    /// A type this build doesn't know: kept in place so the rest renders.
    Unknown { kind: u8 },
}

pub mod kind {
    pub const ACTION_ROW: u8 = 1;
    pub const BUTTON: u8 = 2;
    pub const STRING_SELECT: u8 = 3;
    pub const TEXT_INPUT: u8 = 4;
    pub const USER_SELECT: u8 = 5;
    pub const ROLE_SELECT: u8 = 6;
    pub const MENTIONABLE_SELECT: u8 = 7;
    pub const CHANNEL_SELECT: u8 = 8;
    pub const SECTION: u8 = 9;
    pub const TEXT_DISPLAY: u8 = 10;
    pub const THUMBNAIL: u8 = 11;
    pub const MEDIA_GALLERY: u8 = 12;
    pub const FILE: u8 = 13;
    pub const SEPARATOR: u8 = 14;
    pub const CONTAINER: u8 = 17;
    pub const LABEL: u8 = 18;
    pub const FILE_UPLOAD: u8 = 19;
    pub const RADIO_GROUP: u8 = 21;
    pub const CHECKBOX_GROUP: u8 = 22;
    pub const CHECKBOX: u8 = 23;
    pub const COLLAPSIBLE: u8 = 24;
    pub const OVERFLOW_MENU: u8 = 25;
    pub const MENU_ACTION_ITEM: u8 = 26;
    pub const COLOR_PICKER: u8 = 28;
}

impl Component {
    /// Discord's numeric type.
    pub fn kind(&self) -> u8 {
        use kind::*;
        match self {
            Component::ActionRow { .. } => ACTION_ROW,
            Component::Button(_) => BUTTON,
            Component::StringSelect(_) => STRING_SELECT,
            Component::TextInput(_) => TEXT_INPUT,
            Component::EntitySelect(s) => s.kind as u8,
            Component::Section { .. } => SECTION,
            Component::TextDisplay { .. } => TEXT_DISPLAY,
            Component::Thumbnail { .. } => THUMBNAIL,
            Component::MediaGallery { .. } => MEDIA_GALLERY,
            Component::File { .. } => FILE,
            Component::Separator { .. } => SEPARATOR,
            Component::Container { .. } => CONTAINER,
            Component::Label { .. } => LABEL,
            Component::FileUpload { .. } => FILE_UPLOAD,
            Component::RadioGroup { .. } => RADIO_GROUP,
            Component::CheckboxGroup { .. } => CHECKBOX_GROUP,
            Component::Checkbox { .. } => CHECKBOX,
            Component::Collapsible { .. } => COLLAPSIBLE,
            Component::OverflowMenu { .. } => OVERFLOW_MENU,
            Component::MenuItem(_) => MENU_ACTION_ITEM,
            Component::ColorPicker { .. } => COLOR_PICKER,
            Component::Unknown { kind } => *kind,
        }
    }

    pub fn id(&self) -> u32 {
        match self {
            Component::ActionRow { id, .. }
            | Component::Section { id, .. }
            | Component::TextDisplay { id, .. }
            | Component::Thumbnail { id, .. }
            | Component::MediaGallery { id, .. }
            | Component::File { id, .. }
            | Component::Separator { id, .. }
            | Component::Container { id, .. }
            | Component::Label { id, .. }
            | Component::FileUpload { id, .. }
            | Component::RadioGroup { id, .. }
            | Component::CheckboxGroup { id, .. }
            | Component::Checkbox { id, .. }
            | Component::Collapsible { id, .. }
            | Component::OverflowMenu { id, .. }
            | Component::ColorPicker { id, .. } => *id,
            Component::MenuItem(i) => i.id,
            Component::Button(b) => b.id,
            Component::StringSelect(s) => s.id,
            Component::TextInput(t) => t.id,
            Component::EntitySelect(s) => s.id,
            Component::Unknown { .. } => 0,
        }
    }

    pub fn custom_id(&self) -> Option<&str> {
        match self {
            Component::Button(b) => b.custom_id.as_deref(),
            Component::StringSelect(s) => Some(&s.custom_id),
            Component::TextInput(t) => Some(&t.custom_id),
            Component::EntitySelect(s) => Some(&s.custom_id),
            Component::FileUpload { custom_id, .. }
            | Component::RadioGroup { custom_id, .. }
            | Component::CheckboxGroup { custom_id, .. }
            | Component::Checkbox { custom_id, .. }
            | Component::ColorPicker { custom_id, .. } => Some(custom_id),
            Component::MenuItem(i) => i.custom_id.as_deref(),
            _ => None,
        }
    }

    /// Visit the components directly inside this one, in reading order.
    pub fn each_child<'a>(&'a self, f: &mut dyn FnMut(&'a Component)) {
        match self {
            Component::ActionRow { components, .. } | Component::Container { components, .. } => components.iter().for_each(f),
            Component::Section { components, accessory, .. } => {
                components.iter().for_each(&mut *f);
                f(accessory);
            }
            Component::Label { component, .. } => f(component),
            Component::Collapsible { items, .. } => items.iter().flat_map(|i| &i.components).for_each(f),
            Component::OverflowMenu { groups, .. } => groups.iter().flat_map(|g| &g.items).for_each(f),
            _ => {}
        }
    }

    /// Visit this node and every descendant, depth first.
    pub fn walk<'a>(&'a self, f: &mut dyn FnMut(&'a Component)) {
        f(self);
        self.each_child(&mut |c| c.walk(f));
    }

    pub fn is_disabled(&self) -> bool {
        match self {
            Component::Button(b) => b.disabled,
            Component::StringSelect(s) => s.disabled,
            Component::EntitySelect(s) => s.disabled,
            Component::MenuItem(i) => i.disabled,
            _ => false,
        }
    }
}

/// A form a bot opens: Discord's modal, with the same components.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Modal {
    pub custom_id: Box<str>,
    pub title: Box<str>,
    pub components: Vec<Component>,
}
