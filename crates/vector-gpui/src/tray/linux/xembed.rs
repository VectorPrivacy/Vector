//! The freedesktop System Tray protocol: an XEmbed icon window docked into a legacy X11 tray.
//! A left click brings Vector up; a right click too, as these trays have no menu of their own.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

use futures::channel::mpsc::UnboundedSender;
use x11rb::connection::Connection;
use x11rb::protocol::Event as XEvent;
use x11rb::protocol::xproto::{self, ConnectionExt as _};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

use super::{Command, Sendable};
use crate::tray::Event;

const REQUEST_DOCK: u32 = 0;

struct Atoms {
    selection: u32,
    opcode: u32,
    visual: u32,
    manager: u32,
    xembed_info: u32,
}

struct Shared {
    conn: RustConnection,
    root: u32,
    window: u32,
    depth: u8,
    atoms: Atoms,
    size: Mutex<(u16, u16)>,
    look: Mutex<Option<Sendable>>,
}

fn atom(conn: &RustConnection, name: &str) -> Option<u32> {
    Some(conn.intern_atom(false, name.as_bytes()).ok()?.reply().ok()?.atom)
}

/// The tray's preferred visual, if it offers a 32-bit one for translucent icons.
fn argb_visual(conn: &RustConnection, screen: &xproto::Screen, owner: u32, atoms: &Atoms) -> Option<u32> {
    let reply = conn.get_property(false, owner, atoms.visual, xproto::AtomEnum::VISUALID, 0, 1).ok()?.reply().ok()?;
    let id = reply.value32()?.next()?;
    let depth32 = screen.allowed_depths.iter().find(|d| d.depth == 32)?;
    depth32.visuals.iter().any(|v| v.visual_id == id).then_some(id)
}

fn owner(conn: &RustConnection, atoms: &Atoms) -> u32 {
    conn.get_selection_owner(atoms.selection).ok().and_then(|c| c.reply().ok()).map_or(0, |r| r.owner)
}

fn dock(shared: &Shared) -> bool {
    let owner = owner(&shared.conn, &shared.atoms);
    if owner == 0 {
        return false;
    }
    let event = xproto::ClientMessageEvent::new(32, owner, shared.atoms.opcode, [x11rb::CURRENT_TIME, REQUEST_DOCK, shared.window, 0, 0]);
    let sent = shared.conn.send_event(false, owner, xproto::EventMask::NO_EVENT, event).is_ok();
    let _ = shared.conn.flush();
    sent
}

/// Paints the nearest-size picture centred in the window: blended for a 32-bit visual, through a
/// 1-bit mask onto the tray's own background otherwise.
fn draw(shared: &Shared) {
    let (w, h) = *shared.size.lock().unwrap_or_else(|e| e.into_inner());
    let look = shared.look.lock().unwrap_or_else(|e| e.into_inner());
    let Some(look) = look.as_ref() else { return };
    let fit = w.min(h).max(1) as u32;
    let Some((size, rgba)) = look.rgba.iter().filter(|(s, _)| *s <= fit).max_by_key(|(s, _)| *s).or_else(|| look.rgba.first()) else { return };
    let (size, x0, y0) = (*size, (w as i32 - *size as i32) / 2, (h as i32 - *size as i32) / 2);
    let conn = &shared.conn;
    let _ = conn.clear_area(false, shared.window, 0, 0, 0, 0);
    let Ok(gc) = conn.generate_id() else { return };
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for p in rgba.chunks_exact(4) {
        let a = p[3] as u32;
        if shared.depth == 32 {
            let pm = |c: u8| ((c as u32 * a + 127) / 255) as u8;
            data.extend_from_slice(&[pm(p[2]), pm(p[1]), pm(p[0]), p[3]]);
        } else {
            data.extend_from_slice(&[p[2], p[1], p[0], 0]);
        }
    }
    let mut mask = None;
    if shared.depth != 32 {
        // One bit per pixel, rows padded to 32 bits, least significant bit first.
        let stride = size.div_ceil(32) as usize * 4;
        let mut bits = vec![0u8; stride * size as usize];
        for (i, p) in rgba.chunks_exact(4).enumerate() {
            if p[3] >= 128 {
                let (x, y) = (i % size as usize, i / size as usize);
                bits[y * stride + x / 8] |= 1 << (x % 8);
            }
        }
        if let (Ok(pixmap), Ok(mgc)) = (conn.generate_id(), conn.generate_id()) {
            let _ = conn.create_pixmap(1, pixmap, shared.window, size as u16, size as u16);
            let _ = conn.create_gc(mgc, pixmap, &xproto::CreateGCAux::new());
            let _ = conn.put_image(xproto::ImageFormat::XY_PIXMAP, pixmap, mgc, size as u16, size as u16, 0, 0, 0, 1, &bits);
            let _ = conn.free_gc(mgc);
            mask = Some(pixmap);
        }
    }
    let aux = match mask {
        Some(m) => xproto::CreateGCAux::new().clip_mask(m).clip_x_origin(x0).clip_y_origin(y0),
        None => xproto::CreateGCAux::new(),
    };
    let _ = conn.create_gc(gc, shared.window, &aux);
    let _ = conn.put_image(xproto::ImageFormat::Z_PIXMAP, shared.window, gc, size as u16, size as u16, x0 as i16, y0 as i16, 0, shared.depth, &data);
    let _ = conn.free_gc(gc);
    if let Some(m) = mask {
        let _ = conn.free_pixmap(m);
    }
    let _ = conn.flush();
}

