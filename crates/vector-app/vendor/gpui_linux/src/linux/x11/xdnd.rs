//! The receiving side of one XDND drag. The source hands its file list over asynchronously,
//! so a drop can arrive first and has to wait for it.

use gpui::{Pixels, Point};
use std::path::PathBuf;
use http_client::Url;
use x11rb::protocol::xproto;

#[derive(Debug, Default)]
pub struct Xdnd {
    /// The source's window; 0 when no drag is over us.
    pub source: xproto::Window,
    pub target: xproto::Window,
    pub drag_type: xproto::Atom,
    pub position: Point<Pixels>,
    requested_at: Option<xproto::Timestamp>,
    has_files: bool,
    answered: bool,
    dropped: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DropStep {
    /// The files are here: deliver the drop and tell the source.
    Submit,
    /// Waiting for a selection already asked for.
    Wait,
    /// Ask for the selection now, then wait.
    Request,
    /// Nothing to take: tell the source the drop failed.
    Refuse,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DataStep {
    Ignore,
    Enter,
    EnterAndSubmit,
    /// The drop was waiting and there are no files in it.
    Refuse,
}

impl Xdnd {
    pub fn enter(source: xproto::Window, target: xproto::Window, drag_type: xproto::Atom) -> Self {
        Self {
            source,
            target,
            drag_type,
            ..Self::default()
        }
    }

    pub fn accepts(&self) -> bool {
        self.drag_type != 0 && (!self.answered || self.has_files)
    }

    /// Whether the window has been told about files, so motion and leaving matter to it.
    pub fn has_files(&self) -> bool {
        self.has_files
    }

    /// Returns true once, when the file list should be asked for.
    pub fn request(&mut self, time: xproto::Timestamp) -> bool {
        if self.drag_type == 0 || self.requested_at.is_some() {
            return false;
        }
        self.requested_at = Some(time);
        true
    }

    pub fn drop_step(&mut self, time: xproto::Timestamp) -> DropStep {
        if self.has_files {
            return DropStep::Submit;
        }
        if self.drag_type == 0 || self.answered {
            return DropStep::Refuse;
        }
        self.dropped = true;
        if self.request(time) {
            DropStep::Request
        } else {
            DropStep::Wait
        }
    }

    /// `time` is the reply's, which matches its request: a late reply to an earlier drag
    /// is not this one's.
    pub fn data_step(&mut self, time: xproto::Timestamp, file_count: usize) -> DataStep {
        if self.source == 0 || self.answered || self.requested_at != Some(time) {
            return DataStep::Ignore;
        }
        self.answered = true;
        self.has_files = file_count > 0;
        match (self.has_files, self.dropped) {
            (true, true) => DataStep::EnterAndSubmit,
            (true, false) => DataStep::Enter,
            (false, true) => DataStep::Refuse,
            (false, false) => DataStep::Ignore,
        }
    }
}

/// The local files in a `text/uri-list` (or a plain list of `file:` URIs).
pub fn file_paths(list: &[u8]) -> Vec<PathBuf> {
    String::from_utf8_lossy(list)
        .split(['\r', '\n', '\0'])
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| Url::parse(line).ok())
        .filter(|url| url.scheme() == "file")
        .filter_map(|url| url.to_file_path().ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drag() -> Xdnd {
        Xdnd::enter(1, 2, 3)
    }

    #[test]
    fn a_drop_after_the_files_submits_at_once() {
        let mut d = drag();
        assert!(d.request(10));
        assert!(!d.request(11));
        assert_eq!(d.data_step(10, 2), DataStep::Enter);
        assert_eq!(d.drop_step(20), DropStep::Submit);
    }

    #[test]
    fn a_drop_before_the_files_waits_for_them() {
        let mut d = drag();
        assert!(d.request(10));
        assert_eq!(d.drop_step(20), DropStep::Wait);
        assert_eq!(d.data_step(10, 1), DataStep::EnterAndSubmit);

        let mut d = drag();
        assert_eq!(d.drop_step(20), DropStep::Request);
        assert_eq!(d.data_step(20, 1), DataStep::EnterAndSubmit);
    }

    #[test]
    fn a_drag_without_files_is_refused() {
        let mut d = drag();
        d.request(10);
        assert_eq!(d.data_step(10, 0), DataStep::Ignore);
        assert!(!d.accepts());
        assert_eq!(d.drop_step(20), DropStep::Refuse);

        let mut d = Xdnd::enter(1, 2, 0);
        assert!(!d.request(10));
        assert_eq!(d.drop_step(20), DropStep::Refuse);
    }

    #[test]
    fn an_earlier_drags_reply_is_ignored() {
        let mut d = drag();
        d.request(50);
        assert_eq!(d.data_step(10, 1), DataStep::Ignore);
        assert_eq!(Xdnd::default().data_step(10, 1), DataStep::Ignore);
        assert_eq!(d.data_step(50, 1), DataStep::Enter);
    }

    #[test]
    fn reads_every_file_and_skips_the_rest() {
        let list = b"# from a file manager\r\nfile:///tmp/a%20b\r\nhttps://example.com/x\r\nfile:///tmp/%D1%84\r\n\0";
        assert_eq!(
            file_paths(list),
            vec![PathBuf::from("/tmp/a b"), PathBuf::from("/tmp/\u{444}")]
        );
        assert!(file_paths(b"just some dragged text").is_empty());
    }
}
