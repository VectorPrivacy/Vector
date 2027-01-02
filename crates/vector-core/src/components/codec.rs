//! Compact wire form of a [`Components`] tree.
//!
//! `[header][body]`: the header is the format version, with the high bit set when the body is
//! raw-deflated. The body is a flags varint (bit 0 = Components V2) and a list of nodes. A node is
//! its type byte (0 = embed, else Discord's component type), its body length, then a field mask
//! and the fields in a fixed order: optional fields are present when their mask bit is set,
//! booleans live in the mask alone. Length-prefixed nodes let an older reader skip a type it
//! doesn't know, and fields appended to a type later are ignored by readers that stop early.

use super::model::*;

pub const VERSION: u8 = 1;
const DEFLATED: u8 = 0x80;
/// Inflate never produces more than this, so a hostile body can't balloon in memory.
pub const MAX_INFLATED: usize = 64 * 1024;
const MAX_DEPTH: u8 = 6;
const MAX_NODES: usize = 512;
const EMBED: u8 = 0;
/// Bodies shorter than this rarely deflate smaller.
const DEFLATE_FROM: usize = 48;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    Empty,
    Version,
    Inflate,
    Truncated,
    Utf8,
    TooDeep,
    TooMany,
    Invalid,
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "components: {self:?}")
    }
}

impl std::error::Error for DecodeError {}

// ── Writing ──────────────────────────────────────────────────────────────────

