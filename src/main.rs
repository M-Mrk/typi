use gpui::{
    App, Context, Entity, FocusHandle, Font, ParentElement, Render, SharedString, Size,
    TitlebarOptions, Window, WindowOptions, div, hsla, prelude::*, px,
};
use std::borrow::Cow;
use std::collections::VecDeque;

mod state;
use state::{AppState, Theme};

mod settings;
use settings::Settings;

mod text_box;
use text_box::{Row, TextBox};

mod text;
use text::TextState;

struct Main {
    app_state: Entity<AppState>,
    focus_handle: FocusHandle,
}

impl Render for Main {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let bg = state.theme.background;
        let text_state = state.text_state.clone();

        let row_datas = text_state.get_rows();
        let rows: Vec<Entity<Row>> = row_datas
            .iter()
            .map(|data| {
                cx.new(|_cx| Row {
                    app_state: self.app_state.clone(),
                    data: data.clone(),
                })
            })
            .collect();

        let container = TextBox {
            app_state: self.app_state.clone(),
            rows: VecDeque::from(rows),
        };

        div()
            .id("main")
            .focusable()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, event, _window, cx| {
                this.app_state.update(cx, |state, cx| {
                    state.text_state.add_keypress(event);
                    cx.notify();
                });
            }))
            .flex()
            .size_full()
            .justify_center()
            .items_center()
            .bg(bg)
            .child(cx.new(|_cx| container))
    }
}

struct Root {
    app_state: Entity<AppState>,
    main: Entity<Main>,
    settings: Entity<Settings>,
}

impl Root {
    pub fn new(app_state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        cx.observe(&app_state, |_, _, cx| {
            cx.notify();
        })
        .detach();

        let focus_handle = cx.focus_handle();
        let main = cx.new(|_cx| Main {
            focus_handle: focus_handle.clone(),
            app_state: app_state.clone(),
        });
        let settings = cx.new(|_cx| Settings {
            app_state: app_state.clone(),
        });

        Self {
            app_state,
            main,
            settings,
        }
    }
}

impl Render for Root {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let settings_open = state.settings_open;
        let font = state.theme.font.clone();

        let settings = if settings_open {
            Some(self.settings.clone())
        } else {
            None
        };

        div()
            .font(font)
            .size_full()
            .child(self.main.clone())
            .children(settings)
    }
}

fn main() {
    let theme = Theme {
        background: hsla(0.6111, 0.20, 0.10, 1.0),
        menu_bgr: hsla(0.6111, 0.18, 0.15, 1.0),
        font: Font {
            ..Default::default()
        },

        text: hsla(0.5833, 0.20, 0.95, 1.0),
        text_muted: hsla(0.5972, 0.12, 0.65, 1.0),
        text_error: hsla(0.0000, 0.75, 0.65, 0.5),
        text_highlight: hsla(0.5417, 0.90, 0.60, 0.15),
        text_font: Font {
            family: "JetBrains Mono".into(),
            ..Default::default()
        },
    };

    let text = "Lorem ipsum dolor sit amet, consetetur sadipscing elitr, sed diam nonumy eirmod tempor invidunt ut labore et dolore magna aliquyam erat, sed diam voluptua. At vero eos et accusam et justo duo dolores et ea rebum. Stet clita kasd gubergren, no sea takimata sanctus est.".to_string();

    gpui_platform::application().run(|cx: &mut App| {
        let text_state = TextState::new(text, 30);
        let app_state = cx.new(|_cx| AppState::new(theme, text_state));

        cx.text_system()
            .add_fonts(vec![Cow::Borrowed(
                include_bytes!("../assets/JetBrainsMono-Regular.ttf").as_slice(),
            )])
            .expect("Failed to load embedded font!");

        let window_opt = WindowOptions {
            window_min_size: Some(Size::new(px(535.0), px(355.0))),
            titlebar: Some(TitlebarOptions {
                title: Some(SharedString::from("Typi")),
                ..Default::default()
            }),
            ..Default::default()
        };

        cx.open_window(window_opt, |_window, cx| {
            cx.new(|cx| Root::new(app_state, cx))
        })
        .unwrap();
        cx.activate(true);
    });
}
