//! Linux: a StatusNotifierItem over D-Bus (KDE, GNOME's AppIndicator extension, Cinnamon, Xfce,
//! waybar…), else on X11 an XEmbed icon in a legacy system tray.

mod sni;
mod xembed;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use futures::channel::mpsc::UnboundedSender;

use super::icon::{self, Ink};
use super::{Backend, Event, Look};

/// Sizes offered to the host, which scales the nearest to its panel.
const SIZES: [u32; 6] = [16, 22, 24, 32, 48, 64];

/// A look the tray's threads can carry: the menu's words and the icon at each size.
#[derive(Clone)]
pub(crate) struct Sendable {
    pub title: String,
    pub tooltip: String,
    pub open: String,
    pub quit: String,
    pub unread_line: String,
    /// (size, ARGB32 big-endian) for StatusNotifierItem.
    pub pixmaps: Vec<(i32, i32, Vec<u8>)>,
    /// (size, straight RGBA) for XEmbed, which draws it itself.
    pub rgba: Vec<(u32, Vec<u8>)>,
}

impl Sendable {
    fn of(look: &Look) -> Sendable {
        let ink = Ink::of(look.style, false);
        let pictures: Vec<_> = SIZES.iter().map(|&s| icon::picture(ink, look.unread > 0, s)).collect();
        Sendable {
            title: look.title.clone(),
            tooltip: look.unread_line.clone(),
            open: look.open.clone(),
            quit: look.quit.clone(),
            unread_line: look.unread_line.clone(),
            pixmaps: pictures.iter().map(|p| (p.size as i32, p.size as i32, p.argb_be())).collect(),
            rgba: pictures.iter().map(|p| (p.size, p.rgba.clone())).collect(),
        }
    }
}

pub(crate) enum Command {
    Update(Box<Sendable>),
    Stop,
}

struct Tray {
    commands: std::sync::mpsc::Sender<Command>,
    shown: Arc<AtomicBool>,
}

pub(super) fn create(events: UnboundedSender<Event>) -> Option<Box<dyn Backend>> {
    let (tx, rx) = std::sync::mpsc::channel();
    let shown = Arc::new(AtomicBool::new(false));
    let flag = shown.clone();
    // spawn-detached: the tray's D-Bus/X11 owner, no account state; ends on Stop.
    std::thread::Builder::new()
        .name("tray".into())
        .spawn(move || {
            let rx = match sni::run(rx, events.clone(), flag.clone()) {
                Ok(()) => return,
                Err(rx) => rx,
            };
            if std::env::var_os("DISPLAY").is_some() {
                xembed::run(rx, events, flag);
            }
        })
        .ok()?;
    Some(Box::new(Tray { commands: tx, shown }))
}

impl Backend for Tray {
    fn update(&mut self, look: &Look) {
        let _ = self.commands.send(Command::Update(Box::new(Sendable::of(look))));
    }

    fn shown(&self) -> bool {
        self.shown.load(Ordering::Acquire)
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        let _ = self.commands.send(Command::Stop);
    }
}
