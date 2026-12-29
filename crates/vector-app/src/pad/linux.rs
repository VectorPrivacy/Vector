//! Controllers as evdev reports them, Steam Input's virtual one among them. The thread sleeps in
//! poll until a device reports or one is plugged in.

use std::fs::{File, OpenOptions};
use std::io::Read;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

use tokio::sync::mpsc::UnboundedSender;

use super::*;

const DIR: &str = "/dev/input"; // i18n-exempt: a path

const EV_SYN: u16 = 0;
const EV_KEY: u16 = 1;
const EV_ABS: u16 = 3;
const SYN_DROPPED: u16 = 3;

const ABS_X: u16 = 0x00;
const ABS_Y: u16 = 0x01;
const ABS_Z: u16 = 0x02;
const ABS_RX: u16 = 0x03;
const ABS_RY: u16 = 0x04;
const ABS_RZ: u16 = 0x05;
const ABS_HAT0X: u16 = 0x10;
const ABS_HAT0Y: u16 = 0x11;
/// The Steam Deck's own triggers, when Steam isn't holding the device.
const ABS_HAT2X: u16 = 0x14;
const ABS_HAT2Y: u16 = 0x15;

const BTN_SOUTH: u16 = 0x130;
/// Nintendo's Capture button.
const BTN_Z: u16 = 0x135;
/// The Share button of Xbox controllers.
const KEY_RECORD: u16 = 167;

const SONY: u16 = 0x054c;
const NINTENDO: u16 = 0x057e;
const VALVE: u16 = 0x28de;
/// The Steam Deck's own controls, which the kernel offers while Steam isn't running.
const DECK: u16 = 0x1205;

/// `_IOW('E', 0x90, int)`: this process alone receives the device's events.
const EVIOCGRAB: u32 = 0x4004_4590;

#[derive(Clone, Copy, Default)]
#[repr(C)]
struct AbsInfo {
    value: i32,
    minimum: i32,
    maximum: i32,
    fuzz: i32,
    flat: i32,
    resolution: i32,
}

/// `_IOR('E', nr, size)`.
fn ior(nr: u32, size: usize) -> libc::c_ulong {
    ((2u32 << 30) | ((size as u32) << 16) | ((b'E' as u32) << 8) | nr) as libc::c_ulong
}

fn ioctl<T>(file: &File, nr: u32, into: &mut T) -> bool {
    // SAFETY: the request's size is that of `into`.
    unsafe { libc::ioctl(file.as_raw_fd(), ior(nr, size_of::<T>()) as _, into as *mut T) >= 0 }
}

fn bit(bits: &[u8], n: u16) -> bool {
    bits.get(n as usize / 8).is_some_and(|b| b & (1 << (n % 8)) != 0)
}

/// One controller's axes and buttons as last reported.
#[derive(Default)]
struct State {
    kind: Kind,
    /// Whether the face button above A reports as north (Sony, Nintendo) and not as west.
    north_is_top: bool,
    /// Whether the right stick is on RX/RY; else on Z/RZ, as DirectInput-shaped pads have it.
    has_rx: bool,
    keys: u32,
    axes: [(i32, i32, i32); 0x16],
    digital: [bool; 2],
    share: bool,
}

impl State {
    fn set_key(&mut self, code: u16, on: bool) {
        let button = match code {
            BTN_SOUTH => A,
            0x131 => B,
            0x133 if self.north_is_top => Y,
            0x133 => X,
            0x134 if self.north_is_top => X,
            0x134 => Y,
            0x136 => LB,
            0x137 => RB,
            0x138 | 0x139 => {
                self.digital[usize::from(code - 0x138)] = on;
                return;
            }
            0x13a => VIEW,
            0x13b => START,
            0x13d => L3,
            0x13e => R3,
            KEY_RECORD => SHARE,
            BTN_Z if self.kind == Kind::Nintendo => SHARE,
            0x220 => UP,
            0x221 => DOWN,
            0x222 => LEFT,
            0x223 => RIGHT,
            _ => return,
        };
        if on {
            self.keys |= button;
        } else {
            self.keys &= !button;
        }
    }

