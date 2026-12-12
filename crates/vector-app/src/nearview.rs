//! Long lists inside a scroll: rows of one fixed height, with only those near the view built and
//! spacers standing in for the rest. A list of hundreds built whole costs its layout and paint
//! every frame, scrolled out of sight or not.

use gpui::{AnyElement, Div, ParentElement, ScrollHandle, Styled, canvas, div, px};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;

thread_local! {
    /// Each list's top in its scroll's content, as last painted.
    static TOPS: RefCell<HashMap<&'static str, f32>> = RefCell::new(HashMap::new());
}

/// Built beyond each edge of the view, so a fast wheel never shows a gap before the next frame.
const REACH: f32 = 600.;

/// The rows of `n`, each `h` tall, within reach of the view.
fn span(key: &'static str, scroll: &ScrollHandle, n: usize, h: f32) -> Range<usize> {
    let top = TOPS.with(|t| t.borrow().get(key).copied()).unwrap_or(0.);
    let shown = -f32::from(scroll.offset().y) - top;
    let seen = f32::from(scroll.bounds().size.height).max(800.);
    let from = (((shown - REACH) / h).floor().max(0.) as usize).min(n);
    let to = (((shown + seen + REACH) / h).ceil().max(0.) as usize).clamp(from, n);
    from..to
}

/// `n` rows of height `h` in `scroll`, building only those near the view with `row`. `key` names
/// the list among those in view at once.
pub fn rows(key: &'static str, scroll: &ScrollHandle, n: usize, h: f32, mut row: impl FnMut(usize) -> AnyElement) -> Div {
    let span = span(key, scroll, n, h);
    let handle = scroll.clone();
    // Where the list sits is only known once it is laid out: if that moved, the rows chosen
    // were for the wrong place, so this frame is redrawn.
    let mark = canvas(
        move |b, window, _| {
            let y = f32::from(b.origin.y - handle.bounds().top() - handle.offset().y);
            let moved = TOPS.with(|t| t.borrow_mut().insert(key, y).is_none_or(|was| (was - y).abs() > 0.5));
            if moved {
                window.refresh();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_0();
    let (above, below) = (span.start as f32 * h, (n - span.end) as f32 * h);
    div()
        .relative()
        .flex()
        .flex_col()
        .child(mark)
        .child(div().h(px(above)).flex_shrink_0())
        .children(span.map(&mut row))
        .child(div().h(px(below)).flex_shrink_0())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_near_the_view_and_none_past_the_ends() {
        let scroll = ScrollHandle::new();
        // Unscrolled, at the top of its scroll: the first screen and the reach below it.
        assert_eq!(span("t1", &scroll, 500, 35.), 0..((800. + REACH) / 35.).ceil() as usize);
        assert_eq!(span("t2", &scroll, 10, 35.), 0..10);
        assert_eq!(span("t3", &scroll, 0, 35.), 0..0);
        // A list starting far below the view builds nothing.
        TOPS.with(|t| t.borrow_mut().insert("t4", 5000.));
        assert_eq!(span("t4", &scroll, 50, 35.), 0..0);
    }
}
