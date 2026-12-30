//! A row of digit boxes as a phone's keyboard sees it: a field holding the digits so far.
//! Without one, a tap raises no keyboard and anything typed is dropped.

use gpui::{Bounds, Context, Entity, FocusHandle, InputHandler, IntoElement, MouseButton, Pixels, Point, Stateful, TextInputConfiguration, UTF16Selection, Window, canvas, prelude::*};
use std::ops::Range;

/// Where a view keeps the digits, and how a keyboard changes them.
pub(crate) struct Digits<V> {
    /// The digits so far, all ASCII.
    pub read: fn(&V) -> &str,
    /// Drops this many digits from the end, then appends those typed.
    pub edit: fn(&mut V, usize, &str, &mut Window, &mut Context<V>),
}

/// Makes the box `focus` tracks take a phone's keyboard. A tap always asks for it again, so a
/// keyboard that was dismissed or never came is one tap away.
pub(crate) fn field<V: 'static>(row: Stateful<gpui::Div>, focus: FocusHandle, view: Entity<V>, digits: Digits<V>) -> Stateful<gpui::Div> {
    let row = row.on_mouse_down(MouseButton::Left, |_, _, _| crate::composer::pressed_text_field());
    let typed = focus.clone();
    let row = row.child(
        canvas(|_, _, _| (), move |_, _, window, cx| crate::keyboard::field(&typed, window, cx, || crate::keyboard::Field::Digits)).absolute().size_0(),
    );
    if !crate::touchsel::touch() {
        return row;
    }
    let tapped = focus.clone();
    row.on_mouse_down(MouseButton::Left, move |_, window, cx| {
        window.focus(&tapped, cx);
        crate::keyboard::raise(window, cx);
    })
    .child(
        canvas(|_, _, _| (), move |_, _, window, cx| window.handle_input(&focus, Field { view, digits }, cx))
            .absolute()
            .size_0(),
    )
}

/// A digit taken as a key press mustn't also be typed into the field.
pub(crate) fn taken(cx: &mut gpui::App) {
    if crate::touchsel::touch() {
        cx.stop_propagation();
    }
}

struct Field<V> {
    view: Entity<V>,
    digits: Digits<V>,
}

impl<V: 'static> Field<V> {
    /// The keyboard's replacement of `range`: digits are only ever edited at the end.
    fn replace(&mut self, range: Option<Range<usize>>, text: &str, window: &mut Window, cx: &mut gpui::App) {
        let Digits { read, edit } = self.digits;
        self.view.update(cx, |v, cx| {
            let len = read(v).len();
            let delete = range.map_or(0, |r| len - r.start.min(len));
            edit(v, delete, text, window, cx);
        });
    }
}

impl<V: 'static> InputHandler for Field<V> {
    fn selected_text_range(&mut self, _: bool, _: &mut Window, cx: &mut gpui::App) -> Option<UTF16Selection> {
        let end = (self.digits.read)(self.view.read(cx)).len();
        Some(UTF16Selection { range: end..end, reversed: false })
    }

    fn marked_text_range(&mut self, _: &mut Window, _: &mut gpui::App) -> Option<Range<usize>> {
        None
    }

    fn text_for_range(&mut self, range: Range<usize>, adjusted: &mut Option<Range<usize>>, _: &mut Window, cx: &mut gpui::App) -> Option<String> {
        let digits = (self.digits.read)(self.view.read(cx));
        let end = range.end.min(digits.len());
        let range = range.start.min(end)..end;
        *adjusted = Some(range.clone());
        Some(digits[range].to_string())
    }

    fn replace_text_in_range(&mut self, range: Option<Range<usize>>, text: &str, window: &mut Window, cx: &mut gpui::App) {
        self.replace(range, text, window, cx);
    }

    fn replace_and_mark_text_in_range(&mut self, range: Option<Range<usize>>, text: &str, _: Option<Range<usize>>, window: &mut Window, cx: &mut gpui::App) {
        self.replace(range, text, window, cx);
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut gpui::App) {}

    fn bounds_for_range(&mut self, _: Range<usize>, _: &mut Window, _: &mut gpui::App) -> Option<Bounds<Pixels>> {
        None
    }

    fn character_index_for_point(&mut self, _: Point<Pixels>, _: &mut Window, _: &mut gpui::App) -> Option<usize> {
        None
    }

    fn text_input_configuration(&mut self, _: &mut Window, _: &mut gpui::App) -> TextInputConfiguration {
        TextInputConfiguration { number_pad: true, ..Default::default() }
    }
}

impl<V> Clone for Digits<V> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<V> Copy for Digits<V> {}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Focusable, KeyDownEvent, Modifiers, Render, TestAppContext, div, point, px};

    struct Boxes {
        pin: String,
        focus: FocusHandle,
    }

    impl Boxes {
        fn edit(&mut self, delete: usize, typed: &str, _: &mut Window, cx: &mut Context<Self>) {
            self.pin.truncate(self.pin.len().saturating_sub(delete));
            self.pin.push_str(typed);
            cx.notify();
        }

        fn key(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
            if e.keystroke.key == "backspace" {
                self.edit(1, "", window, cx);
            } else if let Some(d) = crate::scan::key_digit(e.keystroke.key_char.as_deref()) {
                self.edit(0, d.encode_utf8(&mut [0; 4]), window, cx);
            } else {
                return;
            }
            taken(cx);
        }
    }

    impl Focusable for Boxes {
        fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
            self.focus.clone()
        }
    }

    impl Render for Boxes {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let row = div().id("boxes").track_focus(&self.focus).on_key_down(cx.listener(Self::key)).w(px(240.)).h(px(40.));
            field(row, self.focus.clone(), cx.entity(), Digits { read: |v: &Self| &v.pin, edit: Self::edit })
        }
    }

    #[gpui::test]
    fn a_tap_raises_a_number_pad_and_what_it_types_lands_once(cx: &mut TestAppContext) {
        crate::touchsel::force_touch();
        let (view, cx) = cx.add_window_view(|_, cx| Boxes { pin: String::new(), focus: cx.focus_handle() });
        cx.simulate_click(point(px(20.), px(20.)), Modifiers::default());
        cx.run_until_parked();
        let (asked, told) = cx.virtual_keyboard_state();
        assert_eq!(asked, 1);
        assert!(told.is_some_and(|c| c.number_pad));
        cx.simulate_input("12");
        assert_eq!(view.read_with(cx, |v, _| v.pin.clone()), "12");
        cx.simulate_keystrokes("backspace");
        assert_eq!(view.read_with(cx, |v, _| v.pin.clone()), "1");
        // A keyboard that was put away comes back with a tap.
        cx.simulate_click(point(px(20.), px(20.)), Modifiers::default());
        assert_eq!(cx.virtual_keyboard_state().0, 2);
    }
}
