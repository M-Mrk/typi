//! UI for the settings menu

use gpui::{
    Animation, AnimationExt, Div, Entity, FocusHandle, KeyDownEvent, Render, SharedString, Window,
    div, ease_out_quint, prelude::*,
};

use crate::{AppState, Theme};

mod dropdown;
use dropdown::Dropdown;

mod toggle;
use toggle::Toggle;

mod number;
use number::Number;

fn section(theme: &Theme, label: impl Into<SharedString>) -> Div {
    div()
        .w_full()
        .flex()
        .flex_col()
        .text_color(theme.text)
        .text_3xl()
        .child(label.into())
        .child(div().w_full().h_2().bg(theme.text_muted))
}

fn settings_entry(theme: &Theme, label: impl Into<SharedString>) -> Div {
    div()
        .w_full()
        .pl_6()
        .flex()
        .flex_row()
        .justify_between()
        .text_color(theme.text)
        .text_3xl()
        .child(div().text_left().min_w_0().truncate().child(label.into()))
}

pub struct SettingsBar {
    app_state: Entity<AppState>,
    focus_handle: FocusHandle,

    text_dropdown: Entity<Dropdown>,
    words_per_row_input: Entity<Number>,
    words_in_window_input: Entity<Number>,

    theme_dropdown: Entity<Dropdown>,
    animations_toggle: Entity<Toggle>,

    pub closing: bool,
}

impl SettingsBar {
    pub fn new(app_state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let state = app_state.read(cx);
        let text_names = state.text_manager.get_text_names();
        let theme_names = state.theme_manager.get_theme_names();

        let text_dropdown = cx.new(|_cx| {
            Dropdown::new(
                "text-drpdwn",
                app_state.clone(),
                text_names,
                |s| s.text_manager.get_selected_text_name(),
                |s, v| s.select_text(v),
            )
        });
        let words_per_row_input = cx.new(|cx| {
            Number::new(
                "words-row-number",
                app_state.clone(),
                |s| s.text_manager.words_per_row as u32,
                |s, v| {
                    s.text_manager.words_per_row = v as usize;
                    s.restart();
                },
                5,
                0,
                cx,
            )
        });
        let words_in_window_input = cx.new(|cx| {
            Number::new(
                "words-number",
                app_state.clone(),
                |s| s.text_manager.words_in_window as u32,
                |s, v| {
                    s.text_manager.words_in_window = v as usize;
                    s.restart();
                },
                100,
                0,
                cx,
            )
        });

        let theme_dropdown = cx.new(|_cx| {
            Dropdown::new(
                "theme-drpdwn",
                app_state.clone(),
                theme_names,
                |s| s.theme_manager.get_selected_theme_name(),
                |s, v| s.select_theme(v),
            )
        });
        let animations_toggle = cx.new(|_cx| {
            Toggle::new(
                "animations-tgl",
                app_state.clone(),
                |s| s.animations,
                |s, v| s.animations = v,
            )
        });

        Self {
            app_state,
            focus_handle: cx.focus_handle(),

            text_dropdown,
            words_per_row_input,
            words_in_window_input,

            theme_dropdown,
            animations_toggle,

            closing: false,
        }
    }
}

impl Render for SettingsBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let theme = state.theme.clone();
        let closing = self.closing;
        let anim_dur = state.get_short_anim_dur();
        let anim_id = if closing {
            "settings-close"
        } else {
            "settings-appear"
        };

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
                if event.keystroke.key == "escape"
                    || (event.keystroke.key == "," && event.keystroke.modifiers.control)
                {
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
            .pl_16()
            .pr_16()
            // Text
            .child(section(&theme, "Text"))
            .child(settings_entry(&theme, "Text").child(self.text_dropdown.clone()))
            .child(settings_entry(&theme, "Words per row").child(self.words_per_row_input.clone()))
            .child(
                settings_entry(&theme, "Number of words").child(self.words_in_window_input.clone()),
            )
            // Appearance
            .child(section(&theme, "Appearance"))
            .child(settings_entry(&theme, "Theme").child(self.theme_dropdown.clone()))
            .child(settings_entry(&theme, "Animations").child(self.animations_toggle.clone()))
            .with_animation(
                anim_id,
                Animation::new(anim_dur).with_easing(ease_out_quint()),
                move |el, delta| {
                    let t = if closing { 1.0 - delta } else { delta };
                    let offset = -width * (1.0 - t);
                    el.left(offset)
                },
            )
    }
}