    fn set_axis(&mut self, code: u16, value: i32) {
        if let Some(a) = self.axes.get_mut(code as usize) {
            a.0 = value;
        }
    }

    /// An axis as -1..1 about its middle; 0 where the device has none.
    fn centred(&self, code: u16) -> f32 {
        let (v, min, max) = self.axes[code as usize];
        if max <= min { 0. } else { (v - min) as f32 / (max - min) as f32 * 2. - 1. }
    }

    /// An axis as 0..1 from its resting end.
    fn pulled(&self, code: u16) -> f32 {
        let (v, min, max) = self.axes[code as usize];
        if max <= min { 0. } else { (v - min) as f32 / (max - min) as f32 }
    }

    fn pad(&self) -> Pad {
        let mut buttons = self.keys;
        for (code, low, high) in [(ABS_HAT0X, LEFT, RIGHT), (ABS_HAT0Y, UP, DOWN)] {
            // A D-pad's range is -1..1: the Deck has its left trackpad on these axes instead.
            match self.axes[code as usize] {
                (-1, _, 1) => buttons |= low,
                (1, _, 1) => buttons |= high,
                _ => {}
            }
        }
        let (rx, ry, lt, rt) = if self.has_rx {
            (ABS_RX, ABS_RY, self.pulled(ABS_Z).max(self.pulled(ABS_HAT2Y)), self.pulled(ABS_RZ).max(self.pulled(ABS_HAT2X)))
        } else {
            (ABS_Z, ABS_RZ, 0., 0.)
        };
        let digital = |i: usize| if self.digital[i] { 1. } else { 0. };
        Pad {
            buttons,
            left: stick(self.centred(ABS_X), self.centred(ABS_Y)),
            right: stick(self.centred(rx), self.centred(ry)),
            lt: trigger(lt.max(digital(0))),
            rt: trigger(rt.max(digital(1))),
            kind: self.kind,
            share: self.share,
        }
    }
}

struct Device {
    path: PathBuf,
    file: File,
    state: State,
}

/// Whether this computer is a Steam Deck. Steam says so only to what it launches itself.
fn on_deck() -> bool {
    static DECK: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        std::env::var_os("SteamDeck").is_some() // i18n-exempt: environment names
            || std::fs::read_to_string("/sys/class/dmi/id/product_name").is_ok_and(|n| matches!(n.trim(), "Jupiter" | "Galileo")) // i18n-exempt: Valve's names for the LCD and OLED Deck
    });
    *DECK
}

/// Whose names a device's buttons go by. Steam's own virtual pad looks like an Xbox one.
fn kind_of(vendor: u16, product: u16, on_deck: bool) -> Kind {
    match vendor {
        SONY => Kind::PlayStation,
        NINTENDO => Kind::Nintendo,
        VALVE if on_deck || product == DECK => Kind::Deck,
        _ => Kind::Xbox,
    }
}

/// The device at `path` if it is a controller: it has a stick and an A button.
fn open(path: PathBuf) -> Option<Device> {
    let file = OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(&path).ok()?;
    let mut keys = [0u8; 96];
    let mut abs = [0u8; 8];
    if !ioctl(&file, 0x20 + u32::from(EV_KEY), &mut keys) || !ioctl(&file, 0x20 + u32::from(EV_ABS), &mut abs) {
        return None;
    }
    if !bit(&keys, BTN_SOUTH) || !bit(&abs, ABS_X) {
        return None;
    }
    let mut id = [0u16; 4];
    ioctl(&file, 0x02, &mut id);
    let kind = kind_of(id[1], id[2], on_deck());
    let share = bit(&keys, KEY_RECORD) || (kind == Kind::Nintendo && bit(&keys, BTN_Z));
    let mut state = State { kind, share, north_is_top: matches!(id[1], SONY | NINTENDO), has_rx: bit(&abs, ABS_RX), ..State::default() };
    for code in 0..state.axes.len() as u16 {
        let mut info = AbsInfo::default();
        if bit(&abs, code) && ioctl(&file, 0x40 + u32::from(code), &mut info) {
            state.axes[code as usize] = (info.value, info.minimum, info.maximum);
        }
    }
    Some(Device { path, file, state })
}