pub(crate) fn put_u(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

pub(crate) fn put_s(out: &mut Vec<u8>, s: &str) {
    put_u(out, s.len() as u64);
    out.extend_from_slice(s.as_bytes());
}

/// One node's mask and the fields behind it.
#[derive(Default)]
struct F {
    mask: u64,
    bit: u32,
    buf: Vec<u8>,
}

impl F {
    fn flag(&mut self, on: bool) {
        if on {
            self.mask |= 1 << self.bit;
        }
        self.bit += 1;
    }
    fn opt_s(&mut self, v: Option<&str>) {
        self.flag(v.is_some());
        if let Some(s) = v {
            put_s(&mut self.buf, s);
        }
    }
    fn opt_u(&mut self, v: Option<u64>) {
        self.flag(v.is_some());
        if let Some(n) = v {
            put_u(&mut self.buf, n);
        }
    }
    fn id(&mut self, id: u32) {
        self.opt_u((id != 0).then_some(id as u64));
    }
    fn s(&mut self, s: &str) {
        put_s(&mut self.buf, s);
    }
    fn u(&mut self, n: u64) {
        put_u(&mut self.buf, n);
    }
    fn emoji(&mut self, e: Option<&Emoji>) {
        self.flag(e.is_some());
        if let Some(e) = e {
            let mut f = F::default();
            f.opt_s(e.url.as_deref());
            f.flag(e.animated);
            f.s(&e.name);
            f.finish(&mut self.buf);
        }
    }
    fn nodes(&mut self, list: &[Component]) {
        put_u(&mut self.buf, list.len() as u64);
        for c in list {
            put_component(&mut self.buf, c);
        }
    }
    fn finish(self, out: &mut Vec<u8>) {
        put_u(out, self.mask);
        out.extend_from_slice(&self.buf);
    }
}

fn node(out: &mut Vec<u8>, kind: u8, f: F) {
    let mut body = Vec::with_capacity(f.buf.len() + 2);
    f.finish(&mut body);
    out.push(kind);
    put_u(out, body.len() as u64);
    out.extend_from_slice(&body);
}

fn put_choice_options(f: &mut F, options: &[ChoiceOption]) {
    f.u(options.len() as u64);
    for o in options {
        let mut g = F::default();
        g.opt_s(o.description.as_deref());
        g.flag(o.default);
        g.s(&o.value);
        g.s(&o.label);
        g.finish(&mut f.buf);
    }
}

fn opt_count(v: u8, default: u8) -> Option<u64> {
    (v != default).then_some(v as u64)
}

pub(crate) fn put_component(out: &mut Vec<u8>, c: &Component) {
    let mut f = F::default();
    match c {
        Component::ActionRow { id, components } => {
            f.id(*id);
            f.nodes(components);
        }
        Component::Button(b) => {
            f.id(b.id);
            f.u(b.style as u64);
            f.opt_s(b.label.as_deref());
            f.emoji(b.emoji.as_ref());
            f.opt_s(b.custom_id.as_deref());
            f.opt_s(b.url.as_deref());
            f.flag(b.disabled);
        }
        Component::StringSelect(s) => {
            f.id(s.id);
            f.s(&s.custom_id);
            f.opt_s(s.placeholder.as_deref());
            f.opt_u(opt_count(s.min_values, 1));
            f.opt_u(opt_count(s.max_values, 1));
            f.flag(s.disabled);
            f.flag(!s.required);
            f.u(s.options.len() as u64);
            for o in &s.options {
                let mut g = F::default();
                g.opt_s(o.description.as_deref());
                g.emoji(o.emoji.as_ref());
                g.flag(o.default);
                g.s(&o.label);
                g.s(&o.value);
                g.finish(&mut f.buf);
            }
        }
        Component::TextInput(t) => {
            f.id(t.id);
            f.s(&t.custom_id);
            f.flag(t.style == TextInputStyle::Paragraph);
            f.opt_s(t.label.as_deref());
            f.opt_u(t.min_length.map(u64::from));
            f.opt_u(t.max_length.map(u64::from));
            f.flag(!t.required);
            f.opt_s(t.value.as_deref());
            f.opt_s(t.placeholder.as_deref());
        }
        Component::EntitySelect(s) => {
            f.id(s.id);
            f.s(&s.custom_id);
            f.opt_s(s.placeholder.as_deref());
            f.opt_u(opt_count(s.min_values, 1));
            f.opt_u(opt_count(s.max_values, 1));
            f.flag(s.disabled);
            f.flag(!s.required);
            f.flag(!s.default_values.is_empty());
            if !s.default_values.is_empty() {
                f.u(s.default_values.len() as u64);
                for d in &s.default_values {
                    f.buf.push(d.kind as u8);
                    f.s(&d.id);
                }
            }
            f.flag(!s.channel_types.is_empty());
            if !s.channel_types.is_empty() {
                f.u(s.channel_types.len() as u64);
                f.buf.extend_from_slice(&s.channel_types);
            }
        }
        Component::Section { id, components, accessory } => {
            f.id(*id);
            f.nodes(components);
            put_component(&mut f.buf, accessory);
        }
        Component::TextDisplay { id, content } => {
            f.id(*id);
            f.s(content);
        }
        Component::Thumbnail { id, url, description, spoiler, size } => {
            f.id(*id);
            f.s(url);
            f.opt_s(description.as_deref());
            f.flag(*spoiler);
            f.opt_u((*size != ThumbnailSize::default()).then_some(*size as u64));
        }
        Component::MediaGallery { id, items } => {
            f.id(*id);
            f.u(items.len() as u64);
            for it in items {
                let mut g = F::default();
                g.opt_s(it.description.as_deref());
                g.flag(it.spoiler);
                g.s(&it.url);
                g.finish(&mut f.buf);
            }
        }
        Component::File { id, url, spoiler } => {
            f.id(*id);
            f.s(url);
            f.flag(*spoiler);
        }
        Component::Separator { id, divider, spacing } => {
            f.id(*id);
            f.flag(!divider);
            f.flag(*spacing == Spacing::Large);
        }
        Component::Container { id, components, accent_color, spoiler } => {
            f.id(*id);
            f.opt_u(accent_color.map(u64::from));
            f.flag(*spoiler);
            f.nodes(components);
        }
        Component::Label { id, label, description, component } => {
            f.id(*id);
            f.s(label);
            f.opt_s(description.as_deref());
            put_component(&mut f.buf, component);
        }
        Component::FileUpload { id, custom_id, min_values, max_values, required, file_types } => {
            f.id(*id);
            f.s(custom_id);
            f.opt_u(opt_count(*min_values, 1));
            f.opt_u(opt_count(*max_values, 1));
            f.flag(!required);
            f.flag(!file_types.is_empty());
            if !file_types.is_empty() {
                f.u(file_types.len() as u64);
                for t in file_types {
                    f.s(t);
                }
            }
        }
        Component::RadioGroup { id, custom_id, options, required } => {
            f.id(*id);
            f.s(custom_id);
            f.flag(!required);
            put_choice_options(&mut f, options);
        }
        Component::CheckboxGroup { id, custom_id, options, min_values, max_values, required } => {
            f.id(*id);
            f.s(custom_id);
            f.opt_u(opt_count(*min_values, 1));
            f.opt_u(opt_count(*max_values, options.len().min(255) as u8));
            f.flag(!required);
            put_choice_options(&mut f, options);
        }
        Component::Checkbox { id, custom_id, default } => {
            f.id(*id);
            f.s(custom_id);
            f.flag(*default);
        }
        Component::Collapsible { id, items } => {
            f.id(*id);
            f.u(items.len() as u64);
            for it in items {
                let mut g = F::default();
                g.opt_s(it.description.as_deref());
                g.flag(it.expanded);
                g.s(&it.label);
                g.nodes(&it.components);
                g.finish(&mut f.buf);
            }
        }
        Component::OverflowMenu { id, groups } => {
            f.id(*id);
            f.u(groups.len() as u64);
            for group in groups {
                let mut g = F::default();
                g.opt_s(group.label.as_deref());
                g.nodes(&group.items);
                g.finish(&mut f.buf);
            }
        }
        Component::MenuItem(i) => {
            f.id(i.id);
            f.u(i.style as u64);
            f.s(&i.label);
            f.opt_s(i.description.as_deref());
            f.emoji(i.emoji.as_ref());
            f.opt_s(i.custom_id.as_deref());
            f.opt_s(i.url.as_deref());
            f.flag(i.disabled);
        }
        Component::ColorPicker { id, custom_id, required, default } => {
            f.id(*id);
            f.s(custom_id);
            f.flag(!required);
            f.opt_u(default.map(u64::from));
        }
        Component::Unknown { .. } => {}
    }
    node(out, c.kind(), f);
}

fn put_embed(out: &mut Vec<u8>, e: &Embed) {
    let mut f = F::default();
    f.opt_s(e.title.as_deref());
    f.opt_s(e.description.as_deref());
    f.opt_s(e.url.as_deref());
    f.opt_u(e.timestamp);
    f.opt_u(e.color.map(u64::from));
    f.opt_s(e.footer.as_ref().map(|x| &*x.text));
    f.opt_s(e.footer.as_ref().and_then(|x| x.icon_url.as_deref()));
    f.opt_s(e.image.as_deref());
    f.opt_s(e.thumbnail.as_deref());
    f.opt_s(e.author.as_ref().map(|x| &*x.name));
    f.opt_s(e.author.as_ref().and_then(|x| x.url.as_deref()));
    f.opt_s(e.author.as_ref().and_then(|x| x.icon_url.as_deref()));
    f.flag(!e.fields.is_empty());
    if !e.fields.is_empty() {
        f.u(e.fields.len() as u64);
        for fl in &e.fields {
            let mut g = F::default();
            g.flag(fl.inline);
            g.s(&fl.name);
            g.s(&fl.value);
            g.finish(&mut f.buf);
        }
    }
    node(out, EMBED, f);
}

/// The tree's body before compression.
pub(crate) fn encode_body(c: &Components) -> Vec<u8> {
    let mut out = Vec::with_capacity(64);
    put_u(&mut out, c.v2 as u64);
    put_u(&mut out, (c.embeds.len() + c.components.len()) as u64);
    for e in &c.embeds {
        put_embed(&mut out, e);
    }
    for comp in &c.components {
        put_component(&mut out, comp);
    }
    out
}

/// Header + body, raw-deflated when that is smaller.
pub(crate) fn frame(body: Vec<u8>) -> Vec<u8> {
    if body.len() >= DEFLATE_FROM {
        let packed = miniz_oxide::deflate::compress_to_vec(&body, 9);
        if packed.len() < body.len() {
            let mut out = Vec::with_capacity(packed.len() + 1);
            out.push(VERSION | DEFLATED);
            out.extend_from_slice(&packed);
            return out;
        }
    }
    let mut out = Vec::with_capacity(body.len() + 1);
    out.push(VERSION);
    out.extend_from_slice(&body);
    out
}

pub(crate) fn unframe(bytes: &[u8]) -> Result<std::borrow::Cow<'_, [u8]>, DecodeError> {
    let (&head, rest) = bytes.split_first().ok_or(DecodeError::Empty)?;
    if head & !DEFLATED != VERSION {
        return Err(DecodeError::Version);
    }
    if head & DEFLATED == 0 {
        if rest.len() > MAX_INFLATED {
            return Err(DecodeError::TooMany);
        }
        return Ok(std::borrow::Cow::Borrowed(rest));
    }
    miniz_oxide::inflate::decompress_to_vec_with_limit(rest, MAX_INFLATED)
        .map(std::borrow::Cow::Owned)
        .map_err(|_| DecodeError::Inflate)
}

