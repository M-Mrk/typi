//! UI for the buttons on the main screen

use gpui::{Context, Entity, Render, Window, div, prelude::*};

use crate::state::AppState;

pub struct SettingsButton {
    app_state: Entity<AppState>,
}

impl SettingsButton {
    pub fn new(app_state: Entity<AppState>) -> Self {
        Self { app_state }
    }
}

impl Render for SettingsButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let theme = state.theme.clone();

        let window_width = window.viewport_size().width;

        let height_ratio = (window.viewport_size().height / window_width).min(1.0);
        let normal_text_size = window_width * 0.03 * height_ratio;
        let small_text_size = window_width * 0.02 * height_ratio;

        div()
            .absolute()
            .top_16()
            .left_16()
            .flex()
            .flex_col()
            .text_center()
            .child(
                div()
                    .id("settings-btn")
                    .text_size(normal_text_size)
                    .text_color(theme.text)
                    .cursor_pointer()
                    .hover(|style| style.bg(theme.primary))
                    .on_click(cx.listener(|this, _event, _window, cx| {
                        this.app_state.update(cx, |state, cx| {
                            state.settings_open = true;
                            cx.notify();
                        })
                    }))
                    .child("Settings"),
            )
            .text_size(small_text_size)
            .text_color(theme.text_muted)
            .child("[Ctrl ,]")
    }
}

pub struct RestartButton {
    app_state: Entity<AppState>,
}

impl RestartButton {
    pub fn new(app_state: Entity<AppState>) -> Self {
        Self { app_state }
    }
}

impl Render for RestartButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let theme = state.theme.clone();

        let window_width = window.viewport_size().width;

        let height_ratio = (window.viewport_size().height / window_width).min(1.0);
        let normal_text_size = window_width * 0.03 * height_ratio;
        let small_text_size = window_width * 0.02 * height_ratio;

        div()
            .absolute()
            .top_16()
            .right_16()
            .flex()
            .flex_col()
            .text_center()
            .child(
                div()
                    .id("restart-btn")
                    .text_size(normal_text_size)
                    .text_color(theme.text)
                    .cursor_pointer()
                    .hover(|style| style.bg(theme.primary))
                    .on_click(cx.listener(|this, _event, _window, cx| {
                        this.app_state.update(cx, |state, cx| {
                            state.restart();
                            cx.notify();
                        })
                    }))
                    .child("Restart"),
            )
            .text_size(small_text_size)
            .text_color(theme.text_muted)
            .child("[Ctrl R]")
    }
}
