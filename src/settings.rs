use gpui::{
    App, ClickEvent, Div, Entity, FocusHandle, KeyDownEvent, Render, SharedString, Window, div,
    prelude::*, relative,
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
    focus_handle: FocusHandle,
}
impl Toggle {
    fn new(
        id: impl Into<SharedString>,
        app_state: Entity<AppState>,
        get: fn(&AppState) -> bool,
        set: fn(&mut AppState, bool),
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
}

impl Render for Toggle {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let theme = state.theme.clone();
        let item_state = (self.get)(state);

        div()
            .id(self.id.clone())
            .cursor_pointer()
            .on_click(cx.listener(|this, _event, window, cx| {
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

fn settings_number_input(
    theme: &Theme,
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    state: u32,
    focus_handle: &FocusHandle,
    call_back: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let id: SharedString = id.into();
    let num_text = state.to_string();
    let focus_handle = focus_handle.clone();

    settings_entry(theme, label).child(
        div()
            .id(id)
            .track_focus(&focus_handle)
            .cursor_text()
            .on_click(move |_event, window, cx| {
                window.focus(&focus_handle, cx);
            })
            .border_1()
            .focus(|style| style.border_color(theme.primary))
            .on_key_down(call_back)
            .min_w(relative(0.1))
            .bg(theme.text_muted)
            .text_right()
            .child(div().overflow_hidden().pr_2().child(num_text)),
    )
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

pub struct Settings {
    app_state: Entity<AppState>,

    test_tgl: Entity<Toggle>,
    num: u32,
    num_focus: FocusHandle,
    num2: u32,
    num2_focus: FocusHandle,
}

impl Settings {
    pub fn new(app_state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let test_tgl = cx.new(|cx| {
            Toggle::new(
                "test-tgl",
                app_state.clone(),
                |s| s.test_bool,
                |s, v| s.test_bool = v,
                cx,
            )
        });

        Self {
            app_state,
            test_tgl,

            num: 12,
            num2: 1,
            num_focus: cx.focus_handle(),
            num2_focus: cx.focus_handle(),
        }
    }
}

impl Render for Settings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let theme = state.theme.clone();

        let screen_width = window.viewport_size().width;
        let width = screen_width * 0.75;

        let num_inp_call_back = cx.listener(|this, event: &KeyDownEvent, _window, cx| {
            let key = event.keystroke.key.clone();
            this.num = apply_digit_key_down(this.num, &key).clamp(0, 100);
            cx.notify();
        });

        let num2_inp_call_back = cx.listener(|this, event: &KeyDownEvent, _window, cx| {
            let key = event.keystroke.key.clone();
            this.num2 = apply_digit_key_down(this.num2, &key).clamp(0, 100);
            cx.notify();
        });

        div()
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
            .child(settings_number_input(
                &theme,
                "number-inp",
                "number",
                self.num,
                &self.num_focus,
                num_inp_call_back,
            ))
            .child(settings_number_input(
                &theme,
                "number2-inp",
                "number",
                self.num2,
                &self.num2_focus,
                num2_inp_call_back,
            ))
    }
}