/// The wire bytes of a tree.
pub fn encode(c: &Components) -> Vec<u8> {
    frame(encode_body(c))
}

// ── Reading ──────────────────────────────────────────────────────────────────

pub(crate) struct R<'a> {
    b: &'a [u8],
    nodes: usize,
}

impl<'a> R<'a> {
    pub(crate) fn new(b: &'a [u8]) -> Self {
        R { b, nodes: 0 }
    }
    pub(crate) fn done(&self) -> bool {
        self.b.is_empty()
    }
    pub(crate) fn byte(&mut self) -> Result<u8, DecodeError> {
        let (&v, rest) = self.b.split_first().ok_or(DecodeError::Truncated)?;
        self.b = rest;
        Ok(v)
    }
    pub(crate) fn u(&mut self) -> Result<u64, DecodeError> {
        let mut v = 0u64;
        for shift in (0..64).step_by(7) {
            let b = self.byte()?;
            v |= ((b & 0x7f) as u64) << shift;
            if b & 0x80 == 0 {
                return Ok(v);
            }
        }
        Err(DecodeError::Invalid)
    }
    pub(crate) fn take(&mut self, n: usize) -> Result<&'a [u8], DecodeError> {
        if n > self.b.len() {
            return Err(DecodeError::Truncated);
        }
        let (head, rest) = self.b.split_at(n);
        self.b = rest;
        Ok(head)
    }
    pub(crate) fn len(&mut self) -> Result<usize, DecodeError> {
        let n = self.u()?;
        if n > self.b.len() as u64 {
            return Err(DecodeError::Truncated);
        }
        Ok(n as usize)
    }
    pub(crate) fn s(&mut self) -> Result<Box<str>, DecodeError> {
        let n = self.len()?;
        let raw = self.take(n)?;
        std::str::from_utf8(raw).map(Into::into).map_err(|_| DecodeError::Utf8)
    }
    /// A list length, bounded by what's left: every element takes at least one byte.
    fn count(&mut self) -> Result<usize, DecodeError> {
        self.len()
    }
    fn small(&mut self) -> Result<u8, DecodeError> {
        u8::try_from(self.u()?).map_err(|_| DecodeError::Invalid)
    }
}

