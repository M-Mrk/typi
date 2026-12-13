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
    focused_last_frame: bool,
    typed_in_focus: bool,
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
            focused_last_frame: false,
            typed_in_focus: false,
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let theme = state.theme.clone();
        let item_state = (self.get)(state);
        let focus_handle = self.focus_handle.clone();

        let is_focused = window.focused(cx).is_some_and(|f| f == focus_handle);
        if !self.focused_last_frame && is_focused {
            self.typed_in_focus = false;
        }
        let all_selected = is_focused && !self.typed_in_focus;

        self.focused_last_frame = is_focused;

        div()
            .id(self.id.clone())
            .track_focus(&focus_handle)
            .cursor_text()
            .on_click(cx.listener(|this, _event, window, cx| {
                let is_focused = window.focused(cx).is_some_and(|f| f == this.focus_handle);
                if is_focused {
                    this.typed_in_focus = false; // Doesn't work :(
                } else {
                    window.focus(&this.focus_handle, cx);
                }
                cx.notify();
            }))
            .border_4()
            .when(is_focused, |el| el.border_color(theme.primary))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                let (get, set) = (this.get, this.set);
                this.app_state.update(cx, |state, cx| {
                    let key = event.keystroke.key_char.clone().unwrap_or("*".to_string());
                    if !this.typed_in_focus {
                        if let Ok(v) = key.parse::<u32>() {
                            this.typed_in_focus = true;
                            set(state, v);
                        }
                    } else {
                        let new = Number::apply_digit_key_down(get(state), &key)
                            .clamp(this.min_val, this.max_val);

                        set(state, new);
                    }
                    cx.notify();
                })
            }))
            .min_w(relative(0.1))
            .bg(theme.text_muted)
            .text_right()
            .child(
                div().flex().justify_end().overflow_hidden().pr_2().child(
                    div()
                        .flex_none()
                        .when(all_selected, |el| el.bg(theme.cursor_highlight))
                        .child(item_state.to_string()),
                ),
            )
    }
}
