use gpui::{
    Div, Entity, FocusHandle, KeyDownEvent, Render, SharedString, Window, div, prelude::*, relative,
};

use crate::state::{AppState, Theme};

fn settings_entry(theme: &Theme, label: impl Into<SharedString>) -> Div {
    div()
        .w_full()
        .pl_16()
        .pr_16()
        .flex()
        .flex_row()
        .justify_between()
        .text_color(theme.text)
        .text_3xl()
        .child(div().text_left().min_w_0().truncate().child(label.into()))
}

struct Toggle {
    id: SharedString,
    app_state: Entity<AppState>,
    get: fn(&AppState) -> bool,
    set: fn(&mut AppState, bool),
}
impl Toggle {
    fn new(
        id: impl Into<SharedString>,
        app_state: Entity<AppState>,
        get: fn(&AppState) -> bool,
        set: fn(&mut AppState, bool),
    ) -> Self {
        Self {
            id: id.into(),
            app_state,
            get,
            set,
        }
    }
}

impl Render for Toggle {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let theme = state.theme.clone();
        let item_state = (self.get)(state);

        div()
            .id(self.id.clone())
            .cursor_pointer()
            .on_click(cx.listener(|this, _event, _window, cx| {
                let (get, set) = (this.get, this.set);
                this.app_state.update(cx, |state, cx| {
                    set(state, !get(state));
                    cx.notify();
                })
            }))
            .w(relative(0.1))
            .bg(theme.text_muted)
            .p_1()
            .flex()
            .flex_row()
            .text_right()
            .border_1()
            .hover(|style| style.border_color(theme.primary))
            .child(
                div()
                    .self_flex_start()
                    .h_full()
                    .w(relative(0.5))
                    .when(!item_state, |this| this.bg(gpui::red())),
            )
            .child(
                div()
                    .self_flex_end()
                    .h_full()
                    .w(relative(0.5))
                    .when(item_state, |this| this.bg(gpui::green())),
            )
    }
}

struct NumberInput {
    id: SharedString,
    app_state: Entity<AppState>,
    get: fn(&AppState) -> u32,
    set: fn(&mut AppState, u32),
    focus_handle: FocusHandle,
}

impl NumberInput {
    fn new(
        id: impl Into<SharedString>,
        app_state: Entity<AppState>,
        get: fn(&AppState) -> u32,
        set: fn(&mut AppState, u32),
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            id: id.into(),
            app_state,
            get,
            set,
            focus_handle: cx.focus_handle(),
        }
    }

    fn apply_digit_key_down(current: u32, key: &str) -> u32 {
        if key == "backspace" {
            current / 10
        } else if key.parse::<u32>().is_ok() {
            current.saturating_mul(10) + key.parse::<u32>().unwrap()
        } else {
            current
        }
    }
}

impl Render for NumberInput {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let theme = state.theme.clone();
        let item_state = (self.get)(state);
        let focus = self.focus_handle.clone();

        div()
            .id(self.id.clone())
            .track_focus(&focus)
            .cursor_text()
            .on_click(move |_event, window, cx| {
                window.focus(&focus, cx);
            })
            .border_1()
            .focus(|style| style.border_color(theme.primary))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                let (get, set) = (this.get, this.set);
                this.app_state.update(cx, |state, cx| {
                    let new = NumberInput::apply_digit_key_down(get(state), &event.keystroke.key)
                        .clamp(0, 100);
                    set(state, new);
                    cx.notify();
                })
            }))
            .min_w(relative(0.1))
            .bg(theme.text_muted)
            .text_right()
            .child(div().overflow_hidden().pr_2().child(item_state.to_string()))
    }
}

struct DropdownElement {
    theme: Theme,
    id: SharedString,
    option: String,
}
impl DropdownElement {
    pub fn new(theme: Theme, id: impl Into<SharedString>, option: String) -> Self {
        Self {
            theme,
            id: id.into(),
            option,
        }
    }
}
impl Render for DropdownElement {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id(self.id.clone())
            .cursor_pointer()
            .hover(|style| style.bg(self.theme.primary))
            .child(self.option.clone())
    }
}

struct Dropdown {
    id: SharedString,
    app_state: Entity<AppState>,
    get: fn(&AppState) -> String,
    set: fn(&mut AppState, String),
    focus_handle: FocusHandle,

    opened: bool,
    options: Vec<Entity<DropdownElement>>,
}