pub(super) fn run(rx: Receiver<Command>, events: UnboundedSender<Event>, shown: Arc<AtomicBool>) {
    let Ok((conn, screen_num)) = x11rb::connect(None) else { return };
    let screen = conn.setup().roots[screen_num].clone();
    let Some(atoms) = (|| {
        Some(Atoms {
            selection: atom(&conn, &format!("_NET_SYSTEM_TRAY_S{screen_num}"))?,
            opcode: atom(&conn, "_NET_SYSTEM_TRAY_OPCODE")?,
            visual: atom(&conn, "_NET_SYSTEM_TRAY_VISUAL")?,
            manager: atom(&conn, "MANAGER")?,
            xembed_info: atom(&conn, "_XEMBED_INFO")?,
        })
    })() else {
        return;
    };
    let tray_owner = owner(&conn, &atoms);
    let visual = (tray_owner != 0).then(|| argb_visual(&conn, &screen, tray_owner, &atoms)).flatten();
    let Ok(window) = conn.generate_id() else { return };
    let mask = xproto::EventMask::EXPOSURE | xproto::EventMask::STRUCTURE_NOTIFY | xproto::EventMask::BUTTON_PRESS;
    let (depth, made) = match visual {
        Some(visual) => {
            let Ok(colormap) = conn.generate_id() else { return };
            let _ = conn.create_colormap(xproto::ColormapAlloc::NONE, colormap, screen.root, visual);
            let aux = xproto::CreateWindowAux::new().background_pixel(0).border_pixel(0).colormap(colormap).event_mask(mask);
            (32, conn.create_window(32, window, screen.root, 0, 0, 24, 24, 0, xproto::WindowClass::INPUT_OUTPUT, visual, &aux))
        }
        None => {
            let aux = xproto::CreateWindowAux::new().background_pixmap(xproto::BackPixmap::PARENT_RELATIVE).event_mask(mask);
            (screen.root_depth, conn.create_window(x11rb::COPY_DEPTH_FROM_PARENT, window, screen.root, 0, 0, 24, 24, 0, xproto::WindowClass::INPUT_OUTPUT, x11rb::COPY_FROM_PARENT, &aux))
        }
    };
    if made.map(drop).is_err() {
        return;
    }
    let _ = conn.change_property32(xproto::PropMode::REPLACE, window, atoms.xembed_info, atoms.xembed_info, &[0, 1]);
    let _ = conn.change_property8(xproto::PropMode::REPLACE, window, xproto::AtomEnum::WM_CLASS, xproto::AtomEnum::STRING, b"vector\0Vector\0"); // i18n-exempt: X11 WM_CLASS
    // Learns of a tray appearing later through MANAGER on the root.
    let _ = conn.change_window_attributes(screen.root, &xproto::ChangeWindowAttributesAux::new().event_mask(xproto::EventMask::STRUCTURE_NOTIFY));
    let shared = Arc::new(Shared { conn, root: screen.root, window, depth, atoms, size: Mutex::new((24, 24)), look: Mutex::new(None) });
    shown.store(dock(&shared), Ordering::Release);
    log::info!("tray: XEmbed icon (docked: {})", shown.load(Ordering::Acquire));

    {
        let shared = shared.clone();
        // spawn-detached: carries look changes to the icon window; ends on Stop.
        let _ = std::thread::Builder::new().name("tray-xembed-cmd".into()).spawn(move || {
            while let Ok(command) = rx.recv() {
                match command {
                    Command::Update(look) => {
                        *shared.look.lock().unwrap_or_else(|e| e.into_inner()) = Some(*look);
                        draw(&shared);
                    }
                    Command::Stop => break,
                }
            }
            let _ = shared.conn.destroy_window(shared.window);
            let _ = shared.conn.flush();
        });
    }

    loop {
        let Ok(event) = shared.conn.wait_for_event() else { break };
        match event {
            XEvent::Expose(e) if e.window == shared.window && e.count == 0 => draw(&shared),
            XEvent::ConfigureNotify(e) if e.window == shared.window => {
                *shared.size.lock().unwrap_or_else(|e| e.into_inner()) = (e.width, e.height);
                draw(&shared);
            }
            XEvent::ButtonPress(e) if e.event == shared.window && matches!(e.detail, 1 | 3) => {
                let _ = events.unbounded_send(Event::Activate);
            }
            XEvent::ClientMessage(e) if e.window == shared.root && e.type_ == shared.atoms.manager => {
                if e.data.as_data32()[1] == shared.atoms.selection {
                    shown.store(dock(&shared), Ordering::Release);
                }
            }
            XEvent::ReparentNotify(e) if e.window == shared.window && e.parent == shared.root => {
                // The tray went away and handed the icon back to the root.
                shown.store(false, Ordering::Release);
            }
            XEvent::DestroyNotify(e) if e.window == shared.window => break,
            _ => {}
        }
    }
    shown.store(false, Ordering::Release);
}
