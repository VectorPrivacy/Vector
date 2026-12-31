//! What Hyprland says of a share over its own sockets, and its portal doesn't.

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

fn socket(name: &str) -> Option<UnixStream> {
    let dir = std::path::PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?).join("hypr").join(std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE")?);
    UnixStream::connect(dir.join(name)).ok()
}

fn ask(request: &str) -> Option<serde_json::Value> {
    let mut s = socket(".socket.sock")?;
    s.set_read_timeout(Some(Duration::from_secs(1))).ok()?;
    s.write_all(request.as_bytes()).ok()?;
    let mut reply = Vec::new();
    s.read_to_end(&mut reply).ok()?;
    serde_json::from_slice(&reply).ok()
}

/// Hyprland blurs and dims behind any window that isn't opaque, which over a game is the whole
/// game. Its window rules are written three ways by version and config; it refuses the ones it
/// doesn't know.
pub fn no_blur_behind(class: &str) {
    tell(&[
        format!("keyword windowrulev2 noblur,class:{class}"), // i18n-exempt: desktop protocol
        format!("keyword windowrulev2 nodim,class:{class}"), // i18n-exempt: desktop protocol
        format!("keyword windowrule match:class {class}, no_blur on, no_dim on"), // i18n-exempt: desktop protocol
        format!(r#"eval hl.window_rule({{ match = {{ class = "{class}" }}, no_blur = true, no_dim = true }})"#), // i18n-exempt: desktop protocol
    ]);
}

/// Leaves a window out of Hyprland's search for what to focus or point at. Over an
/// override-redirect window it keeps whatever had the focus, so a game under one never gets it back.
pub fn pass_over(class: &str, title: &str) {
    tell(&[
        format!("keyword windowrulev2 nofocus,class:{class},title:{title}"), // i18n-exempt: desktop protocol
        format!("keyword windowrule match:class {class}, match:title {title}, no_focus on"), // i18n-exempt: desktop protocol
        format!(r#"eval hl.window_rule({{ match = {{ class = "{class}", title = "{title}" }}, no_focus = true }})"#), // i18n-exempt: desktop protocol
    ]);
}

fn tell(rules: &[String]) {
    for rule in rules {
        if let Some(mut s) = socket(".socket.sock")
            && s.set_read_timeout(Some(Duration::from_secs(1))).is_ok()
            && s.write_all(rule.as_bytes()).is_ok()
        {
            let _ = s.read_to_end(&mut Vec::new());
        }
    }
}

/// Calls `then` after each config reload, which drops every rule and bind given over the socket.
pub fn on_reload(then: impl Fn() + Send + 'static) {
    let Some(events) = socket(".socket2.sock") else { return };
    let _ = std::thread::Builder::new().name("hypr-reload".into()).spawn(move || {
        for line in BufReader::new(events).lines().map_while(Result::ok) {
            if line.starts_with("configreloaded>>") {
                then();
            }
        }
    });
}

/// How big a point is on the monitor `output` where XWayland is left unscaled: X windows there are
/// in the screen's own pixels, and `GDK_SCALE` is one number for every monitor, if set at all.
pub fn unscaled_zoom(output: &str) -> Option<f32> {
    zoom_of(&ask("j/getoption xwayland:force_zero_scaling")?, &ask("j/monitors")?, output) // i18n-exempt: desktop protocol
}

fn zoom_of(unscaled: &serde_json::Value, monitors: &serde_json::Value, output: &str) -> Option<f32> {
    if unscaled["int"] != 1 && unscaled["bool"] != true {
        return None;
    }
    let m = monitors.as_array()?.iter().find(|m| m["name"] == output)?;
    m["scale"].as_f64().filter(|s| *s > 0.).map(|s| s.clamp(1., 4.) as f32)
}

/// The running Hyprland's major and minor version; none on another desktop.
pub fn version() -> Option<(u32, u32)> {
    read_version(ask("j/version")?["tag"].as_str()?)
}

fn read_version(tag: &str) -> Option<(u32, u32)> {
    let mut parts = tag.trim_start_matches('v').split(['.', '-']).map(|p| p.parse().ok());
    Some((parts.next()??, parts.next()??))
}

/// How long after its window closes a share gets to show that it was another window's.
const LAST_FRAMES: Duration = Duration::from_millis(300);
const SILENCE: Duration = Duration::from_millis(1000);

/// Follows the window of one share, to tell when it closes. Hyprland names a shared window by its
/// title alone, so one that shares its title with another is not followed.
pub struct Watch {
    events: UnixStream,
    unread: Vec<u8>,
    windows: Windows,
}

#[derive(Default)]
struct Windows {
    /// Every title each open window has had, by address.
    titles: Vec<(String, String)>,
    /// Titles shared before this share began: some other app's.
    others: Vec<String>,
    started: bool,
    ours: Option<String>,
    /// When ours closed, and the frames that had come once the last of it was through.
    closed: Option<(Instant, Option<u32>)>,
}

impl Watch {
    /// To be made before the desktop is asked what to share.
    pub fn new() -> Option<Watch> {
        let events = socket(".socket2.sock")?;
        events.set_nonblocking(true).ok()?;
        let clients = ask("j/clients")?;
        let title = |c: &serde_json::Value| Some((c["address"].as_str()?.trim_start_matches("0x").to_string(), c["title"].as_str()?.to_string()));
        let titles = clients.as_array()?.iter().filter_map(title).collect();
        Some(Watch { events, unread: Vec::new(), windows: Windows { titles, ..Windows::default() } })
    }

    /// The person has picked: the next window shared is theirs.
    pub fn begin(&mut self) {
        self.read();
        self.windows.started = true;
    }

    /// Whether the shared window has closed. `frames` counts those that have ever arrived.
    pub fn over(&mut self, frames: u32) -> bool {
        self.read();
        self.windows.over(frames, Instant::now())
    }

    fn read(&mut self) {
        let mut chunk = [0; 4096];
        while let Ok(n @ 1..) = self.events.read(&mut chunk) {
            self.unread.extend_from_slice(&chunk[..n]);
        }
        let Some(end) = self.unread.iter().rposition(|&b| b == b'\n') else { return };
        for line in String::from_utf8_lossy(&self.unread[..end]).lines() {
            self.windows.event(line, Instant::now());
        }
        self.unread.drain(..=end);
    }
}

impl Windows {
    fn event(&mut self, line: &str, now: Instant) {
        let Some((name, data)) = line.split_once(">>") else { return };
        match name {
            "openwindow" => {
                let mut parts = data.splitn(4, ',');
                if let (Some(address), Some(title)) = (parts.next(), parts.nth(2)) {
                    self.titles.push((address.into(), title.into()));
                }
            }
            "windowtitlev2" => {
                if let Some((address, title)) = data.split_once(',')
                    && !self.titles.iter().any(|(a, t)| a == address && t == title)
                {
                    self.titles.push((address.into(), title.into()));
                }
            }
            "screencastv2" => {
                let Some(title) = data.strip_prefix("1,window,") else { return };
                if !self.started {
                    self.others.push(title.into());
                } else if self.ours.is_none() && !self.others.iter().any(|o| o == title) {
                    let mut named = self.titles.iter().filter(|(_, t)| t == title).map(|(a, _)| a);
                    if let (Some(address), None) = (named.next(), named.next()) {
                        self.ours = Some(address.clone());
                    }
                }
            }
            "closewindow" => {
                if self.ours.as_deref() == Some(data) {
                    self.closed = Some((now, None));
                }
                self.titles.retain(|(a, _)| a != data);
            }
            _ => {}
        }
    }

    fn over(&mut self, frames: u32, now: Instant) -> bool {
        let Some((at, last)) = &mut self.closed else { return false };
        let since = now.duration_since(*at);
        match *last {
            None if since >= LAST_FRAMES => *last = Some(frames),
            // Still sending: the window that closed was never this share's.
            Some(last) if last != frames => (self.ours, self.closed, self.started) = (None, None, false),
            Some(_) => return since >= LAST_FRAMES + SILENCE,
            None => {}
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn windows() -> Windows {
        let titles = [("a1", "Notes"), ("b2", "Terminal"), ("c3", "Terminal")];
        Windows { titles: titles.map(|(a, t)| (a.into(), t.into())).into(), started: true, ..Windows::default() }
    }

    fn after(w: &mut Windows, lines: &[&str]) -> Instant {
        let now = Instant::now();
        lines.iter().for_each(|l| w.event(l, now));
        now
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn a_share_is_over_once_its_window_closed_and_nothing_more_came() {
        let mut w = windows();
        // Shared under a title it was given since.
        let t = after(&mut w, &["windowtitlev2>>a1,Notes, page 2", "screencastv2>>1,window,Notes, page 2", "closewindow>>b2", "closewindow>>a1"]);
        assert!(!w.over(9, t + ms(100)));
        assert!(!w.over(10, t + ms(350)), "the last frames are still arriving");
        assert!(!w.over(10, t + ms(900)));
        assert!(w.over(10, t + ms(1400)));
    }

    #[test]
    fn a_share_that_still_sends_goes_on() {
        let mut w = windows();
        let t = after(&mut w, &["screencastv2>>1,window,Notes", "closewindow>>a1"]);
        assert!(!w.over(10, t + ms(350)));
        assert!(!w.over(11, t + ms(700)));
        assert!(!w.over(11, t + ms(5000)));
    }

    #[test]
    fn only_a_window_known_to_be_ours_ends_it() {
        for lines in [
            // Two windows of one title, a screen, and nothing named at all.
            &["screencastv2>>1,window,Terminal", "closewindow>>b2", "closewindow>>c3"][..],
            &["screencastv2>>1,monitor,Notes", "closewindow>>a1"],
            &["screencast>>1,1", "closewindow>>a1"],
        ] {
            let mut w = windows();
            let t = after(&mut w, lines);
            assert!(!w.over(1, t + ms(400)) && !w.over(1, t + ms(9000)), "{lines:?}");
        }
        // Another app was sharing it already.
        let mut w = Windows { started: false, ..windows() };
        after(&mut w, &["screencastv2>>1,window,Notes"]);
        w.started = true;
        let t = after(&mut w, &["screencastv2>>1,window,Notes", "closewindow>>a1"]);
        assert!(!w.over(1, t + ms(400)) && !w.over(1, t + ms(9000)));
    }

    #[test]
    fn an_unscaled_x_window_takes_its_monitors_scale() {
        use serde_json::json;
        let monitors = json!([{"name": "eDP-1", "scale": 2.0}, {"name": "DP-1", "scale": 1.0}, {"name": "DP-2", "scale": 1.6}]);
        let on = json!({"option": "xwayland:force_zero_scaling", "int": 1});
        assert_eq!(zoom_of(&on, &monitors, "eDP-1"), Some(2.));
        assert_eq!(zoom_of(&on, &monitors, "DP-1"), Some(1.));
        assert_eq!(zoom_of(&json!({"bool": true}), &monitors, "DP-2"), Some(1.6));
        assert_eq!(zoom_of(&on, &monitors, "HDMI-A-1"), None);
        // Scaled by Hyprland itself: the window's own scale stands.
        assert_eq!(zoom_of(&json!({"int": 0}), &monitors, "eDP-1"), None);
    }

    #[test]
    fn a_version_reads_from_a_release_or_a_build_between() {
        assert_eq!(read_version("v0.57.2"), Some((0, 57)));
        assert_eq!(read_version("v0.41.2-12-gabc"), Some((0, 41)));
        assert_eq!(read_version(""), None);
    }
}
