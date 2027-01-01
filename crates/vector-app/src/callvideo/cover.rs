//! The call's pictures as the phone's lock screen shows them: pixels alone, handed to the
//! shell's own views, so nothing else of the app is drawn there.

use std::sync::Arc;

use gpui::RenderImage;

use super::{Pic, Pictures};
use crate::android::incoming_call::picture;

#[derive(Default)]
pub struct CoverPictures {
    watched: bool,
    /// What the shell shows now: theirs, then ours.
    sent: [Option<Arc<RenderImage>>; 2],
}

impl CoverPictures {
    pub fn watch(&mut self, on: bool) {
        self.watched = on;
        self.sent = [None, None];
    }

    /// Their screen over their camera, and our camera; only what changed.
    pub fn show(&mut self, p: &Pictures) {
        if !self.watched {
            return;
        }
        let now: [Option<&Pic>; 2] = [p.peer[1].as_ref().or(p.peer[0].as_ref()), p.mine[0].as_ref()];
        for (which, pic) in now.into_iter().enumerate() {
            if self.sent[which].as_ref().map(|i| i.id) == pic.map(|p| p.image.id) {
                continue;
            }
            let bytes = pic.and_then(|p| Some((p.image.as_bytes(0)?, p.w, p.h)));
            picture(which as i32, bytes.as_ref().map(|(b, w, h)| (&b[..], *w, *h)));
            self.sent[which] = pic.map(|p| p.image.clone());
        }
    }
}
