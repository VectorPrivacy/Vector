//! No controller source on this platform.

use tokio::sync::mpsc::UnboundedSender;

pub fn start(_: UnboundedSender<super::Pad>) {}
