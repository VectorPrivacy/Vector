//! Vector's Windows installer: one exe that installs, updates, repairs and removes the client.

pub mod args;
pub mod engine;
mod langs;
pub mod payload;
pub mod plan;
pub mod strings;
pub mod sys;
#[cfg(feature = "ui")]
pub mod setup;
#[cfg(feature = "ui")]
mod ui;
