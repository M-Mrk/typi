#![allow(dead_code)] // WARNING: Remove once Toggle gets used in settings
use gpui::{Entity, Render, SharedString, Window, div, prelude::*, relative};

use crate::state::AppState;

pub struct Toggle {
    id: SharedString,
    app_state: Entity<AppState>,
    get: fn(&AppState) -> bool,
    set: fn(&mut AppState, bool),
}
impl Toggle {
    pub fn new(
        id: impl Into<SharedString>,
        app_state: Entity<AppState>,
        get: fn(&AppState) -> bool,
        set: fn(&mut AppState, bool),
    ) -> Self {
        Self {
            id: id.into(),
            app_state,
            get,
            set,
        }
    }
}

impl Render for Toggle {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let theme = state.theme.clone();
        let item_state = (self.get)(state);

        div()
            .id(self.id.clone())
            .cursor_pointer()
            .on_click(cx.listener(|this, _event, _window, cx| {
                let (get, set) = (this.get, this.set);
                this.app_state.update(cx, |state, cx| {
                    set(state, !get(state));
                    cx.notify();
                })
            }))
            .w(relative(0.1))
            .bg(theme.text_muted)
            .p_1()
            .flex()
            .flex_row()
            .text_right()
            .border_1()
            .hover(|style| style.border_color(theme.primary))
            .child(
                div()
                    .self_flex_start()
                    .h_full()
                    .w(relative(0.5))
                    .when(!item_state, |this| this.bg(gpui::red())),
            )
            .child(
                div()
                    .self_flex_end()
                    .h_full()
                    .w(relative(0.5))
                    .when(item_state, |this| this.bg(gpui::green())),
            )
    }
}
