use gpui::{
    App, Context, Entity, FocusHandle, Font, KeyDownEvent, ParentElement, Render, SharedString,
    Size, TitlebarOptions, Window, WindowOptions, div, hsla, prelude::*, px,
};
use std::borrow::Cow;

mod state;
use state::{AppState, Theme};

mod settings;
use settings::Settings;

mod text_manager;
use text_manager::TextManager;

mod text_box;
use text_box::{Row, TextBox};

mod text;
use text::Text;

mod end_screen;
use end_screen::EndScreen;

use crate::text_manager::EmbeddedText;

struct SettingsButton {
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

struct RestartButton {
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
                            println!("Restarting");
                            state.restarting = true;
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

struct Main {
    app_state: Entity<AppState>,
    focus_handle: FocusHandle,

    end_screen: Option<Entity<EndScreen>>,
    restart_button: Option<Entity<RestartButton>>,
    settings_button: Option<Entity<SettingsButton>>,
}

impl Main {
    pub fn new(app_state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        Self {
            app_state,
            focus_handle: cx.focus_handle(),
            end_screen: None,
            restart_button: None,
            settings_button: None,
        }
    }
}

impl Render for Main {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let bg = state.theme.background;
        let text_finished = state.text_state.is_finished();
        let text_started = state.text_state.is_started();
        let finished_stats = state.text_state.get_finished_stats();

        let row_datas = state.text_state.get_rows();
        let rows: Vec<Entity<Row>> = row_datas
            .into_iter()
            .map(|data| {
                cx.new(|_cx| Row {
                    app_state: self.app_state.clone(),
                    data,
                })
            })
            .collect();

        let container = TextBox {
            app_state: self.app_state.clone(),
            rows,
        };

        if text_finished {
            if self.end_screen.is_none() {
                self.end_screen = Some(cx.new(|cx| {
                    EndScreen::new(
                        self.app_state.clone(),
                        finished_stats.unwrap(),
                        cx.focus_handle(),
                    )
                }));
            }
        } else {
            self.end_screen = None;
        }

        if text_started {
            if self.restart_button.is_none() {
                self.restart_button =
                    Some(cx.new(|_cx| RestartButton::new(self.app_state.clone())));
            }
            self.settings_button = None;
        } else {
            self.restart_button = None;
            if self.settings_button.is_none() {
                self.settings_button =
                    Some(cx.new(|_cx| SettingsButton::new(self.app_state.clone())));
            }
        }

        div()
            .id("main")
            .focusable()
            .track_focus(&self.focus_handle)
            .on_hover(cx.listener(|this, hovered, window, cx| {
                // fix having to click into the window for it starting to register typing
                if *hovered {
                    window.focus(&this.focus_handle, cx);
                }
            }))
            .flex()
            .size_full()
            .justify_center()
            .items_center()
            .bg(bg)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                if event.keystroke.key == "r" && event.keystroke.modifiers.control {
                    this.app_state.update(cx, |state, cx| {
                        println!("Restarting text");
                        state.restarting = true;
                        cx.notify();
                    })
                } else if event.keystroke.key == "," && event.keystroke.modifiers.control {
                    this.app_state.update(cx, |state, cx| {
                        state.settings_open = !state.settings_open;
                        cx.notify();
                    })
                } else if !event.keystroke.modifiers.control {
                    this.app_state.update(cx, |state, cx| {
                        if state.settings_open {
                            // Dont type into text when settings are open
                            return;
                        }
                        state.text_state.add_keypress(event);
                        cx.notify();
                    });
                }
            }))
            .child(cx.new(|_cx| container))
            .children(self.restart_button.clone())
            .children(self.settings_button.clone())
            .children(self.end_screen.clone())
    }
}

struct Root {
    app_state: Entity<AppState>,
    main: Entity<Main>,
    settings: Option<Entity<Settings>>,
}

impl Root {
    pub fn new(app_state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        cx.observe(&app_state, |_, _, cx| {
            cx.notify();
        })
        .detach();

        let main = cx.new(|cx| Main::new(app_state.clone(), cx));

        Self {
            app_state,
            main,
            settings: None,
        }
    }
}

impl Render for Root {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let settings_open = state.settings_open;
        let restarting = state.restarting;

        let font = state.theme.font.clone();

        if restarting {
            self.app_state.update(cx, |state, _cx| {
                state.text_state = Text::new(state.text_manager.get_text(), 30);
                state.restarting = false;
            })
        }

        if settings_open {
            if self.settings.is_none() {
                self.settings = Some(cx.new(|cx| Settings::new(self.app_state.clone(), cx)));
            }
        } else {
            self.settings = None;
        }

        div()
            .id("root")
            .font(font)
            .size_full()
            .child(self.main.clone())
            .children(self.settings.clone())
    }
}

fn main() {
    let theme = Theme {
        background: hsla(0.6111, 0.20, 0.10, 1.0),
        menu_bgr: hsla(0.6111, 0.18, 0.15, 1.0),
        font: Font {
            family: "Space Mono".into(),
            ..Default::default()
        },
        primary: hsla(0.7444, 1.0, 0.45, 1.0),

        text: hsla(0.5833, 0.20, 0.95, 1.0),
        text_muted: hsla(0.5972, 0.12, 0.65, 1.0),
        text_error: hsla(0.0000, 0.75, 0.65, 0.5),
        cursor_highlight: hsla(0.5417, 0.90, 0.60, 0.15),
        text_font: Font {
            family: "JetBrains Mono".into(),
            ..Default::default()
        },
    };

    gpui_platform::application().run(|cx: &mut App| {
        let embedded_texts = vec![
            EmbeddedText::new(
                include_bytes!("../assets/texts/the-war-of-worlds.txt"),
                "The War of Worlds",
            ),
            EmbeddedText::new(
                include_bytes!("../assets/texts/lorem-ipsum.txt"),
                "Lorem Ipsum",
            ),
        ];
        let text_manager = TextManager::new(embedded_texts);
        let text_state = Text::new(text_manager.get_text(), 30);
        let app_state = cx.new(|_cx| AppState::new(theme, text_manager, text_state));

        cx.text_system()
            .add_fonts(vec![Cow::Borrowed(
                include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf").as_slice(),
            )])
            .expect("Failed to load embedded JetBrainsMono regular font!");

        cx.text_system()
            .add_fonts(vec![Cow::Borrowed(
                include_bytes!("../assets/fonts/SpaceMono-Regular.ttf").as_slice(),
            )])
            .expect("Failed to load embedded SpaceMono regular font!");

        cx.text_system()
            .add_fonts(vec![Cow::Borrowed(
                include_bytes!("../assets/fonts/SpaceMono-Bold.ttf").as_slice(),
            )])
            .expect("Failed to load embedded SpaceMono bold font!");

        let window_opt = WindowOptions {
            window_min_size: Some(Size::new(px(535.0), px(355.0))),
            titlebar: Some(TitlebarOptions {
                title: Some(SharedString::from("Typi")),
                ..Default::default()
            }),
            focus: true,
            ..Default::default()
        };

        cx.open_window(window_opt, |_window, cx| {
            cx.new(|cx| Root::new(app_state, cx))
        })
        .unwrap();
        cx.activate(true);
    });
}
