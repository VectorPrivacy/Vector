//! Screen readers in the browser: GPUI's AccessKit tree mirrored as transparent DOM over the
//! canvas, each node an element with its ARIA role, name and state at the node's bounds, so a
//! reader's cursor and touch exploration land where the control is drawn.
//!
//! A page can't tell whether a screen reader runs, and building the tree costs every frame, so
//! the mirror starts behind one visually hidden button, first in the document (as Flutter's web
//! engine does). Activating it once keeps the mirror on for this browser.
//!
//! Mirror elements never take DOM focus: keys stay with the canvas and the IME mirror. A reader
//! activating an element clicks it, which reaches GPUI as an AccessKit `Click`.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use gpui::A11yCallbacks;
use gpui::accesskit::{self, Action, ActionRequest, Live, NodeId, Role, Toggled, TreeUpdate};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

const KEPT: &str = "gpui-a11y";

struct Entry {
    el: web_sys::HtmlElement,
    node: accesskit::Node,
    kids: Vec<NodeId>,
    /// The box last written: left, top, width, height in CSS pixels relative to the parent.
    placed: (f64, f64, f64, f64),
}

struct State {
    callbacks: Option<A11yCallbacks>,
    layer: Option<web_sys::HtmlElement>,
    enable: Option<web_sys::HtmlElement>,
    enable_label: String,
    active: bool,
    nodes: HashMap<NodeId, Entry>,
    /// Text runs by id: a field's words, which an update may leave out.
    runs: HashMap<NodeId, String>,
    root: Option<NodeId>,
    _click: Option<Closure<dyn FnMut(web_sys::Event)>>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State {
        callbacks: None,
        layer: None,
        enable: None,
        enable_label: "Enable screen reader support".into(),
        active: false,
        nodes: HashMap::new(),
        runs: HashMap::new(),
        root: None,
        _click: None,
    });
}

fn document() -> Option<web_sys::Document> {
    web_sys::window()?.document()
}

fn kept() -> bool {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(KEPT).ok().flatten())
        .is_some_and(|v| v == "1")
}

fn keep() {
    if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = s.set_item(KEPT, "1");
    }
}

/// The enable button's words, in the app's language.
pub fn set_enable_label(label: &str) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.enable_label = label.to_string();
        if let Some(b) = &s.enable {
            b.set_text_content(Some(label));
        }
    });
}

fn element(document: &web_sys::Document, tag: &str) -> Option<web_sys::HtmlElement> {
    document.create_element(tag).ok()?.dyn_into().ok()
}

pub(crate) fn init(callbacks: A11yCallbacks) {
    let Some(document) = document() else { return };
    let Some(body) = document.body() else { return };
    let Some(layer) = element(&document, "div") else { return };
    layer.set_id("gpui-a11y");
    let _ = layer.set_attribute(
        "style",
        "position:fixed;inset:0;overflow:hidden;opacity:0;pointer-events:none;z-index:1",
    );
    let click = Closure::<dyn FnMut(web_sys::Event)>::new(on_click);
    let _ = layer.add_event_listener_with_callback("click", click.as_ref().unchecked_ref());
    let enable = element(&document, "button");
    if let Some(b) = &enable {
        let _ = b.set_attribute(
            "style",
            "position:fixed;left:0;top:0;width:1px;height:1px;padding:0;border:0;margin:0;overflow:hidden;clip-path:inset(50%);white-space:nowrap",
        );
        let _ = b.set_attribute("type", "button");
        let start = Closure::<dyn FnMut()>::new(activate);
        let _ = b.add_event_listener_with_callback("click", start.as_ref().unchecked_ref());
        start.forget();
        let _ = body.prepend_with_node_1(b);
    }
    let _ = body.append_child(&layer);
    let on = kept();
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if let Some(b) = &enable {
            b.set_text_content(Some(&s.enable_label));
        }
        s.callbacks = Some(callbacks);
        s.layer = Some(layer);
        s.enable = enable;
        s._click = Some(click);
    });
    if on {
        activate();
    }
}

fn activate() {
    let tree = STATE.with(|s| {
        let mut s = s.borrow_mut();
        if s.active {
            return None;
        }
        s.active = true;
        if let Some(b) = s.enable.take() {
            b.remove();
        }
        Some(s.callbacks.as_ref().and_then(|c| (c.activation)()))
    });
    let Some(tree) = tree else { return };
    keep();
    if let Some(tree) = tree {
        apply(tree, dpr());
    }
}

fn dpr() -> f64 {
    web_sys::window().map(|w| w.device_pixel_ratio()).filter(|d| *d > 0.).unwrap_or(1.)
}

pub(crate) fn update(tree: TreeUpdate, scale: f32) {
    if STATE.with(|s| s.borrow().active) {
        apply(tree, scale as f64);
    }
}

