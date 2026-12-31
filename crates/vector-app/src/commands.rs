//! The `/` command picker (`command-picker.js`, `CommandPopup.svelte`): the sectioned list
//! while the name is being typed, then the armed command's hint row.

use crate::kit::Tipped as _;
use std::rc::Rc;

use gpui::{AnyElement, App, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::*, px};
use crate::pic::img;

use crate::textcolor;
use crate::t;
use crate::theme::*;

pub const SYSTEM: &str = "system";
const RECENTS_CAP: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub enum ArgType {
    String,
    Int,
    Number,
    Bool,
    User,
    Choice,
    Color,
    Language,
    /// A bot's attachment option.
    File,
}

#[derive(Clone, Debug)]
pub struct Arg {
    pub name: String,
    pub kind: ArgType,
    pub required: bool,
    pub description: String,
    pub choices: Vec<String>,
    /// The bot suggests values as the member types.
    pub autocomplete: bool,
    /// What a file argument takes; none takes any.
    pub file_types: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Builtin {
    Effect,
    Time,
    Face(&'static str),
    Coinflip,
    Translate,
}

#[derive(Clone, Debug)]
pub struct Cmd {
    /// `system`, or the bot's npub.
    pub bot: String,
    pub name: String,
    pub description: String,
    pub args: Vec<Arg>,
    pub builtin: Option<Builtin>,
    pub aliases: &'static [&'static str],
    /// The bot runs it privately: neither the command nor its answer shows in the chat.
    pub private: bool,
    /// Community permission bits it asks of a member.
    pub permissions: u64,
}

impl Cmd {
    pub fn is_system(&self) -> bool {
        self.bot == SYSTEM
    }

