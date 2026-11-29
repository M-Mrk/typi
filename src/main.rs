use gpui::{
    App, Context, Entity, ParentElement, Render, Window, WindowOptions, div, hsla, prelude::*,
};
use std::collections::VecDeque;

mod state;
use state::{AppState, Theme};

mod settings;
use settings::Settings;

mod text_box;
use text_box::{Row, TextBox};

struct Main {
    app_state: Entity<AppState>,
}

impl Render for Main {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);

        let top_row = Row {
            app_state: self.app_state.clone(),
            chars: "Typi test row1".chars().collect(),
            cursor_pos: Some(8),
            error_positons: Some(vec![0, 2]),
        };
        let middle_row = Row {
            app_state: self.app_state.clone(),
            chars: "Typi test row2".chars().collect(),
            cursor_pos: None,
            error_positons: None,
        };
        let bottom_row = Row {
            app_state: self.app_state.clone(),
            chars: "Typi test row3".chars().collect(),
            cursor_pos: None,
            error_positons: None,
        };

        let container = TextBox {
            rows: VecDeque::from([top_row, middle_row, bottom_row]),
        };

        div()
            .flex()
            .size_full()
            .justify_center()
            .items_center()
            .bg(state.theme.background)
            .child(cx.new(|_cx| container))
    }
}

struct Root {
    app_state: Entity<AppState>,
}

impl Root {
    pub fn new(app_state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        cx.observe(&app_state, |_, _, cx| {
            cx.notify();
        })
        .detach();

        Self { app_state }
    }
}

impl Render for Root {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let settings_open = state.settings_open;

        let main = cx.new(|_cx| Main {
            app_state: self.app_state.clone(),
        });
        let settings = settings_open.then(|| {
            cx.new(|_cx| Settings {
                app_state: self.app_state.clone(),
            })
        });

        div().size_full().child(main).children(settings)
    }
}

fn main() {
    let theme = Theme {
        background: hsla(0.6111, 0.20, 0.10, 1.0),
        menu_bgr: hsla(0.6111, 0.18, 0.15, 1.0),
        text: hsla(0.5833, 0.20, 0.95, 1.0),
        text_muted: hsla(0.5972, 0.12, 0.65, 1.0),
        text_error: hsla(0.0000, 0.75, 0.65, 0.5),
        text_highlight: hsla(0.5417, 0.90, 0.60, 0.15),
    };

    gpui_platform::application().run(|cx: &mut App| {
        let app_state = cx.new(|_cx| AppState::new(theme));
        cx.open_window(WindowOptions::default(), |_window, cx| {
            cx.new(|cx| Root::new(app_state, cx))
        })
        .unwrap();
        cx.activate(true);
    });
}
