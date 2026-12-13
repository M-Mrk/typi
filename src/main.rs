#![windows_subsystem = "windows"] // Stop windows from launching a cmd when opening .exe

use gpui::{
    App, Context, Entity, FocusHandle, KeyDownEvent, ParentElement, Render, SharedString, Size,
    TitlebarOptions, Window, WindowOptions, div, prelude::*, px,
};
use std::time::{Duration, Instant};

mod theme;
use theme::{Theme, ThemeManager};

mod state;
use state::AppState;

mod persistence;
use persistence::PersistanceManager;

mod settings_bar;
use settings_bar::SettingsBar;

mod text_manager;
use text_manager::TextManager;

mod text;
use text::Text;

mod text_box;
use text_box::TextBox;

mod buttons;
use buttons::{RestartButton, SettingsButton};

mod end_screen;
use end_screen::EndScreen;

mod content;

struct Main {
    app_state: Entity<AppState>,
    focus_handle: FocusHandle,

    end_screen: Option<Entity<EndScreen>>,
    restart_button: Option<Entity<RestartButton>>,
    settings_button: Option<Entity<SettingsButton>>,

    text_box: Entity<TextBox>,
}

impl Main {
    pub fn new(app_state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let rows = app_state.read(cx).text_state.get_rows();
        let text_box = cx.new(|cx| TextBox::new(app_state.clone(), rows, cx));
        Self {
            app_state,
            focus_handle: cx.focus_handle(),
            end_screen: None,
            restart_button: None,
            settings_button: None,

            text_box,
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

        self.text_box.update(cx, |state, cx| {
            state.update_rows(row_datas, cx);
        });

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
            .child(self.text_box.clone())
            .children(self.restart_button.clone())
            .children(self.settings_button.clone())
            .children(self.end_screen.clone())
    }
}

struct Root {
    app_state: Entity<AppState>,
    main: Entity<Main>,
    settings: Option<Entity<SettingsBar>>,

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
                self.settings = Some(cx.new(|cx| SettingsBar::new(self.app_state.clone(), cx)));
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

    let theme_manager = ThemeManager::new(content::get_embedded_themes());
    let text_manager = TextManager::new(content::get_embedded_texts());

    gpui_platform::application().run(|cx: &mut App| {
        let app_state = cx.new(|_cx| AppState::new(theme_manager, text_manager));
        app_state.update(cx, |state, _cx| {
            state.load();
        });

        content::load_embedded_fonts(cx);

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