    fn key(&self) -> String {
        format!("{}:{}", self.bot, self.name)
    }
}

fn arg(name: &str, kind: ArgType, required: bool, description: String) -> Arg {
    Arg { name: name.into(), kind, required, description, choices: Vec::new(), autocomplete: false, file_types: Vec::new() }
}

/// Commands built into Vector, listed after every bot's; a bot declaring the same name wins.
pub fn system_commands(effects: bool) -> Vec<Cmd> {
    let w = textcolor::color_word();
    let sys = |name: &str, description: String, args: Vec<Arg>, builtin, aliases| Cmd {
        bot: SYSTEM.into(),
        name: name.into(),
        description,
        args,
        builtin: Some(builtin),
        aliases,
        private: false,
        permissions: 0,
    };
    let ws = format!("{w}s");
    let text = || arg("text", ArgType::String, true, t::command_text_arg(w).into());
    let message = || arg("message", ArgType::String, false, t::command_message_arg().into());
    let mut out = Vec::new();
    if effects {
        out.push(sys("rainbow", t::command_rainbow(ws.as_str()).into(), vec![text()], Builtin::Effect, &[]));
        out.push(sys(
            "gradient",
            t::command_gradient(w).into(),
            vec![
                arg("from", ArgType::Color, true, t::command_gradient_from(w).into()),
                arg("to", ArgType::Color, true, t::command_gradient_to(w).into()),
                text(),
            ],
            Builtin::Effect,
            &[],
        ));
        out.push(sys(
            w,
            t::command_colour(w).into(),
            vec![arg(w, ArgType::Color, true, t::command_colour_arg(w).into()), text()],
            Builtin::Effect,
            &[],
        ));
    }
    out.push(sys(
        "time",
        t::command_time().into(),
        vec![arg("when", ArgType::String, true, t::command_time_arg().into())],
        Builtin::Time,
        &[],
    ));
    out.push(sys("shrug", t::command_face("¯\\_(ツ)_/¯").into(), vec![message()], Builtin::Face("¯\\_(ツ)_/¯"), &[]));
    out.push(sys(
        "flip",
        t::command_face("(╯°□°)╯︵ ┻━┻").into(),
        vec![message()],
        Builtin::Face("(╯°□°)╯︵ ┻━┻"),
        &["tableflip"],
    ));
    out.push(sys("unflip", t::command_face("┬─┬ノ( º _ ºノ)").into(), vec![message()], Builtin::Face("┬─┬ノ( º _ ºノ)"), &[]));
    out.push(sys("coinflip", t::command_coinflip().into(), Vec::new(), Builtin::Coinflip, &[]));
    out.push(sys(
        "translate",
        t::command_translate().into(),
        vec![
            arg("language", ArgType::Language, true, t::command_translate_language().into()),
            arg("text", ArgType::String, true, t::command_translate_text().into()),
        ],
        Builtin::Translate,
        &["tr"],
    ));
    out
}

/// The text a builtin with a fixed output sends.
fn builtin_text(b: Builtin, rest: &str) -> Option<String> {
    match b {
        Builtin::Face(face) if rest.is_empty() => Some(face.into()),
        Builtin::Face(face) => Some(format!("{rest} {face}")), // i18n-exempt: the text, then the face
        // Decided on the sender's device, as any dice roll in a chat is.
        Builtin::Coinflip => {
            let heads = rand::random::<bool>();
            Some(if heads { t::command_coinflip_heads() } else { t::command_coinflip_tails() }.into())
        }
        _ => None,
    }
}

/// A bot's command set, as a manifest declares it.
pub fn bot_commands(bot: &str, specs: &[vector_core::bot_interface::CommandSpec]) -> Vec<Cmd> {
    use vector_core::bot_interface::ArgType as T;
    vector_core::bot_interface::leaves(specs)
        .into_iter()
        .map(|leaf| Cmd {
            bot: bot.into(),
            name: leaf.path,
            description: crate::kit::one_line(&leaf.spec.description).into_owned(),
            args: leaf
                .spec
                .args
                .iter()
                .map(|a| Arg {
                    name: a.name.clone(),
                    kind: match a.arg_type {
                        _ if a.attachment => ArgType::File,
                        T::String => ArgType::String,
                        T::Int => ArgType::Int,
                        T::Number => ArgType::Number,
                        T::Bool => ArgType::Bool,
                        T::User => ArgType::User,
                        T::Choice => ArgType::Choice,
                    },
                    required: a.required,
                    description: crate::kit::one_line(&a.description).into_owned(),
                    choices: a.choices.clone(),
                    autocomplete: a.autocomplete,
                    file_types: a.file_types.clone(),
                })
                .collect(),
            builtin: None,
            aliases: &[],
            private: leaf.spec.ephemeral,
            permissions: leaf.permissions,
        })
        .collect()
}

/// One shell-style token from `s[i..]`: its value and where it ends; `Err` on an open quote.
fn next_token(s: &str, i: usize) -> Option<Result<(String, usize), ()>> {
    let rest = &s[i..];
    let start = i + (rest.len() - rest.trim_start().len());
    if start >= s.len() {
        return None;
    }
    let mut out = String::new();
    if s[start..].starts_with('"') {
        let mut it = s[start + 1..].char_indices().peekable();
        while let Some((k, c)) = it.next() {
            match c {
                '\\' if matches!(it.peek(), Some((_, '"' | '\\'))) => out.push(it.next().map_or(c, |x| x.1)),
                '"' => return Some(Ok((out, start + 1 + k + 1))),
                c => out.push(c),
            }
        }
        return Some(Err(()));
    }
    let len = s[start..].find(char::is_whitespace).unwrap_or(s.len() - start);
    Some(Ok((s[start..start + len].to_string(), start + len)))
}

/// Positional parse of what follows the name; an unquoted trailing string swallows the rest.
fn parse_args(cmd: &Cmd, rest: &str) -> Option<Vec<(String, String)>> {
    let mut out = Vec::new();
    let mut cursor = 0;
    for (i, a) in cmd.args.iter().enumerate() {
        let remainder = rest[cursor..].trim_start();
        if remainder.is_empty() {
            break;
        }
        let value = if i + 1 == cmd.args.len() && a.kind == ArgType::String && !remainder.starts_with('"') {
            cursor = rest.len();
            remainder.trim_end().to_string()
        } else {
            match next_token(rest, cursor) {
                None => break,
                Some(Err(())) => return None,
                Some(Ok((v, next))) => {
                    cursor = next;
                    v
                }
            }
        };
        if value.is_empty() && !a.required {
            continue;
        }
        out.push((a.name.clone(), value));
    }
    Some(out)
}

/// Why `v` doesn't fit `a`, naming the argument.
pub fn arg_error(a: &Arg, v: &str) -> Option<SharedString> {
    let n = a.name.as_str();
    if v.len() > 1024 {
        return Some(t::command_arg_too_long(n));
    }
    let bad = match a.kind {
        ArgType::Int => {
            let d = v.strip_prefix(['+', '-']).unwrap_or(v);
            (d.is_empty() || !d.bytes().all(|b| b.is_ascii_digit())).then(|| t::command_arg_whole_number(n))
        }
        ArgType::Number => (v.trim().is_empty() || !v.trim().parse::<f64>().is_ok_and(f64::is_finite)).then(|| t::command_arg_number(n)),
        // i18n-exempt: accepted input words
        ArgType::Bool => (!["true", "false", "yes", "no", "1", "0"].contains(&v.to_lowercase().as_str())).then(|| t::command_arg_bool(n)),
        ArgType::User => (!v.starts_with("npub1") || v.len() > 70).then(|| t::command_arg_user(n)),
        ArgType::Choice => (!a.choices.iter().any(|c| c == v)).then(|| t::command_arg_choice(a.choices.join(", "), n)),
        ArgType::Color => vector_core::text_color::hex(v).is_none().then(|| t::command_arg_colour(textcolor::color_word(), n)),
        ArgType::String | ArgType::Language | ArgType::File => None,
    };
    bad
}

/// The language of a `/translate`, once its word is finished.
fn translate_target(rest: &str, languages: &[&'static str]) -> Option<&'static str> {
    let (typed, _) = rest.trim_start().split_once(char::is_whitespace)?;
    crate::langnames::lookup(typed, languages)
}

/// Whether `rest` has reached the free text a command of Vector's ends in.
fn writes_message(cmd: &Cmd, rest: &str) -> bool {
    let Some((last, before)) = cmd.args.split_last() else { return false };
    if last.kind != ArgType::String || cmd.builtin == Some(Builtin::Translate) {
        return false;
    }
    let mut at = 0;
    for _ in before {
        let Some(Ok((_, next))) = next_token(rest, at) else { return false };
        at = next;
    }
    !rest[at..].trim().is_empty()
}

/// A `/translate` draft without the command: the words alone.
pub fn translate_words(draft: &str) -> &str {
    let after = draft.split_once(char::is_whitespace).map_or("", |(_, r)| r.trim_start());
    after.split_once(char::is_whitespace).map_or("", |(_, r)| r.trim_start())
}

fn validate(cmd: &Cmd, parsed: &[(String, String)]) -> Option<String> {
    for a in &cmd.args {
        // Typed words can't attach a file.
        match parsed.iter().find(|(n, _)| *n == a.name && a.kind != ArgType::File) {
            None if a.required => return Some(t::command_arg_missing(a.name.as_str()).into()),
            None => {}
            Some((_, v)) => {
                if let Some(e) = arg_error(a, v) {
                    return Some(e.into());
                }
            }
        }
    }
    None
}

/// What a send does with its text.
#[derive(Debug, PartialEq)]
pub enum Route {
    /// Ordinary chat text, unknown `/words` included.
    Plain,
    /// A known command with bad arguments: the send is refused and the draft kept.
    Error(String),
    /// An unknown `/word` while the bots' lists are still arriving: refused, as it may be private.
    Unsettled,
    /// A builtin rewrote the text.
    Text(String),
    /// A bot's command, tagged to it.
    Bot(String),
    /// A bot's private command, sent to it alone with its arguments by name.
    Private { bot: String, name: String, args: Vec<(String, String)> },
    /// `/translate`: the text, translated into `to`, back in the composer to edit before sending.
    Translate { to: &'static str, text: String },
}

pub struct Row {
    pub index: usize,
    pub cmd: Cmd,
    pub show_bot: bool,
}

pub struct Section {
    pub key: String,
    pub title: SharedString,
    pub avatar: Option<Face>,
    pub refreshing: bool,
    pub rows: Vec<Row>,
}

pub struct Hint {
    pub cmd: Cmd,
    pub current: usize,
    pub preview: Option<Vec<Hsla>>,
    /// What a pick inserts, its swatch, and its label when that isn't the value.
    pub choices: Vec<(String, Option<Hsla>, Option<String>)>,
}

pub enum View {
    Loading(String),
    List { sections: Vec<Section>, active: usize, count: usize },
    Hint(Hint),
}

/// A chat's bot commands as the backend last answered.
#[derive(Clone, Default)]
pub struct Snapshot {
    pub bots: usize,
    pub commands: Vec<Cmd>,
    /// Commands run from a message's or a member's menu.
    pub menus: Vec<MenuCmd>,
    pub fresh: bool,
}

impl Snapshot {
    /// No bot here to offer anything.
    pub fn is_empty(&self) -> bool {
        self.bots == 0 && self.commands.is_empty() && self.menus.is_empty()
    }
}

/// A bot command offered on a message's or a member's menu, under Apps.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuCmd {
    pub bot: String,
    pub name: String,
    pub target: vector_core::bot_interface::MenuTarget,
    pub permissions: u64,
}

/// One bot's entry as `get_chat_commands` answers it.
pub fn bot_entry(b: &serde_json::Value) -> Option<(Vec<Cmd>, Vec<MenuCmd>)> {
    let bot = b.get("bot")?.as_str()?;
    let specs: Vec<vector_core::bot_interface::CommandSpec> = serde_json::from_value(b.get("commands")?.clone()).ok()?;
    let menus: Vec<vector_core::bot_interface::MenuCommand> = b.get("menus").and_then(|m| serde_json::from_value(m.clone()).ok()).unwrap_or_default();
    Some((bot_commands(bot, &specs), bot_menus(bot, &menus)))
}

pub fn bot_menus(bot: &str, menus: &[vector_core::bot_interface::MenuCommand]) -> Vec<MenuCmd> {
    menus.iter().map(|m| MenuCmd { bot: bot.into(), name: m.name.clone(), target: m.target, permissions: m.default_member_permissions }).collect()
}

#[derive(Default)]
pub struct Picker {
    /// The target of a `/translate` whose words are being written.
    pub translating: Option<&'static str>,
    pub view: Option<View>,
    pub active: usize,
    /// The explicitly picked command: (chat, bot, name).
    pub armed: Option<(String, String, String)>,
    pub suppressed: Option<String>,
    pub recents: Vec<String>,
    pub scroll: gpui::ScrollHandle,
}

pub struct Ctx<'a> {
    pub chat: &'a str,
    pub snapshot: Option<&'a Snapshot>,
    pub loading: bool,
    pub effects: bool,
    /// The languages `/translate` writes in.
    pub languages: &'a [&'static str],
    pub bot_name: &'a dyn Fn(&str) -> (SharedString, Option<std::path::PathBuf>),
}

impl Ctx<'_> {
    fn all(&self) -> Vec<Cmd> {
        let mut out: Vec<Cmd> = self.snapshot.map(|s| s.commands.clone()).unwrap_or_default();
        out.extend(system_commands(self.effects));
        out
    }
}