fn on_click(event: web_sys::Event) {
    let mut at = event.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
    while let Some(el) = at {
        if let Some(id) = el.get_attribute("data-a11y").and_then(|v| v.parse::<u64>().ok()) {
            STATE.with(|s| {
                if let Some(c) = s.borrow().callbacks.as_ref() {
                    (c.action)(ActionRequest {
                        action: Action::Click,
                        target_tree: accesskit::TreeId::ROOT,
                        target_node: NodeId(id),
                        data: None,
                    });
                }
            });
            event.prevent_default();
            return;
        }
        at = el.parent_element();
    }
}

fn aria_role(role: Role) -> Option<&'static str> {
    Some(match role {
        Role::Button | Role::DefaultButton => "button",
        Role::Link => "link",
        Role::CheckBox => "checkbox",
        Role::Switch => "switch",
        Role::RadioButton => "radio",
        Role::RadioGroup => "radiogroup",
        Role::Slider => "slider",
        Role::TextInput | Role::MultilineTextInput | Role::SearchInput | Role::PasswordInput => "textbox",
        Role::ComboBox | Role::EditableComboBox => "combobox",
        Role::ListBox => "listbox",
        Role::ListBoxOption => "option",
        Role::Menu => "menu",
        Role::MenuBar => "menubar",
        Role::MenuItem => "menuitem",
        Role::MenuItemCheckBox => "menuitemcheckbox",
        Role::MenuItemRadio => "menuitemradio",
        Role::Tab => "tab",
        Role::TabList => "tablist",
        Role::TabPanel => "tabpanel",
        Role::Image => "img",
        Role::Heading => "heading",
        Role::List => "list",
        Role::ListItem => "listitem",
        Role::Dialog => "dialog",
        Role::AlertDialog => "alertdialog",
        Role::Alert => "alert",
        Role::Status => "status",
        Role::Tooltip => "tooltip",
        Role::ProgressIndicator => "progressbar",
        Role::Toolbar => "toolbar",
        Role::Group => "group",
        Role::Navigation => "navigation",
        Role::Main => "main",
        Role::Article => "article",
        Role::Feed => "feed",
        Role::Table => "table",
        Role::Row => "row",
        Role::Cell => "cell",
        Role::Grid => "grid",
        Role::GridCell => "gridcell",
        Role::Tree => "tree",
        Role::TreeItem => "treeitem",
        Role::ScrollBar => "scrollbar",
        _ => return None,
    })
}

fn set(el: &web_sys::HtmlElement, name: &str, value: Option<&str>) {
    match value {
        Some(v) => {
            if el.get_attribute(name).as_deref() != Some(v) {
                let _ = el.set_attribute(name, v);
            }
        }
        None => {
            let _ = el.remove_attribute(name);
        }
    }
}

/// A text field's contents: its value, else its text runs joined.
fn field_text(node: &accesskit::Node, runs: &HashMap<NodeId, String>) -> String {
    if let Some(v) = node.value() {
        return v.to_string();
    }
    node.children().iter().filter_map(|c| runs.get(c).map(String::as_str)).collect()
}

fn write(el: &web_sys::HtmlElement, id: NodeId, node: &accesskit::Node, runs: &HashMap<NodeId, String>) {
    let role = node.role();
    set(el, "role", aria_role(role));
    let text = matches!(role, Role::Label | Role::Paragraph | Role::Heading)
        .then(|| node.value().or(node.label()).unwrap_or_default());
    let field = is_field(role);
    let label = if text.is_some() { None } else { node.label().or(if field { node.placeholder() } else { None }) };
    set(el, "aria-label", label);
    set(el, "aria-description", node.description());
    set(el, "aria-hidden", node.is_hidden().then_some("true"));
    set(el, "aria-disabled", node.is_disabled().then_some("true"));
    set(el, "aria-readonly", (field && node.is_read_only()).then_some("true"));
    set(el, "aria-multiline", (role == Role::MultilineTextInput).then_some("true"));
    set(el, "aria-placeholder", if field { node.placeholder() } else { None });
    let checked = node.toggled().map(|t| match t {
        Toggled::True => "true",
        Toggled::False => "false",
        Toggled::Mixed => "mixed",
    });
    set(el, "aria-checked", checked);
    set(el, "aria-selected", node.is_selected().map(|s| if s { "true" } else { "false" }));
    set(el, "aria-expanded", node.is_expanded().map(|s| if s { "true" } else { "false" }));
    set(el, "aria-level", node.level().map(|l| l.to_string()).as_deref());
    let num = |v: Option<f64>| v.map(|v| v.to_string());
    set(el, "aria-valuenow", num(node.numeric_value()).as_deref());
    set(el, "aria-valuemin", num(node.min_numeric_value()).as_deref());
    set(el, "aria-valuemax", num(node.max_numeric_value()).as_deref());
    set(el, "aria-valuetext", if role == Role::Slider { node.value() } else { None });
    set(
        el,
        "aria-live",
        node.live().map(|l| match l {
            Live::Off => "off",
            Live::Polite => "polite",
            Live::Assertive => "assertive",
        }),
    );
    set(el, "data-a11y", Some(&id.0.to_string()));
    // Text nodes and fields carry their words as content; containers hold their children.
    if let Some(t) = text {
        if el.text_content().as_deref() != Some(t) {
            el.set_text_content(Some(t));
        }
    } else if field {
        let t = if role == Role::PasswordInput { String::new() } else { field_text(node, runs) };
        if el.text_content().unwrap_or_default() != t {
            el.set_text_content(Some(&t));
        }
    }
}

