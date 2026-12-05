use gpui::{Div, Entity, Render, SharedString, Stateful, Window, div, prelude::*, relative};

use crate::AppState;

pub struct Dropdown {
    id: SharedString,
    app_state: Entity<AppState>,
    options: Vec<String>,
    get: fn(&AppState) -> String,
    set: fn(&mut AppState, String),

    opened: bool,
}

impl Dropdown {
    pub fn new(
        id: impl Into<SharedString>,
        app_state: Entity<AppState>,
        options: impl Into<Vec<String>>,
        get: fn(&AppState) -> String,
        set: fn(&mut AppState, String),
    ) -> Self {
        Self {
            id: id.into(),
            app_state,
            options: options.into(),
            get,
            set,

            opened: false,
        }
    }
}

impl Render for Dropdown {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let theme = state.theme.clone();
        let current_value = (self.get)(state);

        let trigger_id = format!("{}-trigger", self.id);

        div()
            .id(self.id.clone())
            .min_w(relative(0.1))
            .bg(theme.text_muted)
            .text_center()
            .on_mouse_down_out(cx.listener(|this, _event, _window, _cx| this.opened = false))
            .child(
                div()
                    .id(trigger_id)
                    .p_1()
                    .border_1()
                    .hover(|style| style.border_color(theme.primary))
                    .on_click(cx.listener(|this, _event, _window, cx| {
                        this.opened = !this.opened;
                        cx.notify();
                    }))
                    .cursor_pointer()
                    .child(current_value.clone() + " ▼"),
            )
            .when(self.opened, |el| {
                el.children(
                    self.options
                        .iter()
                        .enumerate()
                        .filter_map(|(idx, opt)| -> Option<Stateful<Div>> {
                            if opt == &current_value {
                                None
                            } else {
                                let value = opt.clone();
                                let id = format!("{}-opt-{}", self.id, idx);
                                let state_ent = self.app_state.clone();
                                let set_fn = self.set;

                                Some(
                                    div()
                                        .id(id)
                                        .cursor_pointer()
                                        .hover(|style| style.bg(theme.primary))
                                        .on_click(cx.listener(move |this, _event, _window, cx| {
                                            state_ent.update(cx, |state, cx| {
                                                set_fn(state, value.clone());
                                                this.opened = false;
                                                cx.notify();
                                            });
                                        }))
                                        .child(opt.clone()),
                                )
                            }
                        })
                        .collect::<Vec<_>>(),
                )
            })
    }
}