struct M {
    mask: u64,
    bit: u32,
}

impl M {
    fn read(r: &mut R) -> Result<Self, DecodeError> {
        Ok(M { mask: r.u()?, bit: 0 })
    }
    fn has(&mut self) -> bool {
        let on = self.bit < 64 && (self.mask >> self.bit) & 1 == 1;
        self.bit += 1;
        on
    }
    fn opt_s(&mut self, r: &mut R) -> Result<Option<Box<str>>, DecodeError> {
        if self.has() { r.s().map(Some) } else { Ok(None) }
    }
    fn opt_u(&mut self, r: &mut R) -> Result<Option<u64>, DecodeError> {
        if self.has() { r.u().map(Some) } else { Ok(None) }
    }
    fn id(&mut self, r: &mut R) -> Result<u32, DecodeError> {
        Ok(self.opt_u(r)?.map(|v| v as u32).unwrap_or(0))
    }
    fn count(&mut self, r: &mut R, default: u8) -> Result<u8, DecodeError> {
        match self.opt_u(r)? {
            Some(v) => u8::try_from(v).map_err(|_| DecodeError::Invalid),
            None => Ok(default),
        }
    }
    fn emoji(&mut self, r: &mut R) -> Result<Option<Emoji>, DecodeError> {
        if !self.has() {
            return Ok(None);
        }
        let mut m = M::read(r)?;
        let url = m.opt_s(r)?;
        let animated = m.has();
        Ok(Some(Emoji { name: r.s()?, url, animated }))
    }
}

