//! Builds without FFmpeg trim nothing: the buttons that would open the editor aren't drawn.

use std::path::PathBuf;

use gpui::{Context, EventEmitter, Window, div, prelude::*};

pub const AVAILABLE: bool = false;

#[allow(dead_code)]
pub enum Event {
    Saved(PathBuf),
    Closed,
}

pub struct ClipEditor;

impl EventEmitter<Event> for ClipEditor {}

impl ClipEditor {
    pub fn new(_: PathBuf, _: Option<PathBuf>, _: &mut Context<Self>) -> Self {
        ClipEditor
    }

    pub fn hush(&mut self) {}

    pub fn close(&mut self, _: &mut Context<Self>) {}
}

impl Render for ClipEditor {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}
