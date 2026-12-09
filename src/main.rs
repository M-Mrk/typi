#![windows_subsystem = "windows"]

use gpui::{
    App, Context, Entity, FocusHandle, KeyDownEvent, ParentElement, Render, SharedString, Size,
    TitlebarOptions, Window, WindowOptions, div, hsla, prelude::*, px, rgb,
};
use std::{
    borrow::Cow,
    time::{Duration, Instant},
};

mod theme;
use theme::{EmbeddedTheme, Theme, ThemeManager};

mod state;
use state::AppState;

mod persistence;
use persistence::PersistanceManager;

mod settings;
use settings::Settings;

mod text_manager;
use text_manager::{EmbeddedText, TextManager};

mod text_box;
use text_box::{Row, TextBox};

mod text;
use text::Text;

mod end_screen;
use end_screen::EndScreen;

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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (bg, text_finished, text_started, finished_stats, row_datas, short_anim_dur) = {
            let state = self.app_state.read(cx);
            (
                state.theme.background,
                state.text_state.is_finished(),
                state.text_state.is_started(),
                state.text_state.get_finished_stats(),
                state.text_state.get_rows(),
                state.get_short_anim_dur(),
            )
        };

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
            let needs_new =
                self.end_screen.is_none() || self.end_screen.clone().unwrap().read(cx).closing;
            if needs_new {
                self.end_screen = Some(cx.new(|cx| {
                    EndScreen::new(self.app_state.clone(), finished_stats.unwrap(), window, cx)
                }));
            }
        } else if let Some(end_screen) = self.end_screen.clone()
            && !end_screen.read(cx).closing
        {
            end_screen.update(cx, |state, cx| {
                state.closing = true;
                cx.notify();
            });

            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(short_anim_dur).await;
                this.update_in(cx, |state, window, cx| {
                    state.end_screen = None;
                    window.focus(&state.focus_handle, cx);
                    cx.notify();
                })
            })
            .detach();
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
                        state.restart();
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

    last_save: Instant,
}

impl Root {
    pub fn new(app_state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        cx.observe(&app_state, |this, app_state, cx| {
            if Instant::now() - this.last_save > Duration::from_secs(1) {
                app_state.update(cx, |state, _cx| {
                    state.save();
                })
            }
            cx.notify();
        })
        .detach();

        let main = cx.new(|cx| Main::new(app_state.clone(), cx));

        Self {
            app_state,
            main,
            settings: None,

            last_save: Instant::now(),
        }
    }
}

impl Render for Root {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let short_anim_dur = state.get_short_anim_dur();
        let settings_open = state.settings_open;

        let font = state.theme.font.clone();

        if settings_open {
            let needs_new =
                self.settings.is_none() || self.settings.clone().unwrap().read(cx).closing;
            if needs_new {
                self.settings = Some(cx.new(|cx| Settings::new(self.app_state.clone(), cx)));
            }
        } else if let Some(settings) = self.settings.clone()
            && !settings.read(cx).closing
        {
            settings.update(cx, |state, cx| {
                state.closing = true;
                cx.notify();
            });

            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(short_anim_dur).await;
                this.update(cx, |state, cx| {
                    state.settings = None;
                    cx.notify();
                })
            })
            .detach();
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
    #[cfg(windows)]
    unsafe {
        // Allow windows cmd/powershell to read stdout and stderr
        use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }

    let embedded_themes = vec![
        EmbeddedTheme::new(
            "Default",
            Theme {
                ..Default::default()
            },
        ),
        EmbeddedTheme::new(
            "Light",
            Theme {
                background: hsla(0.0833, 0.20, 0.96, 1.0),
                menu_bgr: hsla(0.0833, 0.15, 0.91, 1.0),

                primary: hsla(0.7444, 0.85, 0.62, 1.0),

                text: hsla(0.6111, 0.25, 0.16, 1.0),
                text_muted: hsla(0.5972, 0.12, 0.45, 1.0),
                text_error: hsla(0.0000, 0.75, 0.50, 0.85),

                cursor_highlight: hsla(0.7444, 0.85, 0.50, 0.15),

                ..Default::default()
            },
        ),
        EmbeddedTheme::new(
            "Gruvbox Dark",
            Theme {
                background: rgb(0x282828).into(),
                menu_bgr: rgb(0x3c3836).into(),

                primary: rgb(0xfe8019).into(),

                text: rgb(0xebdbb2).into(),
                text_muted: rgb(0xa89984).into(),
                text_error: rgb(0xfb4934).into(),

                cursor_highlight: rgb(0x504946).into(),

                ..Default::default()
            },
        ),
    ];
    let theme_manager = ThemeManager::new(embedded_themes);

    let embedded_texts = vec![
        EmbeddedText::new(
            include_bytes!("../assets/texts/the-war-of-worlds.txt"),
            "The War of Worlds",
        ),
        EmbeddedText::new(
            include_bytes!("../assets/texts/lorem-ipsum.txt"),
            "Lorem Ipsum",
        ),
        EmbeddedText::new(
            include_bytes!("../assets/texts/cheese.txt"),
            "I want to cheese",
        ),
    ];
    let text_manager = TextManager::new(embedded_texts);

    gpui_platform::application().run(|cx: &mut App| {
        let app_state = cx.new(|_cx| AppState::new(theme_manager, text_manager));
        app_state.update(cx, |state, _cx| {
            state.load();
        });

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