fn scan(devices: &mut Vec<Device>) {
    let Ok(entries) = std::fs::read_dir(DIR) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let event = entry.file_name().as_bytes().starts_with(b"event");
        if event && !devices.iter().any(|d| d.path == path) {
            devices.extend(open(path));
        }
    }
}

/// Takes in whatever `device` has to say; false once it is gone.
fn drain(device: &mut Device) -> bool {
    const EVENT: usize = size_of::<libc::input_event>();
    let mut buf = [0u8; EVENT * 64];
    loop {
        match device.file.read(&mut buf) {
            Ok(0) => return false,
            Ok(n) => {
                for raw in buf[..n].chunks_exact(EVENT) {
                    // SAFETY: the kernel writes whole events, and any bit pattern is one.
                    let e = unsafe { std::ptr::read_unaligned(raw.as_ptr().cast::<libc::input_event>()) };
                    match e.type_ {
                        EV_KEY => device.state.set_key(e.code, e.value != 0),
                        EV_ABS => device.state.set_axis(e.code, e.value),
                        // Events were lost: let go of everything rather than hold what was released.
                        EV_SYN if e.code == SYN_DROPPED => device.state.keys = 0,
                        _ => {}
                    }
                }
            }
            Err(e) => return e.kind() == std::io::ErrorKind::WouldBlock,
        }
    }
}

static GRAB: AtomicBool = AtomicBool::new(false);
static WAKE: AtomicI32 = AtomicI32::new(-1);

/// Keeps the controllers' events from other programs (a game under the open overlay) while `on`.
/// Takes hold only once everything is let go, so no game is left with a button held down.
pub fn grab(on: bool) {
    if GRAB.swap(on, Ordering::Relaxed) != on {
        let one = 1u64;
        // SAFETY: eight bytes to an eventfd, or a no-op on -1.
        unsafe { libc::write(WAKE.load(Ordering::Relaxed), (&one as *const u64).cast(), 8) };
    }
}

fn set_grab(file: &File, on: bool) {
    // SAFETY: the request takes its argument by value.
    unsafe { libc::ioctl(file.as_raw_fd(), EVIOCGRAB as _, libc::c_int::from(on)) };
}

pub fn share(_: bool) {}

pub fn start(tx: UnboundedSender<Pad>) {
    // SAFETY: plain calls on a descriptor this thread owns for the process's life.
    let watch = unsafe {
        let fd = libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC);
        // udev grants access after the node appears, so a change of attributes counts too.
        if fd >= 0 {
            libc::inotify_add_watch(fd, c"/dev/input".as_ptr(), libc::IN_CREATE | libc::IN_ATTRIB);
        }
        fd
    };
    // SAFETY: a new descriptor, kept for the process's life.
    let wake = unsafe { libc::eventfd(0, libc::EFD_NONBLOCK | libc::EFD_CLOEXEC) };
    WAKE.store(wake, Ordering::Relaxed);
    std::thread::Builder::new()
        .name("gamepads".into())
        .spawn(move || run(watch, wake, tx))
        .ok();
}

