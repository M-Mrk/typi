use gpui::{
    App, Context, Entity, ParentElement, Render, Window, WindowOptions, div, prelude::*, rgb,
};

#[derive(Default)]
struct AppState {
    settings_open: bool,
}

struct Main;

impl Render for Main {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .size_full()
            .justify_center()
            .items_center()
            .bg(rgb(0x808080))
    }
}

struct Settings;

impl Render for Settings {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let screen_width = window.viewport_size().width;
        let width = screen_width * 0.75;

        div()
            .absolute()
            .left_0()
            .h_full()
            .w(width)
            .top_0()
            .bg(rgb(0xFAFAFA))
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

        let main = cx.new(|_cx| Main);
        let settings = settings_open.then(|| cx.new(|_cx| Settings));

        div().size_full().child(main).children(settings)
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let app_state = cx.new(|_cx| AppState::default());
        cx.open_window(WindowOptions::default(), |_window, cx| {
            cx.new(|cx| Root::new(app_state, cx))
        })
        .unwrap();
        cx.activate(true);
    });
}
