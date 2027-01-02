//! No controller source on this platform.

use tokio::sync::mpsc::UnboundedSender;

pub fn grab(_: bool) {}

pub fn share(_: bool) {}

pub fn start(_: UnboundedSender<super::Pad>) {}
