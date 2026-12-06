use gpui::{
    Entity, FocusHandle, KeyDownEvent, Render, SharedString, Window, div, prelude::*, relative,
};

use crate::state::AppState;

pub struct Number {
    id: SharedString,
    app_state: Entity<AppState>,
    get: fn(&AppState) -> u32,
    set: fn(&mut AppState, u32),
    max_val: u32,
    min_val: u32,
    focus_handle: FocusHandle,
}

impl Number {
    pub fn new(
        id: impl Into<SharedString>,
        app_state: Entity<AppState>,
        get: fn(&AppState) -> u32,
        set: fn(&mut AppState, u32),
        max_val: u32,
        min_val: u32,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            id: id.into(),
            app_state,
            get,
            set,
            max_val,
            min_val,
            focus_handle: cx.focus_handle(),
        }
    }

    fn apply_digit_key_down(current: u32, key: &str) -> u32 {
        if key == "backspace" {
            current / 10
        } else if key.parse::<u32>().is_ok() {
            current.saturating_mul(10) + key.parse::<u32>().unwrap()
        } else {
            current
        }
    }
}

impl Render for Number {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let theme = state.theme.clone();
        let item_state = (self.get)(state);
        let focus = self.focus_handle.clone();

        div()
            .id(self.id.clone())
            .track_focus(&focus)
            .cursor_text()
            .on_click(move |_event, window, cx| {
                window.focus(&focus, cx);
            })
            .border_4()
            .focus(|style| style.border_color(theme.primary))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                let (get, set) = (this.get, this.set);
                this.app_state.update(cx, |state, cx| {
                    let new = Number::apply_digit_key_down(get(state), &event.keystroke.key)
                        .clamp(this.min_val, this.max_val);
                    set(state, new);
                    cx.notify();
                })
            }))
            .min_w(relative(0.1))
            .bg(theme.text_muted)
            .text_right()
            .child(div().overflow_hidden().pr_2().child(item_state.to_string()))
    }
}
