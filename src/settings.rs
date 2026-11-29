use gpui::{Entity, Render, Window, div, prelude::*};

use crate::state::AppState;

pub struct Settings {
    pub app_state: Entity<AppState>,
}

impl Render for Settings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);

        let screen_width = window.viewport_size().width;
        let width = screen_width * 0.75;

        div()
            .absolute()
            .left_0()
            .h_full()
            .w(width)
            .top_0()
            .bg(state.theme.menu_bgr)
    }
}
