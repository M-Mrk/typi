//! UI for the end screen

use gpui::{
    Animation, AnimationExt, Entity, FocusHandle, FontWeight, KeyDownEvent, Render, Window, div,
    prelude::*, relative,
};

use crate::state::AppState;
use crate::text::TextStats;

pub struct EndScreen {
    app_state: Entity<AppState>,
    stats: TextStats,
    focus_handle: FocusHandle,

    pub closing: bool,
}

impl EndScreen {
    pub fn new(
        app_state: Entity<AppState>,
        stats: TextStats,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        Self {
            app_state,
            stats,
            focus_handle,

            closing: false,
        }
    }
}

impl Render for EndScreen {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let theme = state.theme.clone();
        let closing = self.closing;

        let anim_dur = state.get_short_anim_dur();
        let anim_id = if closing {
            "endscreen-close"
        } else {
            "endscreen-appear"
        };

        let window_width = window.viewport_size().width;
        const RELATIVE_SIZE: f32 = 0.7;
        let height_ratio = (window.viewport_size().height / window_width).min(1.0);

        let end_screen_size = window_width * RELATIVE_SIZE;
        let hero_text_size = end_screen_size * 0.25 * height_ratio;
        let normal_text_size = end_screen_size * 0.05 * height_ratio;
        let small_text_size = end_screen_size * 0.02 * height_ratio;

        div()
            .id("end-screen")
            .focusable()
            .track_focus(&self.focus_handle)
            .occlude()
            .cursor_default()
            .absolute()
            .bg(theme.menu_bgr)
            .w(relative(RELATIVE_SIZE))
            .h(relative(RELATIVE_SIZE))
            .text_color(theme.text)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                if event.keystroke.key.as_str() == "enter" {
                    this.app_state.update(cx, |state, cx| {
                        state.restart();
                        cx.notify();
                    });
                }
            }))
            .child(
                div()
                    .absolute()
                    .top_16()
                    .right_16()
                    .flex()
                    .flex_col()
                    .text_size(normal_text_size)
                    .text_color(theme.text)
                    .text_right()
                    .child(format!("{:.2}s", self.stats.time_duration.as_secs_f32()))
                    .child(format!("{} words", self.stats.num_words))
                    .child(format!("{} chars", self.stats.num_chars))
                    .child(format!(
                        "{:.2}% accuracy",
                        self.stats.get_accuracy() * 100.0
                    )),
            )
            .child(
                div()
                    .absolute()
                    .left_16()
                    .bottom_16()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(small_text_size)
                            .text_color(theme.text_muted)
                            .child(format!(
                                "{} real WPM",
                                self.stats.get_real_words_per_minute().round()
                            )),
                    )
                    .child(
                        div()
                            .text_size(hero_text_size)
                            .line_height(relative(0.8))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.primary)
                            .child(format!("{}", self.stats.get_words_per_minute().round()))
                            .child("WPM"),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .right_16()
                    .bottom_16()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .id("endscreen-restart-btn")
                            .cursor_pointer()
                            .text_size(normal_text_size)
                            .hover(|style| style.bg(theme.primary))
                            .on_click(cx.listener(|this, _event, _window, cx| {
                                this.app_state.update(cx, |state, cx| {
                                    state.restart();
                                    cx.notify();
                                });
                            }))
                            .child("Restart"),
                    )
                    .child(
                        div()
                            .text_right()
                            .text_size(small_text_size)
                            .text_color(theme.text_muted)
                            .child("[Enter]"),
                    ),
            )
            .with_animation(anim_id, Animation::new(anim_dur), move |el, delta| {
                let t = if closing { 1.0 - delta } else { delta };
                let t_scale = t.max(0.75) * RELATIVE_SIZE;

                el.opacity(t).w(relative(t_scale)).h(relative(t_scale))
            })
    }
}
