//! Settings' live composer: the chat's own `composer`, on a field of its own that no chat
//! hears. Nothing typed here is sent, drafted, announced as typing or uploaded.

use super::*;

pub(super) struct ComposerDemo {
    app: gpui::WeakEntity<VectorApp>,
    input: Entity<TextInput>,
    /// Whether Send shows in place of the mic, and when that last flipped.
    send: (bool, Option<web_time::Instant>),
    rec: crate::recorder::Recorder,
}

impl Render for ComposerDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (input, send) = (self.input.clone(), self.send);
        let el = self.app.update(cx, |app, cx| {
            let autocorrect = app.settings.as_ref().and_then(|s| s.on.get("autocorrect").copied()).unwrap_or(true);
            let colours = app.text_effects().then_some(false);
            input.update(cx, |i, cx| {
                i.set_autocorrect(autocorrect);
                i.set_max_height(crate::scale::chat_px(126.));
                // Only on a text size change: `set_look` redraws, and this is a redraw.
                let look = crate::scale::composer_look();
                if i.look().size != look.size {
                    i.set_look(look, cx);
                }
                if i.set_colors(colours) {
                    cx.notify();
                }
            });
            composer(
                input,
                &Mode::Normal,
                None,
                None,
                None,
                None,
                None,
                Default::default(),
                send,
                Default::default(),
                &self.rec,
                Rc::new(|_, _, _| {}),
                (None, None),
                None,
                None,
                None,
                true,
                cx,
            )
            .into_any_element()
        });
        el.unwrap_or_else(|_| div().into_any_element())
    }
}

impl VectorApp {
    pub(super) fn composer_demo(&mut self, window: &mut Window, cx: &mut Context<Self>) -> gpui::AnyView {
        let app = cx.entity().downgrade();
        let store = self.store.clone();
        let demo = cx.new(|cx| {
            let input = cx.new(|cx| composer_input(&store, cx).menu_on_top());
            cx.subscribe(&input, |demo: &mut ComposerDemo, input, _: &crate::composer::InputChanged, cx| {
                let send = !input.read(cx).text().trim().is_empty();
                if send != demo.send.0 {
                    demo.send = (send, Some(web_time::Instant::now()));
                }
                cx.notify();
            })
            .detach();
            cx.subscribe_in(&input, window, |_, _, _: &CancelInput, window, cx| window.move_focus(None, cx)).detach();
            ComposerDemo { app, input, send: (false, None), rec: Default::default() }
        });
        demo.into()
    }
}