fn nodes(r: &mut R, depth: u8) -> Result<Vec<Component>, DecodeError> {
    let n = r.count()?;
    let mut out = Vec::with_capacity(n.min(16));
    for _ in 0..n {
        out.push(component(r, depth)?);
    }
    Ok(out)
}

fn choice_options(r: &mut R) -> Result<Vec<ChoiceOption>, DecodeError> {
    let n = r.count()?;
    let mut out = Vec::with_capacity(n.min(16));
    for _ in 0..n {
        let mut m = M::read(r)?;
        let description = m.opt_s(r)?;
        let default = m.has();
        out.push(ChoiceOption { value: r.s()?, label: r.s()?, description, default });
    }
    Ok(out)
}

/// One node; `depth` counts from the top of the tree.
pub(crate) fn component(r: &mut R, depth: u8) -> Result<Component, DecodeError> {
    if depth >= MAX_DEPTH {
        return Err(DecodeError::TooDeep);
    }
    r.nodes += 1;
    if r.nodes > MAX_NODES {
        return Err(DecodeError::TooMany);
    }
    let kind = r.byte()?;
    let len = r.len()?;
    let body = r.take(len)?;
    let mut inner = R { b: body, nodes: r.nodes };
    let out = component_body(&mut inner, kind, depth + 1);
    r.nodes = inner.nodes;
    out
}