impl Picker {
    pub fn is_list(&self) -> bool {
        matches!(self.view, Some(View::List { .. } | View::Loading(_)))
    }

    pub fn is_hint(&self) -> bool {
        matches!(self.view, Some(View::Hint(_)))
    }

    pub fn close(&mut self) {
        self.view = None;
        self.active = 0;
    }

    fn resolve(&self, ctx: &Ctx, name: &str) -> Option<Cmd> {
        let all = ctx.all();
        let prefer = self.armed.as_ref().filter(|a| a.2 == name).map(|a| a.1.clone());
        let named: Vec<&Cmd> = all.iter().filter(|c| c.name == name).collect();
        if let Some(c) = prefer.and_then(|b| named.iter().find(|c| c.bot == b)) {
            return Some((*c).clone());
        }
        if let Some(c) = named.first() {
            return Some((*c).clone());
        }
        let word = textcolor::color_word();
        all.iter()
            .find(|c| c.is_system() && ((["color", "colour"].contains(&name) && c.name == word) || c.aliases.contains(&name)))
            .cloned()
    }

    /// The command `rest` (a draft past its `/`) names, a subcommand's words taken together,
    /// and what follows the name.
    fn named<'t>(&self, ctx: &Ctx, rest: &'t str) -> Option<(Cmd, &'t str)> {
        let mut words = Vec::new();
        let mut ends = Vec::new();
        let mut at = 0;
        while words.len() < 3 {
            let Some(Ok((word, next))) = next_token(rest, at) else { break };
            words.push(word);
            ends.push(next);
            at = next;
        }
        (1..=words.len()).rev().find_map(|n| {
            let name = if n == 1 { words[0].clone() } else { words[..n].join(" ").to_lowercase() };
            self.resolve(ctx, &name).map(|c| (c, &rest[ends[n - 1]..]))
        })
    }

    /// Whether `/name` runs Vector's own command here.
    pub fn system_owns(&self, ctx: &Ctx, name: &str) -> bool {
        self.resolve(ctx, name).is_some_and(|c| c.is_system())
    }

    fn bump(&mut self, cmd: &Cmd) {
        let key = cmd.key();
        self.recents.retain(|k| *k != key);
        self.recents.insert(0, key);
        self.recents.truncate(RECENTS_CAP);
    }

    /// Re-read the draft: the list while the name is typed, the hint once past it.
    pub fn on_input(&mut self, ctx: &Ctx, text: &str) {
        self.translating = None;
        if !text.starts_with('/') {
            self.armed = None;
            self.suppressed = None;
            return self.close();
        }
        if self.armed.as_ref().is_some_and(|a| a.0 != ctx.chat) {
            self.armed = None;
        }
        if self.suppressed.as_deref().is_some_and(|s| s != text) {
            self.suppressed = None;
        }
        if !text.contains(char::is_whitespace) {
            self.active = 0;
            return self.render(ctx, &text[1..]);
        }
        let typed = text[1..].to_lowercase();
        let named = self.named(ctx, &text[1..]).filter(|(_, after)| !after.is_empty());
        if named.is_none() && ctx.all().iter().any(|c| c.name.starts_with(&typed)) {
            self.active = 0;
            return self.render(ctx, &text[1..]);
        }
        let after = named.as_ref().map_or("", |(_, after)| *after);
        match named.map(|(c, _)| c) {
            Some(c) if c.builtin == Some(Builtin::Time) => self.close(),
            // Past its arguments the draft is a message: the panel steps aside so the chat shows
            // and `:`, `@` and the rest suggest as usual.
            Some(c) if c.builtin == Some(Builtin::Translate) && let Some(to) = translate_target(after, ctx.languages) => {
                self.translating = Some(to);
                self.close();
            }
            Some(c) if c.is_system() && writes_message(&c, after) => self.close(),
            Some(c) if self.suppressed.as_deref() != Some(text) => self.hint(c, after, ctx.languages),
            _ => self.close(),
        }
    }

    fn render(&mut self, ctx: &Ctx, query: &str) {
        let q = query.to_lowercase();
        let mut matches: Vec<Cmd> = ctx.all().into_iter().filter(|c| c.name.contains(&q)).collect();
        matches.sort_by_key(|c| !c.name.starts_with(&q));
        if matches.is_empty() {
            let snap = ctx.snapshot;
            if snap.is_none() || (ctx.loading && snap.is_some_and(|s| s.bots != 0)) {
                let n = snap.map_or(0, |s| s.bots);
                let label = if n > 0 {
                    t::command_loading_bots(n).into()
                } else {
                    t::command_finding_bots().into()
                };
                self.view = Some(View::Loading(label));
            } else {
                self.close();
            }
            return;
        }
        let recent: Vec<Cmd> = self
            .recents
            .iter()
            .filter_map(|k| matches.iter().find(|c| c.key() == *k).cloned())
            .collect();
        let mut sections = Vec::new();
        let mut count = 0;
        let mut section = |key: String, title: SharedString, avatar, cmds: Vec<Cmd>, show_bot, refreshing| {
            let rows = cmds
                .into_iter()
                .map(|cmd| {
                    count += 1;
                    Row { index: count - 1, cmd, show_bot }
                })
                .collect();
            sections.push(Section { key, title, avatar, refreshing, rows });
        };
        if !recent.is_empty() {
            section("recent".into(), t::command_recent(), None, recent, true, false);
        }
        let refreshing = ctx.snapshot.is_some_and(|s| !s.fresh);
        let mut bots: Vec<String> = Vec::new();
        for c in &matches {
            if !bots.contains(&c.bot) {
                bots.push(c.bot.clone());
            }
        }
        for bot in bots {
            let cmds: Vec<Cmd> = matches.iter().filter(|c| c.bot == bot).cloned().collect();
            let (title, avatar) = if bot == SYSTEM {
                ("Vector".into(), Some(Face::Mark)) // i18n-exempt: the app's name
            } else {
                let (name, path) = (ctx.bot_name)(&bot);
                (name, Some(path.map_or(Face::Placeholder, Face::Path)))
            };
            let refresh = refreshing && bot != SYSTEM;
            section(bot, title, avatar, cmds, false, refresh);
        }
        if self.active >= count {
            self.active = 0;
        }
        self.view = Some(View::List { sections, active: self.active, count });
    }

    fn hint(&mut self, cmd: Cmd, rest: &str, languages: &[&'static str]) {
        let mut filled = 0;
        let mut cursor = 0;
        let mut partial = String::new();
        while filled < cmd.args.len() {
            let Some(Ok((v, next))) = next_token(rest, cursor) else { break };
            if next >= rest.len() && !rest.ends_with(char::is_whitespace) {
                partial = v;
                break;
            }
            cursor = next;
            filled += 1;
        }
        let current = filled.min(cmd.args.len().saturating_sub(1));
        let preview = cmd.is_system().then(|| {
            let mut typed = Vec::new();
            let mut at = 0;
            while typed.len() < 2 {
                let Some(Ok((v, next))) = next_token(rest, at) else { break };
                typed.push(v);
                at = next;
            }
            textcolor::effect_preview(&cmd.name, &typed)
        });
        let choices = match cmd.args.get(current).map(|a| &a.kind) {
            Some(ArgType::Choice) => cmd.args[current].choices.iter().map(|c| (c.clone(), None, None)).collect(),
            Some(ArgType::Color) => textcolor::color_choices(&partial).into_iter().map(|(n, c)| (n, Some(c), None)).collect(),
            Some(ArgType::Language) => crate::langnames::suggest(&partial, languages, 6)
                .into_iter()
                .map(|l| (l.to_string(), None, crate::langnames::english(l).map(str::to_string)))
                .collect(),
            _ => Vec::new(),
        };
        self.view = Some(View::Hint(Hint { cmd, current, preview: preview.flatten(), choices }));
    }

    pub fn move_active(&mut self, ctx: &Ctx, text: &str, by: isize) {
        if let Some(View::List { count, .. }) = self.view
            && count > 0
        {
            self.active = (self.active as isize + by).rem_euclid(count as isize) as usize;
            self.render(ctx, text.get(1..).unwrap_or(""));
            self.reveal_active();
        }
    }

    /// Scrolls the active row into view, clear of the pinned header above it.
    fn reveal_active(&self) {
        let Some(View::List { sections, active, .. }) = &self.view else { return };
        let mut child = 0;
        let Some((head, row)) = sections.iter().find_map(|s| {
            let head = child;
            child += 1 + s.rows.len();
            s.rows.iter().position(|r| r.index == *active).map(|at| (head, head + 1 + at))
        }) else {
            return;
        };
        let bounds = |ix| self.scroll.bounds_for_item(ix);
        let (Some(first), Some(head), Some(row)) = (bounds(0), bounds(head), bounds(row)) else {
            return self.scroll.scroll_to_item(row);
        };
        let top = f32::from(row.top() - first.top());
        let bottom = top + f32::from(row.size.height);
        let room = f32::from(self.scroll.bounds().size.height) - 2.;
        let at = -f32::from(self.scroll.offset().y);
        let to = if top - f32::from(head.size.height) < at {
            top - f32::from(head.size.height)
        } else if bottom > at + room {
            bottom - room
        } else {
            return;
        };
        let max = f32::from(self.scroll.max_offset().y).max(0.);
        self.scroll.set_offset(gpui::point(px(0.), px(-to.clamp(0., max))));
    }

    pub fn row(&self, i: usize) -> Option<Cmd> {
        let Some(View::List { sections, .. }) = &self.view else { return None };
        sections.iter().flat_map(|s| &s.rows).find(|r| r.index == i).map(|r| r.cmd.clone())
    }

    /// A pick: the text the draft becomes, and whether that is the send.
    pub fn select(&mut self, chat: &str, cmd: &Cmd) -> (String, bool) {
        self.suppressed = None;
        self.close();
        self.armed = Some((chat.into(), cmd.bot.clone(), cmd.name.clone()));
        if cmd.args.is_empty() {
            return (format!("/{}", cmd.name), true);
        }
        (format!("/{} ", cmd.name), false)
    }

    /// The hint's choice in place of the word being typed.
    pub fn insert_choice(text: &str, value: &str) -> String {
        let base = if text.ends_with(char::is_whitespace) {
            text.to_string()
        } else {
            let cut = text.rfind(char::is_whitespace).map_or(0, |i| i + 1);
            text[..cut].to_string()
        };
        let base = if base.starts_with('/') { base } else if text.ends_with(' ') { text.into() } else { format!("{text} ") }; // i18n-exempt: joins typed text
        format!("{base}{value} ") // i18n-exempt: joins typed text
    }

    pub fn first_choice(&self) -> Option<String> {
        match &self.view {
            Some(View::Hint(h)) => h.choices.first().map(|c| c.0.clone()),
            _ => None,
        }
    }

    pub fn suppress(&mut self, text: &str) {
        self.suppressed = Some(text.into());
        self.close();
    }

    /// Send-time routing (`routeForSend`).
    pub fn route(&mut self, ctx: &Ctx, text: &str) -> Route {
        let Some(rest) = text.strip_prefix('/') else { return Route::Plain };
        if rest.starts_with('"') {
            return Route::Plain;
        }
        let Some(Ok((name, _))) = next_token(rest, 0) else { return Route::Plain };
        if name.is_empty() {
            return Route::Plain;
        }
        let Some((cmd, after)) = self.named(ctx, rest) else {
            // A bot's private command must not leave as public text just because its list has not arrived:
            // an answer that isn't fresh is only what was stored, with the relays still being asked.
            return if ctx.loading || ctx.snapshot.is_none_or(|s| !s.fresh) { Route::Unsettled } else { Route::Plain };
        };
        let name = cmd.name.clone();
        if cmd.builtin == Some(Builtin::Translate) {
            return self.route_translate(ctx, &cmd, after);
        }
        if let Some(t) = cmd.builtin.and_then(|b| builtin_text(b, after.trim())) {
            self.bump(&cmd);
            self.armed = None;
            self.close();
            return Route::Text(t);
        }
        if cmd.builtin == Some(Builtin::Effect) {
            let picked = self.armed.as_ref().is_some_and(|a| a.0 == ctx.chat && a.1 == SYSTEM && a.2 == cmd.name);
            return match textcolor::command(text) {
                Some(c) if c.body.is_ok() => {
                    self.bump(&cmd);
                    self.armed = None;
                    self.close();
                    textcolor::command_to_markup(text).map_or(Route::Plain, Route::Text)
                }
                Some(c) if picked => Route::Error(format!("/{} {}", cmd.name, c.body.err().unwrap_or_default())),
                _ => Route::Plain,
            };
        }
        if cmd.is_system() {
            return Route::Plain;
        }
        let Some(parsed) = parse_args(&cmd, after) else {
            return Route::Error(t::command_unclosed_quote(name).into());
        };
        if let Some(e) = validate(&cmd, &parsed) {
            return Route::Error(t::command_error(name, e).into());
        }
        self.bump(&cmd);
        self.armed = None;
        self.close();
        if cmd.private {
            let args = parsed.into_iter().filter(|(n, _)| !cmd.args.iter().any(|a| a.kind == ArgType::File && a.name == *n)).collect();
            return Route::Private { bot: cmd.bot, name: cmd.name, args };
        }
        Route::Bot(cmd.bot)
    }
}