impl Dropdown {
    pub fn new(
        id: impl Into<SharedString>,
        app_state: Entity<AppState>,
        options: impl Into<Vec<String>>,
        get: fn(&AppState) -> String,
        set: fn(&mut AppState, String),
        cx: &mut Context<Self>,
    ) -> Self {
        let theme = app_state.read(cx).theme.clone();
        let opt_ents = options
            .into()
            .into_iter()
            .map(|opt| cx.new(|_cx| DropdownElement::new(theme.clone(), opt.clone(), opt.clone())))
            .collect();

        Self {
            id: id.into(),
            app_state,
            get,
            set,
            focus_handle: cx.focus_handle(),

            opened: false,
            options: opt_ents,
        }
    }
}

impl Render for Dropdown {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let theme = state.theme.clone();
        let item_state = (self.get)(state);

        let id_string: String = self.id.clone().into();

        div()
            .id(self.id.clone())
            .min_w(relative(0.1))
            .bg(theme.text_muted)
            .text_center()
            .on_mouse_down_out(cx.listener(|this, _event, _window, _cx| this.opened = false))
            .child(
                div()
                    .id(id_string + "-trigger")
                    .p_1()
                    .border_1()
                    .hover(|style| style.border_color(theme.primary))
                    .on_click(cx.listener(|this, _event, _window, cx| {
                        this.opened = !this.opened;
                        cx.notify();
                        println!("Clicked");
                    }))
                    .cursor_pointer()
                    .child(item_state + " ▼"),
            )
            .when(self.opened, |div| div.children(self.options.clone()))
    }
}

pub struct Settings {
    app_state: Entity<AppState>,
    focus_handle: FocusHandle,

    test_tgl: Entity<Toggle>,
    number_inp: Entity<NumberInput>,
    number2_inp: Entity<NumberInput>,
    dropdown: Entity<Dropdown>,
}

impl Settings {
    pub fn new(app_state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let test_tgl = cx.new(|_cx| {
            Toggle::new(
                "test-tgl",
                app_state.clone(),
                |s| s.test_bool,
                |s, v| s.test_bool = v,
            )
        });

        let number_inp = cx.new(|cx| {
            NumberInput::new(
                "number-inp",
                app_state.clone(),
                |s| s.test_number,
                |s, v| s.test_number = v,
                cx,
            )
        });
        let number2_inp = cx.new(|cx| {
            NumberInput::new(
                "number2-inp",
                app_state.clone(),
                |s| s.test_number2,
                |s, v| s.test_number2 = v,
                cx,
            )
        });

        let dropdown = cx.new(|cx| {
            Dropdown::new(
                "dropdown",
                app_state.clone(),
                vec!["as".to_string(), "bs".to_string(), "cs".to_string()],
                |s| s.test_number.to_string(),
                |s, v| s.test_number = v.parse().unwrap(),
                cx,
            )
        });

        Self {
            app_state,
            focus_handle: cx.focus_handle(),
            test_tgl,
            number_inp,
            number2_inp,
            dropdown,
        }
    }
}

impl Render for Settings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let theme = state.theme.clone();

        let screen_width = window.viewport_size().width;
        let width = screen_width * 0.75;

        div()
            .id("settings")
            .track_focus(&self.focus_handle)
            .on_hover(cx.listener(|this, hovered, window, cx| {
                if *hovered {
                    window.focus(&this.focus_handle, cx);
                }
            }))
            .on_mouse_down_out(cx.listener(|this, _event, _window, cx| {
                this.app_state.update(cx, |state, cx| {
                    state.settings_open = false;
                    cx.notify();
                })
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                if event.keystroke.key == "escape" {
                    this.app_state.update(cx, |state, cx| {
                        state.settings_open = false;
                        cx.notify();
                    })
                }
            }))
            .absolute()
            .left_0()
            .h_full()
            .w(width)
            .top_0()
            .bg(state.theme.menu_bgr)
            .flex()
            .flex_col()
            .pt_16()
            .gap_4()
            .child(settings_entry(&theme, "test").child(self.test_tgl.clone()))
            .child(settings_entry(&theme, "num1").child(self.number_inp.clone()))
            .child(settings_entry(&theme, "num1").child(self.number2_inp.clone()))
            .child(settings_entry(&theme, "dropdown").child(self.dropdown.clone()))
    }
}
