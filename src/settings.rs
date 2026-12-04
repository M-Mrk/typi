use gpui::{App, ClickEvent, Entity, Render, SharedString, Window, div, prelude::*, relative};

use crate::state::{AppState, Theme};

fn settings_toggle(
    theme: Theme,
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    state: bool,
    call_back: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .w_full()
        .pl_16()
        .pr_16()
        .flex()
        .flex_row()
        .justify_between()
        .text_color(theme.text)
        .text_3xl()
        .child(div().text_left().min_w_0().truncate().child(label.into()))
        .text_right()
        .child(
            div()
                .id(id.into())
                .cursor_pointer()
                .on_click(call_back)
                .w(relative(0.1))
                .bg(theme.text_muted)
                .p_1()
                .flex()
                .flex_row()
                .child(
                    div()
                        .self_flex_start()
                        .h_full()
                        .w(relative(0.5))
                        .when(!state, |this| this.bg(gpui::red())),
                )
                .child(
                    div()
                        .self_flex_end()
                        .h_full()
                        .w(relative(0.5))
                        .when(state, |this| this.bg(gpui::green())),
                ),
        )
}

pub struct Settings {
    pub app_state: Entity<AppState>,
    test: bool,
}

impl Settings {
    pub fn new(app_state: Entity<AppState>) -> Self {
        Self {
            app_state,
            test: false,
        }
    }
}

impl Render for Settings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let theme = state.theme.clone();

        let screen_width = window.viewport_size().width;
        let width = screen_width * 0.75;

        div()
            .absolute()
            .left_0()
            .h_full()
            .w(width)
            .top_0()
            .bg(state.theme.menu_bgr)
            .flex()
            .flex_col()
            .pt_16()
            .gap_4()
            .child(settings_toggle(
                theme.clone(),
                "test-tgl",
                "test",
                self.test,
                cx.listener(|this, _event, _window, cx| {
                    this.test = !this.test;
                    cx.notify();
                }),
            ))
    }
}