fn component_body(r: &mut R, k: u8, depth: u8) -> Result<Component, DecodeError> {
    use kind::*;
    if k == EMBED || !matches!(k, 1..=14 | 17..=19 | 21..=26 | 28) {
        return Ok(Component::Unknown { kind: k });
    }
    let mut m = M::read(r)?;
    let id = m.id(r)?;
    Ok(match k {
        ACTION_ROW => Component::ActionRow { id, components: nodes(r, depth)? },
        BUTTON => {
            let style = ButtonStyle::from_u8(r.small()?).ok_or(DecodeError::Invalid)?;
            let label = m.opt_s(r)?;
            let emoji = m.emoji(r)?;
            let custom_id = m.opt_s(r)?;
            let url = m.opt_s(r)?;
            Component::Button(Button { id, style, label, emoji, custom_id, url, disabled: m.has() })
        }
        STRING_SELECT => {
            let custom_id = r.s()?;
            let placeholder = m.opt_s(r)?;
            let min_values = m.count(r, 1)?;
            let max_values = m.count(r, 1)?;
            let disabled = m.has();
            let required = !m.has();
            let n = r.count()?;
            let mut options = Vec::with_capacity(n.min(25));
            for _ in 0..n {
                let mut g = M::read(r)?;
                let description = g.opt_s(r)?;
                let emoji = g.emoji(r)?;
                let default = g.has();
                options.push(SelectOption { label: r.s()?, value: r.s()?, description, emoji, default });
            }
            Component::StringSelect(StringSelect { id, custom_id, options, placeholder, min_values, max_values, disabled, required })
        }
        TEXT_INPUT => {
            let custom_id = r.s()?;
            let style = if m.has() { TextInputStyle::Paragraph } else { TextInputStyle::Short };
            let label = m.opt_s(r)?;
            let min_length = m.opt_u(r)?.map(|v| v.min(u16::MAX as u64) as u16);
            let max_length = m.opt_u(r)?.map(|v| v.min(u16::MAX as u64) as u16);
            let required = !m.has();
            let value = m.opt_s(r)?;
            let placeholder = m.opt_s(r)?;
            Component::TextInput(TextInput { id, custom_id, style, label, min_length, max_length, required, value, placeholder })
        }
        USER_SELECT..=CHANNEL_SELECT => {
            let kind = match k {
                USER_SELECT => EntityKind::User,
                ROLE_SELECT => EntityKind::Role,
                MENTIONABLE_SELECT => EntityKind::Mentionable,
                _ => EntityKind::Channel,
            };
            let custom_id = r.s()?;
            let placeholder = m.opt_s(r)?;
            let min_values = m.count(r, 1)?;
            let max_values = m.count(r, 1)?;
            let disabled = m.has();
            let required = !m.has();
            let mut default_values = Vec::new();
            if m.has() {
                let n = r.count()?;
                for _ in 0..n {
                    let kind = match r.byte()? {
                        0 => DefaultKind::User,
                        1 => DefaultKind::Role,
                        2 => DefaultKind::Channel,
                        _ => return Err(DecodeError::Invalid),
                    };
                    default_values.push(DefaultValue { id: r.s()?, kind });
                }
            }
            let mut channel_types = Vec::new();
            if m.has() {
                let n = r.count()?;
                channel_types.extend_from_slice(r.take(n)?);
            }
            Component::EntitySelect(EntitySelect { kind, id, custom_id, placeholder, default_values, min_values, max_values, disabled, required, channel_types })
        }
        SECTION => {
            let components = nodes(r, depth)?;
            let accessory = Box::new(component(r, depth)?);
            Component::Section { id, components, accessory }
        }
        TEXT_DISPLAY => Component::TextDisplay { id, content: r.s()? },
        THUMBNAIL => {
            let url = r.s()?;
            let description = m.opt_s(r)?;
            let spoiler = m.has();
            let size = match m.opt_u(r)? {
                Some(v) => u8::try_from(v).ok().and_then(ThumbnailSize::from_u8).unwrap_or_default(),
                None => ThumbnailSize::default(),
            };
            Component::Thumbnail { id, url, description, spoiler, size }
        }
        MEDIA_GALLERY => {
            let n = r.count()?;
            let mut items = Vec::with_capacity(n.min(10));
            for _ in 0..n {
                let mut g = M::read(r)?;
                let description = g.opt_s(r)?;
                let spoiler = g.has();
                items.push(GalleryItem { url: r.s()?, description, spoiler });
            }
            Component::MediaGallery { id, items }
        }
        FILE => {
            let url = r.s()?;
            Component::File { id, url, spoiler: m.has() }
        }
        SEPARATOR => {
            let divider = !m.has();
            let spacing = if m.has() { Spacing::Large } else { Spacing::Small };
            Component::Separator { id, divider, spacing }
        }
        CONTAINER => {
            let accent_color = m.opt_u(r)?.map(|v| (v & 0xFF_FFFF) as u32);
            let spoiler = m.has();
            Component::Container { id, components: nodes(r, depth)?, accent_color, spoiler }
        }
        LABEL => {
            let label = r.s()?;
            let description = m.opt_s(r)?;
            Component::Label { id, label, description, component: Box::new(component(r, depth)?) }
        }
        FILE_UPLOAD => {
            let custom_id = r.s()?;
            let min_values = m.count(r, 1)?;
            let max_values = m.count(r, 1)?;
            let required = !m.has();
            let mut file_types = Vec::new();
            if m.has() {
                let n = r.count()?;
                for _ in 0..n {
                    file_types.push(r.s()?);
                }
            }
            Component::FileUpload { id, custom_id, min_values, max_values, required, file_types }
        }
        RADIO_GROUP => {
            let custom_id = r.s()?;
            let required = !m.has();
            Component::RadioGroup { id, custom_id, required, options: choice_options(r)? }
        }
        CHECKBOX_GROUP => {
            let custom_id = r.s()?;
            let min = m.opt_u(r)?;
            let max = m.opt_u(r)?;
            let required = !m.has();
            let options = choice_options(r)?;
            let min_values = u8::try_from(min.unwrap_or(1)).map_err(|_| DecodeError::Invalid)?;
            let max_values = u8::try_from(max.unwrap_or(options.len() as u64)).map_err(|_| DecodeError::Invalid)?;
            Component::CheckboxGroup { id, custom_id, options, min_values, max_values, required }
        }
        CHECKBOX => {
            let custom_id = r.s()?;
            Component::Checkbox { id, custom_id, default: m.has() }
        }
        COLLAPSIBLE => {
            let n = r.count()?;
            let mut items = Vec::with_capacity(n.min(10));
            for _ in 0..n {
                let mut g = M::read(r)?;
                let description = g.opt_s(r)?;
                let expanded = g.has();
                items.push(CollapsibleItem { label: r.s()?, description, expanded, components: nodes(r, depth)? });
            }
            Component::Collapsible { id, items }
        }
        OVERFLOW_MENU => {
            let n = r.count()?;
            let mut groups = Vec::with_capacity(n.min(8));
            for _ in 0..n {
                let mut g = M::read(r)?;
                let label = g.opt_s(r)?;
                groups.push(MenuGroup { label, items: nodes(r, depth)? });
            }
            Component::OverflowMenu { id, groups }
        }
        MENU_ACTION_ITEM => {
            let style = MenuItemStyle::from_u8(r.small()?).ok_or(DecodeError::Invalid)?;
            let label = r.s()?;
            let description = m.opt_s(r)?;
            let emoji = m.emoji(r)?;
            let custom_id = m.opt_s(r)?;
            let url = m.opt_s(r)?;
            Component::MenuItem(MenuItem { id, style, label, description, emoji, custom_id, url, disabled: m.has() })
        }
        COLOR_PICKER => {
            let custom_id = r.s()?;
            let required = !m.has();
            let default = m.opt_u(r)?.map(|v| (v & 0xFF_FFFF) as u32);
            Component::ColorPicker { id, custom_id, required, default }
        }
        _ => Component::Unknown { kind: k },
    })
}