fn is_field(role: Role) -> bool {
    matches!(role, Role::TextInput | Role::MultilineTextInput | Role::SearchInput | Role::PasswordInput)
}

fn holds_children(role: Role) -> bool {
    !matches!(
        role,
        Role::Label | Role::Paragraph | Role::Heading | Role::TextInput | Role::MultilineTextInput | Role::SearchInput | Role::PasswordInput
    )
}

/// An update holds only the nodes that changed: the rest stand as last sent, and a node goes once
/// nothing reachable from the root names it.
fn apply(tree: TreeUpdate, scale: f64) {
    let Some(document) = document() else { return };
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let State { layer, nodes, runs, root: last_root, .. } = &mut *s;
        let Some(layer) = layer.clone() else { return };
        let Some(root) = tree.tree.as_ref().map(|t| t.root).or(*last_root) else { return };

        for (id, node) in &tree.nodes {
            if node.role() == Role::TextRun {
                runs.insert(*id, node.value().unwrap_or_default().to_string());
            }
        }
        for (id, node) in &tree.nodes {
            if node.role() == Role::TextRun {
                continue;
            }
            match nodes.get_mut(id) {
                // A field's words live in its text runs, which change under an equal node.
                Some(e) if e.node == *node && !is_field(node.role()) => {}
                Some(e) => {
                    write(&e.el, *id, node, runs);
                    e.node = node.clone();
                }
                None => {
                    let Some(el) = element(&document, "div") else { continue };
                    let _ = el.set_attribute("style", "position:absolute;left:0;top:0;width:0;height:0;margin:0;padding:0;white-space:pre");
                    write(&el, *id, node, runs);
                    nodes.insert(*id, Entry { el, node: node.clone(), kids: Vec::new(), placed: (0., 0., 0., 0.) });
                }
            }
        }

        // Walk from the root: order children as the tree does, and place each box inside its parent's.
        let mut live = HashSet::new();
        let mut live_runs = HashSet::new();
        let mut stack = vec![(root, 0., 0.)];
        while let Some((id, px, py)) = stack.pop() {
            if !live.insert(id) {
                continue;
            }
            let Some(e) = nodes.get(&id) else { continue };
            let role = e.node.role();
            let children: Vec<NodeId> = e.node.children().to_vec();
            if is_field(role) {
                live_runs.extend(children.iter().copied().filter(|c| runs.contains_key(c)));
            }
            let kids: Vec<NodeId> =
                if holds_children(role) { children.into_iter().filter(|c| nodes.contains_key(c)).collect() } else { Vec::new() };
            let Some(e) = nodes.get_mut(&id) else { continue };
            let (x, y, w, h) = match e.node.bounds() {
                Some(b) => (b.x0 / scale, b.y0 / scale, (b.x1 - b.x0) / scale, (b.y1 - b.y0) / scale),
                None => (px, py, 0., 0.),
            };
            let placed = (x - px, y - py, w, h);
            if placed != e.placed {
                let style = e.el.style();
                let _ = style.set_property("left", &format!("{}px", placed.0));
                let _ = style.set_property("top", &format!("{}px", placed.1));
                let _ = style.set_property("width", &format!("{}px", placed.2));
                let _ = style.set_property("height", &format!("{}px", placed.3));
                e.placed = placed;
            }
            let changed = kids != e.kids;
            let parent = e.el.clone();
            if changed {
                e.kids = kids.clone();
            }
            for k in kids.iter().rev() {
                stack.push((*k, x, y));
            }
            if changed {
                for k in &kids {
                    if let Some(c) = nodes.get(k) {
                        let _ = parent.append_child(&c.el);
                    }
                }
            }
        }

        if *last_root != Some(root) {
            if let Some(old) = last_root.and_then(|r| nodes.get(&r)) {
                old.el.remove();
            }
            if let Some(e) = nodes.get(&root) {
                let _ = layer.append_child(&e.el);
            }
            *last_root = Some(root);
        }
        nodes.retain(|id, e| {
            let keep = live.contains(id);
            if !keep {
                e.el.remove();
            }
            keep
        });
        runs.retain(|id, _| live_runs.contains(id));
    });
}
