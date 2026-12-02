use gpui::{Entity, FontWeight, Render, div, prelude::*, px, relative};

use crate::state::AppState;
use crate::text::TextStats;

pub struct EndScreen {
    app_state: Entity<AppState>,
    stats: TextStats,
}

impl EndScreen {
    pub fn new(app_state: Entity<AppState>, stats: TextStats) -> Self {
        Self { app_state, stats }
    }
}

impl Render for EndScreen {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let window_width = window.viewport_size().width;
        const RELATIVE_SIZE: f32 = 0.7;
        let height_ratio = (window.viewport_size().height / window_width).min(1.0);

        let hero_text_size = window_width * RELATIVE_SIZE * 0.25 * height_ratio;
        let normal_text_size = window_width * RELATIVE_SIZE * 0.05 * height_ratio;
        let small_text_size = window_width * RELATIVE_SIZE * 0.02 * height_ratio;

        div()
            .absolute()
            .justify_center()
            .items_center()
            .bg(state.theme.menu_bgr)
            .w(relative(RELATIVE_SIZE))
            .h(relative(RELATIVE_SIZE))
            .text_color(state.theme.text)
            .child(
                div()
                    .absolute()
                    .top_16()
                    .right_16()
                    .flex()
                    .flex_col()
                    .text_size(normal_text_size)
                    .text_color(state.theme.text)
                    .text_right()
                    .child(format!("{:.2}s", self.stats.time_duration.as_secs_f32()))
                    .child(format!("{} words", self.stats.num_words))
                    .child(format!("{} chars", self.stats.num_chars)),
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
                            .text_color(state.theme.text_muted)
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
                            .text_color(state.theme.primary)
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
                    .child(div().text_size(normal_text_size).child("Restart"))
                    .child(
                        div()
                            .text_right()
                            .text_size(small_text_size)
                            .text_color(state.theme.text_muted)
                            .child("[Enter]"),
                    ),
            )
    }
}