impl Picker {
    /// `/translate <language> <text>`: everything after the language is the text, as typed.
    fn route_translate(&mut self, ctx: &Ctx, cmd: &Cmd, after: &str) -> Route {
        let after = after.trim_start();
        let (typed, text) = after.split_once(char::is_whitespace).unwrap_or((after, ""));
        if typed.is_empty() {
            let missing = t::command_arg_missing("language");
            return Route::Error(t::command_error(cmd.name.as_str(), missing.as_ref()).into());
        }
        let Some(to) = crate::langnames::lookup(typed, ctx.languages) else {
            return Route::Error(t::command_translate_unknown(typed).into());
        };
        let text = text.trim();
        if text.is_empty() {
            let missing = t::command_arg_missing("text");
            return Route::Error(t::command_error(cmd.name.as_str(), missing.as_ref()).into());
        }
        self.bump(cmd);
        self.armed = None;
        self.close();
        Route::Translate { to, text: text.to_string() }
    }
}

/// The composer's bar while the words of a `/translate` are typed.
pub fn translate_strip(to: &str, on_cancel: impl Fn(&mut Window, &mut App) + 'static) -> AnyElement {
    let language = crate::langnames::english(to).unwrap_or(to).to_string();
    div()
        .size_full()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(gpui::svg().path("icons/globe.svg").size(px(15.)).flex_shrink_0().text_color(c(PRIMARY)))
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_size(px(13.5))
                .text_color(white_a(0.85))
                .child(t::composer_translating_into(language)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_right()
                .text_size(px(12.))
                .text_color(white_a(0.45))
                .child(match crate::pad::name(crate::pad::PadAction::Enter) {
                    Some(button) => t::composer_translating_hint_pad(button),
                    None if crate::pad::in_use() => SharedString::default(),
                    None => t::composer_translating_hint(),
                }),
        )
        .child(
            div()
                .id("translate-cancel")
                .aria_label(t::composer_translating_cancel())
                .absolute()
                .right(px(10.5 - 44.))
                .size(px(24.))
                .p(px(3.))
                .cursor_pointer()
                .on_click(move |_, w, cx| on_cancel(w, cx))
                .child(gpui::svg().path("icons/cancel.svg").size(px(18.)).text_color(c(crate::timeline::DANGER))),
        )
        .into_any_element()
}