fn run(watch: i32, wake: i32, tx: UnboundedSender<Pad>) {
    let mut devices: Vec<Device> = Vec::new();
    let mut last = Pad::default();
    let mut grabbed = false;
    scan(&mut devices);
    loop {
        let mut pad = Pad::default();
        for d in &devices {
            pad.merge(&d.state.pad());
        }
        if pad != last {
            last = pad;
            if tx.send(pad).is_err() {
                return;
            }
        }
        if GRAB.load(Ordering::Relaxed) != grabbed && !pad.active() {
            grabbed = !grabbed;
            for d in &devices {
                set_grab(&d.file, grabbed);
            }
        }
        let mut fds: Vec<libc::pollfd> = [watch, wake]
            .into_iter()
            .chain(devices.iter().map(|d| d.file.as_raw_fd()))
            .map(|fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 })
            .collect();
        // SAFETY: `fds` is a live array of its own length.
        if unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as _, -1) } < 0 {
            if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            return;
        }
        let mut ready = fds[2..].iter().map(|f| f.revents != 0);
        devices.retain_mut(|d| !ready.next().unwrap_or(false) || drain(d));
        let mut buf = [0u8; 4096];
        if fds[1].revents != 0 {
            // SAFETY: reads into a buffer of the length given.
            unsafe { libc::read(wake, buf.as_mut_ptr().cast(), buf.len()) };
        }
        if fds[0].revents != 0 {
            // SAFETY: as above.
            while unsafe { libc::read(watch, buf.as_mut_ptr().cast(), buf.len()) } > 0 {}
            let known = devices.len();
            scan(&mut devices);
            if grabbed {
                devices[known..].iter().for_each(|d| set_grab(&d.file, true));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn xbox() -> State {
        let mut s = State { has_rx: true, kind: Kind::Xbox, ..State::default() };
        for code in [ABS_X, ABS_Y, ABS_RX, ABS_RY] {
            s.axes[code as usize] = (0, -32768, 32767);
        }
        for code in [ABS_Z, ABS_RZ] {
            s.axes[code as usize] = (0, 0, 255);
        }
        for code in [ABS_HAT0X, ABS_HAT0Y] {
            s.axes[code as usize] = (0, -1, 1);
        }
        s
    }

    #[test]
    fn a_deck_without_steam_reads_as_itself() {
        let mut s = xbox();
        s.kind = Kind::Deck;
        for code in [ABS_HAT0X, ABS_HAT0Y] {
            s.axes[code as usize] = (0, -32767, 32767);
        }
        for code in [ABS_HAT2X, ABS_HAT2Y] {
            s.axes[code as usize] = (0, 0, 32767);
        }
        s.set_axis(ABS_HAT0X, -20000);
        s.set_axis(ABS_HAT0Y, 1);
        assert!(!s.pad().active(), "a thumb on the trackpad is no D-pad");
        s.set_key(0x220, true);
        s.set_axis(ABS_HAT2Y, 32767);
        let p = s.pad();
        assert_eq!((p.buttons, p.lt, p.rt), (UP, 1., 0.));
    }

    #[test]
    fn a_deck_is_known_with_and_without_steam() {
        assert_eq!(kind_of(VALVE, 0x11ff, true), Kind::Deck);
        assert_eq!(kind_of(VALVE, DECK, false), Kind::Deck);
        assert_eq!(kind_of(VALVE, 0x11ff, false), Kind::Xbox);
        assert_eq!(kind_of(SONY, 0x0ce6, true), Kind::PlayStation);
        assert_eq!(kind_of(0x045e, 0x0b12, true), Kind::Xbox);
    }

    #[test]
    fn an_xbox_shaped_pad_reads_as_itself() {
        let mut s = xbox();
        assert!(!s.pad().active());
        s.set_key(0x133, true);
        s.set_axis(ABS_HAT0Y, 1);
        s.set_axis(ABS_RY, 32767);
        s.set_axis(ABS_RZ, 255);
        let p = s.pad();
        assert_eq!((p.buttons, p.right, p.rt, p.lt), (X | DOWN, [0., 1.], 1., 0.));
    }

    #[test]
    fn a_sony_pad_has_its_top_button_as_north() {
        let mut s = State { north_is_top: true, ..xbox() };
        s.set_key(0x133, true);
        assert_eq!(s.pad().buttons, Y);
    }

    #[test]
    fn the_share_button_is_read_where_there_is_one() {
        let mut s = State { share: true, ..xbox() };
        s.set_key(KEY_RECORD, true);
        assert!(s.pad().share && s.pad().buttons == SHARE);
        s.set_key(BTN_Z, true);
        s.set_key(KEY_RECORD, false);
        assert_eq!(s.pad().buttons, 0);
        s.kind = Kind::Nintendo;
        s.set_key(BTN_Z, true);
        assert_eq!(s.pad().buttons, SHARE);
    }
}