fn embed(r: &mut R) -> Result<Embed, DecodeError> {
    let mut m = M::read(r)?;
    let title = m.opt_s(r)?;
    let description = m.opt_s(r)?;
    let url = m.opt_s(r)?;
    let timestamp = m.opt_u(r)?;
    let color = m.opt_u(r)?.map(|v| (v & 0xFF_FFFF) as u32);
    let footer_text = m.opt_s(r)?;
    let footer_icon = m.opt_s(r)?;
    let image = m.opt_s(r)?;
    let thumbnail = m.opt_s(r)?;
    let author_name = m.opt_s(r)?;
    let author_url = m.opt_s(r)?;
    let author_icon = m.opt_s(r)?;
    let mut fields = Vec::new();
    if m.has() {
        let n = r.count()?;
        fields.reserve(n.min(25));
        for _ in 0..n {
            let mut g = M::read(r)?;
            let inline = g.has();
            fields.push(EmbedField { name: r.s()?, value: r.s()?, inline });
        }
    }
    Ok(Embed {
        title,
        description,
        url,
        timestamp,
        color,
        footer: footer_text.map(|text| EmbedFooter { text, icon_url: footer_icon }),
        image,
        thumbnail,
        author: author_name.map(|name| EmbedAuthor { name, url: author_url, icon_url: author_icon }),
        fields,
    })
}

pub(crate) fn decode_body(body: &[u8]) -> Result<Components, DecodeError> {
    let mut r = R::new(body);
    let flags = r.u()?;
    let n = r.count()?;
    let mut out = Components { v2: flags & 1 == 1, ..Default::default() };
    for _ in 0..n {
        if r.b.first() == Some(&EMBED) {
            r.nodes += 1;
            if r.nodes > MAX_NODES {
                return Err(DecodeError::TooMany);
            }
            r.byte()?;
            let len = r.len()?;
            let mut inner = R::new(r.take(len)?);
            out.embeds.push(embed(&mut inner)?);
        } else {
            out.components.push(component(&mut r, 0)?);
        }
    }
    Ok(out)
}

/// A tree from its wire bytes. Never panics, never allocates past [`MAX_INFLATED`] of input.
pub fn decode(bytes: &[u8]) -> Result<Components, DecodeError> {
    decode_body(&unframe(bytes)?)
}

/// A list of nodes on its own (a modal's body).
pub(crate) fn put_nodes(out: &mut Vec<u8>, list: &[Component]) {
    put_u(out, list.len() as u64);
    for c in list {
        put_component(out, c);
    }
}

pub(crate) fn read_nodes(r: &mut R) -> Result<Vec<Component>, DecodeError> {
    nodes(r, 0)
}

/// A form framed like a tree, for a bot's manifest.
pub(crate) fn encode_modal(m: &Modal) -> Vec<u8> {
    let mut body = Vec::with_capacity(64);
    put_s(&mut body, &m.custom_id);
    put_s(&mut body, &m.title);
    put_nodes(&mut body, &m.components);
    frame(body)
}

pub(crate) fn decode_modal(bytes: &[u8]) -> Result<Modal, DecodeError> {
    let body = unframe(bytes)?;
    let mut r = R::new(&body);
    Ok(Modal { custom_id: r.s()?, title: r.s()?, components: read_nodes(&mut r)? })
}