const PANEL_BG: u32 = 0x0a0a0a;

/// A private command's eye: nobody else sees it run.
fn private_mark(id: String) -> impl IntoElement {
    div()
        .id(SharedString::from(id))
        .flex_shrink_0()
        .flex()
        .items_center()
        .child(gpui::svg().path("icons/eye.svg").size(px(13.)).text_color(ca(255, 255, 255, 0.5)))
        .tip(t::bot_command_private())
}

fn arg_chip(label: &str, optional: bool, current: bool) -> gpui::Div {
    div()
        .flex_shrink_0()
        .px(px(6.))
        .py(px(1.))
        .rounded(px(4.))
        .text_size(px(12.))
        .line_height(px(24.))
        .when(current, |d| d.bg(c(PRIMARY)).text_color(c(PANEL_BG)).font_weight(FontWeight::SEMIBOLD))
        .when(!current, |d| d.bg(ca(255, 255, 255, 0.08)).text_color(ca(255, 255, 255, 0.75)))
        .when(optional && !current, |d| d.opacity(0.55))
        .child(label.to_string())
}

#[derive(Clone)]
pub enum Face {
    /// Vector's own commands wear the logo mark, a tall shape rather than a face.
    Mark,
    Path(std::path::PathBuf),
    Placeholder,
}

fn avatar(face: &Face) -> AnyElement {
    let base = |i: gpui::Stateful<gpui::Img>| i.size(px(16.)).flex_shrink_0();
    match face {
        Face::Mark => base(img("icons/vector-mark.svg")).object_fit(gpui::ObjectFit::Contain).into_any_element(),
        Face::Path(p) => base(crate::pic::img_face(p.clone(), 40.).object_fit(gpui::ObjectFit::Cover)).rounded_full().into_any_element(),
        Face::Placeholder => base(img(crate::theme::user_face())).rounded_full().into_any_element(),
    }
}

fn spinner(size: f32) -> AnyElement {
    let thick = if size < 12. { 1.5 } else { 2. };
    div()
        .size(px(size))
        .flex_shrink_0()
        .child(crate::attachments::spinner(size, thick, 0.8, 0.25, ca(255, 255, 255, 0.15), c(PRIMARY)))
        .into_any_element()
}

/// `.command-selector`, anchored above the composer.
pub fn view(
    p: &Picker,
    bot_face: &dyn Fn(&str) -> (SharedString, Option<std::path::PathBuf>),
    pick: Rc<dyn Fn(usize, &mut Window, &mut App)>,
    choose: Rc<dyn Fn(String, &mut Window, &mut App)>,
    vw: f32,
) -> Option<AnyElement> {
    let narrow = vw <= 520.;
    let view = p.view.as_ref()?;
    let panel = div()
        .id("command-selector")
        .absolute()
        .bottom(px(-1.))
        // `AnchoredPanel`'s `viewportInset`: 10px clear of a phone's edges.
        .when(vw < 900., |d| d.left(px(10.)))
        .when(vw >= 900., |d| d.left_0())
        .w_full()
        .max_w(px(422f32.min(vw - 18.)))
        .max_h(px(328.))
        .overflow_y_scroll()
        // Hidden both ways, the clip takes the panel's rounding.
        .overflow_x_hidden()
        // The wheel belongs to the list, never the chat behind it.
        .occlude()
        .bg(c(PANEL_BG))
        .border_1()
        .border_color(c(0x2c2e2f))
        .rounded(px(12.))
        .shadow(vec![gpui::BoxShadow {
            color: ca(0, 0, 0, 0.5),
            offset: gpui::point(px(0.), px(-8.)),
            blur_radius: px(32.),
            spread_radius: px(0.),
            inset: false,
        }])
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation());
    let body: AnyElement = match view {
        View::Loading(label) => panel
            .min_h(px(56.))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(12.))
                    .py(px(10.))
                    .text_size(px(13.))
                    .text_color(ca(255, 255, 255, 0.65))
                    .child(spinner(14.))
                    .child(label.clone()),
            )
            .into_any_element(),
        View::List { sections, active, .. } => {
            let header = |s: &Section| -> AnyElement {
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(12.))
                    .pt(px(8.))
                    .pb(px(4.))
                    .bg(c(PANEL_BG))
                    .text_size(px(11.))
                    .line_height(px(24.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c(PRIMARY))
                    .children(s.avatar.as_ref().map(avatar))
                    .child(div().opacity(0.7).min_w_0().truncate().child(s.title.to_uppercase()))
                    .when(s.refreshing, |d| {
                        d.child(
                            div()
                                .ml_auto()
                                .flex()
                                .items_center()
                                .gap(px(5.))
                                .text_size(px(10.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(ca(255, 255, 255, 0.42))
                                .child(spinner(9.))
                                .child(t::command_checking_updates()),
                        )
                    })
                    .into_any_element()
            };
            let mut child = 0;
            let pinned = sections
                .iter()
                .map(|s| {
                    let at = child;
                    child += 1 + s.rows.len();
                    (at, header(s))
                })
                .collect();
            panel
                .track_scroll(&p.scroll)
                .pb(px(6.))
                .children(sections.iter().flat_map(|s| {
                    std::iter::once(header(s)).chain(s.rows.iter().map(|r| {
                        let i = r.index;
                        let pick = pick.clone();
                        let on = i == *active;
                        let (face, tip) = if !r.show_bot {
                            (None, None)
                        } else if r.cmd.is_system() {
                            (Some(avatar(&Face::Mark)), Some(SharedString::from("Vector"))) // i18n-exempt: the app's name
                        } else {
                            let (name, path) = bot_face(&r.cmd.bot);
                            (Some(avatar(&path.map_or(Face::Placeholder, Face::Path))), Some(name))
                        };
                        div()
                            .id(SharedString::from(format!("cmd-{}", r.cmd.key())))
                            .when_some(tip, |d, t| d.tip(t))
                            .relative()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x(px(8.))
                            .gap_y(px(2.))
                            .px(px(12.))
                            .py(px(8.))
                            .min_w_0()
                            .cursor_pointer()
                            .text_size(px(14.))
                            .line_height(px(24.))
                            .text_color(ca(255, 255, 255, 0.9))
                            .when(on, |d| d.bg(ca(255, 255, 255, 0.08)))
                            .hover(|d| d.bg(ca(255, 255, 255, 0.08)))
                            .child(
                                crate::kit::StateBar {
                                    key: SharedString::from(format!("cmd-bar-{}", r.cmd.key())),
                                    left: 0.,
                                    width: 3.,
                                    edge: true,
                                    radius: 3.,
                                    tick: crate::kit::Tick::Frac(0.35),
                                    full: crate::kit::Full::Inset(4.),
                                }
                                .view(on, on, c(PRIMARY)),
                            )
                            .on_mouse_down(gpui::MouseButton::Left, move |_, w, cx| {
                                cx.stop_propagation();
                                pick(i, w, cx)
                            })
                            .children(face)
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(gpui::white())
                                    .child(format!("/{}", r.cmd.name)),
                            )
                            .when(r.cmd.private, |d| d.child(private_mark(format!("cmd-private-{i}"))))
                            .children(r.cmd.args.iter().map(|a| arg_chip(&a.name, !a.required, false)))
                            .when(!r.cmd.description.is_empty(), |d| {
                                d.child(
                                    div()
                                        .min_w_0()
                                        .map(|d| {
                                            if narrow {
                                                d.flex_basis(gpui::relative(1.)).mt(px(-1.)).line_height(px(15.)).line_clamp(2).text_ellipsis()
                                            } else {
                                                d.flex_1().truncate().text_right()
                                            }
                                        })
                                        .text_size(px(12.))
                                        .text_color(ca(255, 255, 255, 0.45))
                                        .child(r.cmd.description.clone()),
                                )
                            })
                            .into_any_element()
                    }))
                }))
                .child(crate::kit::Sticky::new(p.scroll.clone(), pinned))
                .into_any_element()
        }
        View::Hint(h) => {
            let cur = h.cmd.args.get(h.current);
            panel
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .px(px(12.))
                        .pt(px(8.))
                        .pb(px(6.))
                        .text_size(px(14.))
                        .line_height(px(24.))
                        .min_w_0()
                        .child(
                            div()
                                .flex_shrink_0()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(gpui::white())
                                .child(format!("/{}", h.cmd.name)),
                        )
                        .when(h.cmd.private, |d| d.child(private_mark("hint-private".into())))
                        .children(h.cmd.args.iter().enumerate().map(|(i, a)| {
                            arg_chip(&a.name, !a.required, i == h.current)
                                .id(SharedString::from(format!("hint-arg-{i}")))
                                .when(!a.description.is_empty(), |d| d.tip(a.description.clone()))
                        }))
                        .when(!h.cmd.description.is_empty(), |d| {
                            d.child(
                                div()
                                    .ml_auto()
                                    .pl(px(8.))
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(12.))
                                    .text_color(ca(255, 255, 255, 0.45))
                                    .child(h.cmd.description.clone()),
                            )
                        }),
                )
                .children(h.preview.as_ref().map(|stops| {
                    let n = stops.len().max(2) - 1;
                    div().h(px(4.)).mx(px(12.)).mb(px(6.)).rounded(px(2.)).flex().overflow_hidden().children(
                        stops.windows(2).map(|w| {
                            div().flex_1().h_full().bg(gpui::linear_gradient(
                                90.,
                                gpui::linear_color_stop(w[0], 0.),
                                gpui::linear_color_stop(w[1], 1.),
                            ))
                        }).collect::<Vec<_>>(),
                    ).when(n == 0, |d| d)
                }))
                .children(cur.filter(|a| !a.description.is_empty()).map(|a| {
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(6.))
                        .px(px(12.))
                        .pb(px(8.))
                        .text_size(px(12.))
                        .line_height(px(24.))
                        .text_color(ca(255, 255, 255, 0.6))
                        .child(div().flex_shrink_0().font_weight(FontWeight::SEMIBOLD).text_color(c(PRIMARY)).child(a.name.clone()))
                        .child(a.description.clone())
                }))
                .when(!h.choices.is_empty(), |d| {
                    d.child(div().flex().flex_wrap().gap(px(6.)).px(px(12.)).pt(px(2.)).pb(px(8.)).children(
                        h.choices.iter().map(|(v, color, label)| {
                            let choose = choose.clone();
                            let value = v.clone();
                            div()
                                .id(SharedString::from(format!("choice-{v}")))
                                .flex()
                                .items_center()
                                .px(px(8.))
                                .py(px(2.))
                                .rounded(px(10.))
                                .bg(ca(255, 255, 255, 0.08))
                                .border_1()
                                .border_color(ca(255, 255, 255, 0.12))
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .text_color(ca(255, 255, 255, 0.85))
                                .cursor_pointer()
                                .hover(|d| d.bg(c(PRIMARY)).text_color(c(PANEL_BG)))
                                .on_mouse_down(gpui::MouseButton::Left, move |_, w, cx| {
                                    cx.stop_propagation();
                                    choose(value.clone(), w, cx)
                                })
                                .children(color.map(|c| div().size(px(8.)).mr(px(5.)).rounded_full().bg(c)))
                                .child(label.clone().unwrap_or_else(|| v.clone()))
                        }),
                    ))
                })
                .into_any_element()
        }
    };
    Some(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx<'a>(f: &'a dyn Fn(&str) -> (SharedString, Option<std::path::PathBuf>)) -> Ctx<'a> {
        static EMPTY: Snapshot = Snapshot { bots: 0, commands: Vec::new(), menus: Vec::new(), fresh: true };
        Ctx { chat: "c", snapshot: Some(&EMPTY), loading: false, effects: true, languages: &["en", "ja", "zh-Hans"], bot_name: f }
    }

    #[test]
    fn routes_translate_into_the_composer() {
        let f = |_: &str| (SharedString::from(""), None);
        let ctx = ctx(&f);
        let mut p = Picker::default();
        assert_eq!(p.route(&ctx, "/tr jp how are you?"), Route::Translate { to: "ja", text: "how are you?".into() });
        assert_eq!(p.route(&ctx, "/translate Chinese  \"quoted\" text "), Route::Translate { to: "zh-Hans", text: "\"quoted\" text".into() });
        assert!(matches!(p.route(&ctx, "/tr klingon hi"), Route::Error(_)));
        assert!(matches!(p.route(&ctx, "/tr ja"), Route::Error(_)));
        assert!(matches!(p.route(&ctx, "/tr"), Route::Error(_)));
    }

    #[test]
    fn the_panel_steps_aside_for_the_message() {
        let face = |_: &str| (SharedString::default(), None);
        let ctx = ctx(&face);
        let mut p = Picker::default();
        for typing in ["/tr ", "/tr j", "/tr jp", "/tr nope hello", "/shrug ", "/shrug"] {
            p.on_input(&ctx, typing);
            assert!(p.view.is_some() && p.translating.is_none(), "{typing}");
        }
        for typing in ["/tr jp ", "/tr jp hello :wave", "/translate jp @al"] {
            p.on_input(&ctx, typing);
            assert!(p.view.is_none(), "{typing}");
            assert_eq!(p.translating, Some("ja"), "{typing}");
        }
        for typing in ["/shrug oh :we", "/flip @al"] {
            p.on_input(&ctx, typing);
            assert!(p.view.is_none(), "{typing}");
        }
        p.on_input(&ctx, "hello");
        assert_eq!(p.translating, None);
        assert_eq!(translate_words("/tr jp  how are you? "), "how are you? ");
        assert_eq!(translate_words("/tr jp "), "");
    }

    #[test]
    fn routes_builtins() {
        let f = |_: &str| (SharedString::from(""), None);
        let ctx = ctx(&f);
        let mut p = Picker::default();
        assert_eq!(p.route(&ctx, "/shrug ok"), Route::Text("ok ¯\\_(ツ)_/¯".into()));
        assert_eq!(p.route(&ctx, "/tableflip"), Route::Text("(╯°□°)╯︵ ┻━┻".into()));
        assert_eq!(p.route(&ctx, "/rainbow hi"), Route::Text("<rainbow>hi</rainbow>".into()));
        assert_eq!(p.route(&ctx, "/color me impressed"), Route::Plain);
        assert_eq!(p.route(&ctx, "/nope x"), Route::Plain);
        assert_eq!(p.recents, vec!["system:rainbow", "system:flip", "system:shrug"]);
        p.armed = Some(("c".into(), SYSTEM.into(), "gradient".into()));
        assert!(matches!(p.route(&ctx, "/gradient red x"), Route::Error(_)));
    }

    #[test]
    fn an_unknown_command_waits_for_the_bots_lists() {
        let f = |_: &str| (SharedString::from(""), None);
        let mut p = Picker::default();
        let spec = serde_json::json!({ "bot": "npub1bot", "commands": [{ "name": "secret", "description": "A private answer", "ephemeral": true }] });
        let stored = Snapshot { bots: 1, ..Default::default() };
        let without = Snapshot { bots: 1, fresh: true, ..Default::default() };
        let with = Snapshot { bots: 1, commands: bot_entry(&spec).unwrap().0, fresh: true, ..Default::default() };
        let at = |snapshot, loading| Ctx { chat: "c", snapshot, loading, effects: true, languages: &[], bot_name: &f };
        assert_eq!(p.route(&at(None, false), "/secret 7"), Route::Unsettled);
        assert_eq!(p.route(&at(Some(&stored), true), "/secret 7"), Route::Unsettled);
        assert_eq!(p.route(&at(Some(&stored), false), "/secret 7"), Route::Unsettled, "only what was stored, the relays still asked");
        assert!(matches!(p.route(&at(None, false), "/shrug"), Route::Text(_)), "Vector's own never wait");
        assert_eq!(p.route(&at(None, false), "hello"), Route::Plain);
        assert_eq!(p.route(&at(Some(&without), false), "/secret 7"), Route::Plain, "no bot here has it");
        assert!(matches!(p.route(&at(Some(&with), false), "/secret"), Route::Private { .. }));
    }

    #[test]
    fn a_bot_entry_carries_its_menu_commands() {
        use vector_core::bot_interface::MenuTarget;
        let b = serde_json::json!({
            "bot": "npub1bot",
            "commands": [{ "name": "roll", "description": "Roll a die" }],
            "menus": [{ "name": "Count words", "target": "message" }, { "name": "Wave", "target": "user" }],
        });
        let (cmds, menus) = bot_entry(&b).unwrap();
        assert_eq!(cmds[0].name, "roll");
        assert_eq!(
            menus,
            [
                MenuCmd { bot: "npub1bot".into(), name: "Count words".into(), target: MenuTarget::Message, permissions: 0 },
                MenuCmd { bot: "npub1bot".into(), name: "Wave".into(), target: MenuTarget::User, permissions: 0 },
            ]
        );
        let (_, none) = bot_entry(&serde_json::json!({ "bot": "npub1bot", "commands": [] })).unwrap();
        assert!(none.is_empty());
    }

    #[test]
    fn lists_and_hints() {
        let f = |_: &str| (SharedString::from(""), None);
        let ctx = ctx(&f);
        let mut p = Picker::default();
        p.on_input(&ctx, "/fl");
        let Some(View::List { sections, .. }) = &p.view else { panic!() };
        let names: Vec<&str> = sections[0].rows.iter().map(|r| r.cmd.name.as_str()).collect();
        assert_eq!(names, ["flip", "unflip", "coinflip"]);
        p.on_input(&ctx, "/gradient re");
        let Some(View::Hint(h)) = &p.view else { panic!() };
        assert_eq!(h.current, 0);
        assert_eq!(h.choices[0].0, "red");
        p.on_input(&ctx, "/time fri");
        assert!(p.view.is_none());
        assert_eq!(Picker::insert_choice("/gradient re", "red"), "/gradient red ");
    }

    #[test]
    fn parses_quoted_args() {
        let cmd = Cmd {
            bot: "b".into(),
            name: "say".into(),
            description: String::new(),
            args: vec![arg("who", ArgType::String, true, String::new()), arg("what", ArgType::String, true, String::new())],
            builtin: None,
            aliases: &[],
            private: false,
            permissions: 0,
        };
        let got = parse_args(&cmd, r#" "a \"b\"" rest of it "#).unwrap();
        assert_eq!(got, vec![("who".into(), "a \"b\"".into()), ("what".into(), "rest of it".into())]);
        assert!(parse_args(&cmd, " \"open").is_none());
    }
}
